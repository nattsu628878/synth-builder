//! Phase 0で定めた設計語彙（Module/Param/Port/Patch/Synth）の最小Rust表現。
//! `reserch/phase0_vocabulary.md` 参照。
//!
//! 元の語彙定義はBevy ECS採用時に書かれ、Module=Entity/Param=Componentという
//! 対応付けだった。UI層をegui/eframeへ置き換えた際にBevyへの依存自体を
//! 廃止したため、その対応は失効している。ここではECSに寄せず、プレーンな
//! Rust構造体としてそのまま表現する（`examples/patch_canvas.rs`のプロトタイプ
//! と同じ流儀）。
//!
//! この段階ではまだ実行時のオーディオグラフ（`crates/audio_engine`）には
//! 繋がっていない。Phase 1〜3のシグナルチェーンは今も固定1本のまま。

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Moduleが持つ入出力ポートの種類。オーディオ信号そのものか、他Moduleの
/// パラメータを動かす制御信号か（コントロールレート相当）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PortKind {
    Audio,
    Control,
}

/// ポートの向き。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PortDirection {
    In,
    Out,
}

/// 1つのポートの記述。将来、Module種別ごとのポート定義レジストリで使う想定。
/// 現在のJSONパッチ形式では接続先を"moduleId.portName"の文字列で参照するだけ
/// で、ポート自体を宣言する箇所が無いため、まだどこからも使われていない。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Port {
    pub name: String,
    pub kind: PortKind,
    pub direction: PortDirection,
}

/// Moduleのパラメータ1件の値（JSON例の`freq: 440`・`wave: "sine"`のように
/// 型が混在するため、数値・文字列・真偽値のいずれかを素直に受け取る）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ParamValue {
    Number(f64),
    Text(String),
    Bool(bool),
}

/// 音響処理・制御処理の最小単位（Oscillator, Filter, Envelope, Gain, Destination等）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Module {
    pub id: String,
    #[serde(rename = "type")]
    pub module_type: String,
    #[serde(default)]
    pub params: HashMap<String, ParamValue>,
}

/// "moduleId.portName" 形式のポート参照（JSONパッチ形式の接続表現）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct PortRef {
    pub module_id: String,
    pub port_name: String,
}

impl std::fmt::Display for PortRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}", self.module_id, self.port_name)
    }
}

impl TryFrom<String> for PortRef {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let (module_id, port_name) = value.split_once('.').ok_or_else(|| {
            format!("invalid port ref (expected \"moduleId.portName\"): {value}")
        })?;
        Ok(Self {
            module_id: module_id.to_string(),
            port_name: port_name.to_string(),
        })
    }
}

impl From<PortRef> for String {
    fn from(value: PortRef) -> Self {
        value.to_string()
    }
}

/// 2つのPort間の1本の配線（設計語彙上は"Patch"と呼ぶ。型名をConnectionに
/// しているのは、Synth全体を指す文脈でも"patch"という語を使うため紛れを
/// 避ける目的。JSONの`connections`フィールド名は既存スキーマをそのまま踏襲）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Connection {
    pub from: PortRef,
    pub to: PortRef,
}

/// UI付帯情報。DSP用のModule/Connectionとは分離する（sound-effect-studioと
/// 同じ方針: GUIを持たないプリセットにも余計な意味を持たせない）。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct UiMeta {
    #[serde(default)]
    pub modules: HashMap<String, ModulePosition>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ModulePosition {
    pub x: f64,
    pub y: f64,
}

/// Module群＋Patch（Connection）群の集合。1つの音源として完結する単位。
/// Workspace（複数Synthを自由配置するキャンバス）はまだ実体化しない
/// （`reserch/phase0_vocabulary.md`: 「複数配置フェーズまで実体化不要」）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Synth {
    pub version: u32,
    pub id: String,
    #[serde(default)]
    pub modules: Vec<Module>,
    #[serde(default)]
    pub connections: Vec<Connection>,
    #[serde(default)]
    pub ui: UiMeta,
}

#[cfg(test)]
mod tests {
    use super::*;

    // reserch/phase0_vocabulary.md に載っているJSON例をそのまま検証する。
    const EXAMPLE_JSON: &str = r#"
    {
      "version": 1,
      "id": "my-first-synth",
      "modules": [
        { "id": "osc1", "type": "Oscillator", "params": { "wave": "sine", "freq": 440 } },
        { "id": "gain1", "type": "Gain", "params": { "level": 0.6 } },
        { "id": "out", "type": "Destination", "params": {} }
      ],
      "connections": [
        { "from": "osc1.audioOut", "to": "gain1.audioIn" },
        { "from": "gain1.audioOut", "to": "out.audioIn" }
      ],
      "ui": {
        "modules": {
          "osc1": { "x": 40, "y": 20 },
          "gain1": { "x": 220, "y": 20 },
          "out": { "x": 400, "y": 20 }
        }
      }
    }
    "#;

    #[test]
    fn parses_phase0_example_json() {
        let synth: Synth = serde_json::from_str(EXAMPLE_JSON).expect("valid example JSON");
        assert_eq!(synth.version, 1);
        assert_eq!(synth.id, "my-first-synth");
        assert_eq!(synth.modules.len(), 3);
        assert_eq!(synth.connections.len(), 2);
        assert_eq!(
            synth.connections[0].from,
            PortRef { module_id: "osc1".into(), port_name: "audioOut".into() }
        );
        assert_eq!(
            synth.ui.modules["gain1"],
            ModulePosition { x: 220.0, y: 20.0 }
        );

        match synth.modules[0].params.get("wave") {
            Some(ParamValue::Text(w)) => assert_eq!(w, "sine"),
            other => panic!("expected wave to be a text param, got {other:?}"),
        }
        match synth.modules[0].params.get("freq") {
            Some(ParamValue::Number(f)) => assert_eq!(*f, 440.0),
            other => panic!("expected freq to be a numeric param, got {other:?}"),
        }
    }

    #[test]
    fn round_trips_through_json() {
        let synth: Synth = serde_json::from_str(EXAMPLE_JSON).unwrap();
        let reserialized = serde_json::to_string(&synth).unwrap();
        let reparsed: Synth = serde_json::from_str(&reserialized).unwrap();
        assert_eq!(synth, reparsed);
    }

    #[test]
    fn port_ref_parses_and_displays() {
        let r: PortRef = "osc1.audioOut".to_string().try_into().unwrap();
        assert_eq!(r.module_id, "osc1");
        assert_eq!(r.port_name, "audioOut");
        assert_eq!(r.to_string(), "osc1.audioOut");

        let bad: Result<PortRef, _> = "no-dot-here".to_string().try_into();
        assert!(bad.is_err());
    }
}
