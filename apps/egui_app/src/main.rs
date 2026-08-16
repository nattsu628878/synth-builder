mod patch_ui;
mod preset;
mod theme;

use audio_engine::{
    query_audio_host, spawn_midi_thread, spawn_synth_thread, AtomicF32, AudioHostInfo,
    SharedParams, Waveform,
};
use eframe::egui;
use patch_ui::PatchTab;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Simple,
    Patch,
}

/// 1オクターブ（白鍵のみ）: A S D F G H J K = C4 D4 E4 F4 G4 A4 B4 C5。
/// bevy_app版と同じ表・同じキー割り当て（物理キーボード用）。
const KEYBOARD_NOTES: [(egui::Key, &str, f32); 8] = [
    (egui::Key::A, "C4", 261.63),
    (egui::Key::S, "D4", 293.66),
    (egui::Key::D, "E4", 329.63),
    (egui::Key::F, "F4", 349.23),
    (egui::Key::G, "G4", 392.00),
    (egui::Key::H, "A4", 440.00),
    (egui::Key::J, "B4", 493.88),
    (egui::Key::K, "C5", 523.25),
];

struct SynthApp {
    shared: Arc<SharedParams>,
    host_info: AudioHostInfo,
    preset_name: String,
    selected_preset: Option<PathBuf>,
    status: String,
    mode: Mode,
    patch_tab: PatchTab,
}

impl SynthApp {
    fn new(shared: Arc<SharedParams>, host_info: AudioHostInfo) -> Self {
        Self {
            shared,
            host_info,
            preset_name: "my-synth".to_string(),
            selected_preset: None,
            status: String::new(),
            mode: Mode::Simple,
            patch_tab: PatchTab::new(),
        }
    }
}

/// 物理キーボード(A-K)とオンスクリーンボタン、両方を評価する鍵盤入力行。
/// bevy_app版と同じ「定義順で最後に見つかったものが鳴る」ロジックを踏襲。
/// `Simple`/`Patch`両モードで共有し、結果の書き込み先だけ呼び出し側で分ける。
fn keyboard_row(ui: &mut egui::Ui) -> (Option<f32>, &'static str, bool) {
    let mut freq_to_play: Option<f32> = None;
    let mut sounding_name = "-";
    let mut any_active = false;

    ui.horizontal(|ui| {
        for (key, name, freq) in KEYBOARD_NOTES {
            let physical_held = ui.ctx().input(|i| i.key_down(key));
            let button = ui.button(name);
            let button_held = button.is_pointer_button_down_on();

            if physical_held || button_held {
                any_active = true;
                freq_to_play = Some(freq);
                sounding_name = name;
            }
        }
    });

    (freq_to_play, sounding_name, any_active)
}

/// f32のAtomicパラメータをスライダーへ橋渡しする小さなヘルパー。
/// 現在値をロードしてスライダーへ渡し、ドラッグで変化したら書き戻す。
fn param_slider(
    ui: &mut egui::Ui,
    label: &str,
    param: &AtomicF32,
    range: std::ops::RangeInclusive<f32>,
    logarithmic: bool,
    suffix: &str,
) {
    let mut value = param.load(Ordering::Relaxed);
    let mut slider = egui::Slider::new(&mut value, range)
        .text(label)
        .suffix(suffix);
    if logarithmic {
        slider = slider.logarithmic(true);
    }
    if ui.add(slider).changed() {
        param.store(value, Ordering::Relaxed);
    }
}

