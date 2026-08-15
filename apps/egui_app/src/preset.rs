//! 音色（タイムブレ）の保存・復元。`SharedParams`（今鳴っている演奏の状態も
//! 含む）と`patch_model::Synth`（音作りのパラメータだけを持つ保存形式）を
//! 橋渡しする。
//!
//! 保存対象は9パラメータ（waveform/cutoff/resonance/attack/decay/sustain/
//! release/lfo_rate/lfo_depth/gain）に限定する。`freq`/`gate`/`velocity`/
//! `midi_connected`は今鳴っている演奏の状態であり、プリセットが表すべき
//! 音作りのパラメータではないため対象外。

use audio_engine::{AtomicF32, SharedParams, Waveform};
use patch_model::{Connection, Module, ParamValue, PortRef, Synth, UiMeta};
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

/// リポジトリ直下の`presets/`（`apps/egui_app`から見て2つ上）。
pub fn default_presets_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../presets")
}

fn port(module_id: &str, port_name: &str) -> PortRef {
    PortRef {
        module_id: module_id.to_string(),
        port_name: port_name.to_string(),
    }
}

/// f32をf64へ拡張するとキリの良い値でも`0.30000001192092896`のように
/// 桁が荒れ、人が読み書きするJSONとしては見苦しい。プリセットの精度用途では
/// 過剰な小数第6位までで丸めて素直な値にする（load時にf32へ戻すので
/// 実用上の精度には影響しない）。
fn num(v: f32) -> ParamValue {
    ParamValue::Number(((v as f64) * 1e6).round() / 1e6)
}

/// 現在の`SharedParams`から、実際の固定シグナルチェーン
/// （Oscillator -> LFO変調Filter -> Envelope -> Destination）に沿った
/// 5モジュールの`Synth`を組み立てる（純粋関数、I/O無し）。
pub fn snapshot(shared: &SharedParams, id: &str) -> Synth {
    let waveform = Waveform::from_index(shared.waveform.load(Ordering::Relaxed));

    let osc = Module {
        id: "osc".into(),
        module_type: "Oscillator".into(),
        params: HashMap::from([(
            "waveform".to_string(),
            ParamValue::Text(waveform.name().to_string()),
        )]),
    };
    let filter = Module {
        id: "filter".into(),
        module_type: "Filter".into(),
        params: HashMap::from([
            ("cutoff".to_string(), num(shared.cutoff.load(Ordering::Relaxed))),
            (
                "resonance".to_string(),
                num(shared.resonance.load(Ordering::Relaxed)),
            ),
        ]),
    };
    let envelope = Module {
        id: "envelope".into(),
        module_type: "Envelope".into(),
        params: HashMap::from([
            ("attack".to_string(), num(shared.attack.load(Ordering::Relaxed))),
            ("decay".to_string(), num(shared.decay.load(Ordering::Relaxed))),
            (
                "sustain".to_string(),
                num(shared.sustain.load(Ordering::Relaxed)),
            ),
            (
                "release".to_string(),
                num(shared.release.load(Ordering::Relaxed)),
            ),
        ]),
    };
    let lfo = Module {
        id: "lfo".into(),
        module_type: "LFO".into(),
        params: HashMap::from([
            ("rate".to_string(), num(shared.lfo_rate.load(Ordering::Relaxed))),
            (
                "depth".to_string(),
                num(shared.lfo_depth.load(Ordering::Relaxed)),
            ),
        ]),
    };
    let output = Module {
        id: "output".into(),
        module_type: "Destination".into(),
        params: HashMap::from([("gain".to_string(), num(shared.gain.load(Ordering::Relaxed)))]),
    };

    // 実際の信号経路の参考情報。DSP側(process_voice)は今も固定チェーンの
    // ままなので、ロード時にはこの接続情報を解釈しない
    // （将来モジュラー配線が実装された時のための布石）。
    let connections = vec![
        Connection { from: port("osc", "audioOut"), to: port("filter", "audioIn") },
        Connection { from: port("lfo", "controlOut"), to: port("filter", "cutoffIn") },
        Connection { from: port("filter", "audioOut"), to: port("envelope", "audioIn") },
        Connection { from: port("envelope", "audioOut"), to: port("output", "audioIn") },
    ];

    Synth {
        version: 1,
        id: id.to_string(),
        modules: vec![osc, filter, envelope, lfo, output],
        connections,
        ui: UiMeta::default(),
    }
}

fn store_f32(params: &HashMap<String, ParamValue>, key: &str, atomic: &AtomicF32) {
    if let Some(ParamValue::Number(v)) = params.get(key) {
        atomic.store(*v as f32, Ordering::Relaxed);
    }
}

fn waveform_from_name(name: &str) -> Waveform {
    match name {
        "Saw" => Waveform::Saw,
        "Square" => Waveform::Square,
        "Triangle" => Waveform::Triangle,
        _ => Waveform::Sine,
    }
}