impl eframe::App for SynthApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // MIDIスレッド側からの変化（Note On/Off等）もUIへ反映させるため、
        // 入力が無くても一定間隔で再描画する（eframeは既定では入力時のみ再描画のため）。
        ui.ctx().request_repaint_after(Duration::from_millis(33));

        ui.heading("synth-builder");
        ui.label(format!(
            "audio host: {} / output: {}",
            self.host_info.host_id,
            self.host_info
                .default_output_device_name
                .as_deref()
                .unwrap_or("none")
        ));

        ui.separator();

        // --- モード切り替え: Simple(既存の固定チェーン、動作実績あり)と
        //     Patch(自由配線、examples/patch_canvas.rsを実音声に繋いだもの)。
        //     既定はSimple。両モードのオーディオスレッドは常時起動しているが、
        //     鍵盤入力を今のモードにしか流さないので、非アクティブ側は
        //     ゲートが開かず無音のまま（詳細はpatch_ui.rs参照）。
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.mode, Mode::Simple, "Simple");
            ui.selectable_value(&mut self.mode, Mode::Patch, "Patch");
        });
        ui.separator();

        if self.mode == Mode::Patch {
            let (freq_to_play, _sounding_name, any_active) = keyboard_row(ui);
            self.patch_tab.set_note(freq_to_play, any_active);
            ui.separator();
            self.patch_tab.ui(ui);
            return;
        }

        // --- 鍵盤入力: 物理キーボード(A-K) と オンスクリーンボタン、両方を評価し
        //     bevy_app版と同じ「定義順で最後に見つかったものが鳴る」ロジックを踏襲。
        let (freq_to_play, sounding_name, any_active) = keyboard_row(ui);

        if let Some(freq) = freq_to_play {
            self.shared.freq.store(freq, Ordering::Relaxed);
        }
        self.shared.gate.store(any_active, Ordering::Relaxed);

        let note_label = if any_active {
            format!(
                "Note: {sounding_name} ({:.1} Hz)",
                self.shared.freq.load(Ordering::Relaxed)
            )
        } else {
            "Note: -".to_string()
        };
        ui.label(note_label);

        let midi_label = if self.shared.midi_connected.load(Ordering::Relaxed) {
            "MIDI: connected".to_string()
        } else {
            "MIDI: none (on-screen / A-K keyboard still works)".to_string()
        };
        ui.small(midi_label);

        ui.separator();

        // --- 波形: 離散4値なのでラジオボタン。
        ui.horizontal(|ui| {
            ui.label("Waveform:");
            let mut current = Waveform::from_index(self.shared.waveform.load(Ordering::Relaxed));
            for wf in [
                Waveform::Sine,
                Waveform::Saw,
                Waveform::Square,
                Waveform::Triangle,
            ] {
                if ui.radio_value(&mut current, wf, wf.name()).changed() {
                    self.shared.waveform.store(current as u32, Ordering::Relaxed);
                }
            }
        });

        ui.separator();

        // --- 連続値パラメータ: bevy_app版のadjust_param()と同じレンジ・対数/線形の使い分け。
        param_slider(ui, "Cutoff", &self.shared.cutoff, 20.0..=12000.0, true, " Hz");
        param_slider(ui, "Resonance", &self.shared.resonance, 0.0..=0.95, false, "");
        param_slider(ui, "Attack", &self.shared.attack, 0.001..=3.0, true, " s");
        param_slider(ui, "Decay", &self.shared.decay, 0.001..=3.0, true, " s");
        param_slider(ui, "Sustain", &self.shared.sustain, 0.0..=1.0, false, "");
        param_slider(ui, "Release", &self.shared.release, 0.001..=4.0, true, " s");
        param_slider(ui, "LFO Rate", &self.shared.lfo_rate, 0.1..=15.0, true, " Hz");
        param_slider(ui, "LFO Depth", &self.shared.lfo_depth, 0.0..=1.0, false, "");
        param_slider(ui, "Gain", &self.shared.gain, 0.0..=1.0, false, "");

        ui.separator();

        // --- 音色（タイムブレ）の保存・復元。演奏状態(freq/gate等)は対象外
        //     （preset.rsのsnapshot/apply参照）。
        ui.horizontal(|ui| {
            ui.label("Preset name:");
            ui.text_edit_singleline(&mut self.preset_name);
            if ui.button("Save").clicked() {
                let synth = preset::snapshot(&self.shared, self.preset_name.trim());
                match preset::save_to_file(&synth, &preset::default_presets_dir()) {
                    Ok(path) => self.status = format!("Saved: {}", path.display()),
                    Err(e) => self.status = format!("Save failed: {e}"),
                }
            }
        });

        ui.horizontal(|ui| {
            let presets = preset::list_presets(&preset::default_presets_dir());
            let selected_label = self
                .selected_preset
                .as_ref()
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "(select a preset)".to_string());

            egui::ComboBox::from_label("")
                .selected_text(selected_label)
                .show_ui(ui, |ui| {
                    for path in &presets {
                        let label = path
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_default();
                        ui.selectable_value(&mut self.selected_preset, Some(path.clone()), label);
                    }
                });

            let load_enabled = self.selected_preset.is_some();
            if ui.add_enabled(load_enabled, egui::Button::new("Load")).clicked()
                && let Some(path) = &self.selected_preset
            {
                match preset::load_from_file(path) {
                    Ok(synth) => {
                        preset::apply(&synth, &self.shared);
                        self.status = format!("Loaded: {}", path.display());
                    }
                    Err(e) => self.status = format!("Load failed: {e}"),
                }
            }
        });

        if !self.status.is_empty() {
            ui.small(&self.status);
        }
    }
}

fn main() -> eframe::Result {
    let host_info = query_audio_host();
    let shared = SharedParams::new();
    // Streamは生成したスレッドに留まる（cpal::Streamは非Send）。JoinHandleは
    // プロセスの生存期間中スレッドを止めない限り不要なため保持しない。
    let _ = spawn_synth_thread(shared.clone());
    let _ = spawn_midi_thread(shared.clone());

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([560.0, 640.0]),
        ..Default::default()
    };

    eframe::run_native(
        "synth-builder",
        options,
        Box::new(move |cc| {
            theme::apply(&cc.egui_ctx);
            Ok(Box::new(SynthApp::new(shared, host_info)))
        }),
    )
}