/// `Synth`の値を`SharedParams`へ書き戻す（純粋関数、I/O無し）。
/// 未知のmodule id・paramは単に無視する（前方/後方互換のため）。
pub fn apply(synth: &Synth, shared: &SharedParams) {
    for module in &synth.modules {
        match module.id.as_str() {
            "osc" => {
                if let Some(ParamValue::Text(name)) = module.params.get("waveform") {
                    shared
                        .waveform
                        .store(waveform_from_name(name) as u32, Ordering::Relaxed);
                }
            }
            "filter" => {
                store_f32(&module.params, "cutoff", &shared.cutoff);
                store_f32(&module.params, "resonance", &shared.resonance);
            }
            "envelope" => {
                store_f32(&module.params, "attack", &shared.attack);
                store_f32(&module.params, "decay", &shared.decay);
                store_f32(&module.params, "sustain", &shared.sustain);
                store_f32(&module.params, "release", &shared.release);
            }
            "lfo" => {
                store_f32(&module.params, "rate", &shared.lfo_rate);
                store_f32(&module.params, "depth", &shared.lfo_depth);
            }
            "output" => {
                store_f32(&module.params, "gain", &shared.gain);
            }
            _ => {}
        }
    }
}

fn json_err(e: serde_json::Error) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, e)
}

/// `dir/<synth.id>.json`へ整形済みJSONとして保存する（無ければdirを作成）。
pub fn save_to_file(synth: &Synth, dir: &Path) -> io::Result<PathBuf> {
    fs::create_dir_all(dir)?;
    let path = dir.join(format!("{}.json", synth.id));
    let json = serde_json::to_string_pretty(synth).map_err(json_err)?;
    fs::write(&path, json)?;
    Ok(path)
}

pub fn load_from_file(path: &Path) -> io::Result<Synth> {
    let content = fs::read_to_string(path)?;
    serde_json::from_str(&content).map_err(json_err)
}

/// `dir`直下の`*.json`を列挙する（UIのドロップダウン用）。dirが無ければ空。
pub fn list_presets(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = entries
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("json"))
        .collect();
    paths.sort();
    paths
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_apply_round_trips_timbre_params_but_not_performance_state() {
        let shared = SharedParams::new();
        shared.waveform.store(Waveform::Square as u32, Ordering::Relaxed);
        shared.cutoff.store(1234.5, Ordering::Relaxed);
        shared.resonance.store(0.42, Ordering::Relaxed);
        shared.attack.store(0.05, Ordering::Relaxed);
        shared.decay.store(0.2, Ordering::Relaxed);
        shared.sustain.store(0.6, Ordering::Relaxed);
        shared.release.store(0.3, Ordering::Relaxed);
        shared.lfo_rate.store(3.3, Ordering::Relaxed);
        shared.lfo_depth.store(0.15, Ordering::Relaxed);
        shared.gain.store(0.77, Ordering::Relaxed);

        let synth = snapshot(&shared, "test-preset");

        // 演奏状態を変えてもスナップショット済みのSynthには影響しない。
        shared.freq.store(999.0, Ordering::Relaxed);
        shared.gate.store(true, Ordering::Relaxed);

        // 別の値に変えてからapplyし、元の値へ戻ることを確認する。
        shared.waveform.store(Waveform::Sine as u32, Ordering::Relaxed);
        shared.cutoff.store(20.0, Ordering::Relaxed);
        shared.gain.store(0.0, Ordering::Relaxed);

        apply(&synth, &shared);

        assert_eq!(
            Waveform::from_index(shared.waveform.load(Ordering::Relaxed)),
            Waveform::Square
        );
        assert_eq!(shared.cutoff.load(Ordering::Relaxed), 1234.5);
        assert_eq!(shared.resonance.load(Ordering::Relaxed), 0.42);
        assert_eq!(shared.attack.load(Ordering::Relaxed), 0.05);
        assert_eq!(shared.decay.load(Ordering::Relaxed), 0.2);
        assert_eq!(shared.sustain.load(Ordering::Relaxed), 0.6);
        assert_eq!(shared.release.load(Ordering::Relaxed), 0.3);
        assert_eq!(shared.lfo_rate.load(Ordering::Relaxed), 3.3);
        assert_eq!(shared.lfo_depth.load(Ordering::Relaxed), 0.15);
        assert_eq!(shared.gain.load(Ordering::Relaxed), 0.77);

        // 演奏状態(freq/gate)はプリセット対象外なので変わらないまま。
        assert_eq!(shared.freq.load(Ordering::Relaxed), 999.0);
        assert!(shared.gate.load(Ordering::Relaxed));
    }

    #[test]
    fn synth_round_trips_through_json_string() {
        let shared = SharedParams::new();
        let synth = snapshot(&shared, "roundtrip");
        let json = serde_json::to_string(&synth).unwrap();
        let reparsed: Synth = serde_json::from_str(&json).unwrap();
        assert_eq!(synth, reparsed);
    }

    #[test]
    fn save_and_load_file_round_trip() {
        let dir = std::env::temp_dir().join(format!(
            "synth_builder_preset_test_{}",
            std::process::id()
        ));
        let shared = SharedParams::new();
        shared.gain.store(0.33, Ordering::Relaxed);
        let synth = snapshot(&shared, "file-roundtrip");

        let path = save_to_file(&synth, &dir).expect("save should succeed");
        assert!(path.exists());

        let loaded = load_from_file(&path).expect("load should succeed");
        assert_eq!(loaded, synth);

        let listed = list_presets(&dir);
        assert_eq!(listed, vec![path.clone()]);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
