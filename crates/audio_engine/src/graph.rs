//! モジュラー配線エンジン（MVP）。`examples/patch_canvas.rs`（見た目のみ）で
//! 検証した自由配線を、実際に音へ反映させる。
//!
//! スコープを意図的に絞っている（詳細は`nattsu-hub/projects/synth-builder.md`）:
//! - ポリフォニーは無い（モノフォニック1声、既存の[`crate::spawn_synth_thread`]と同じ）。
//! - モジュール種別は5つ固定（Oscillator/Filter/Envelope/Lfo/Destination）。
//! - **LFOはグラフの配線(edges)とは独立した特別扱いの変調源**。存在すれば毎サンプル
//!   評価してFilterのcutoffを変調する（今の`process_voice()`と同じ関係）。
//!   データで繋ぎ変えられるのは**オーディオ信号の経路**（Oscillator/Filter/
//!   Envelope/Destinationの並び順）に限る。
//!
//! 構造(トポロジー)の変更はUIスレッド側で[`Graph::build`]して丸ごと差し替える
//! （低頻度）。パラメータ変更は各モジュールが持つAtomicへ直接書き込む
//! （高頻度、ロックフリー）— Phase 0で定めた設計方針をそのまま踏襲する。

use crate::{osc_step, AdsrState, AtomicF32, SvfState, Waveform};
use petgraph::algo::toposort;
use petgraph::graph::{DiGraph, NodeIndex};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModuleKind {
    Oscillator,
    Filter,
    Envelope,
    Lfo,
    Destination,
}

impl ModuleKind {
    /// `crates/patch_model`のJSONパッチ形式にある`type`文字列と対応する。
    pub fn type_name(self) -> &'static str {
        match self {
            Self::Oscillator => "Oscillator",
            Self::Filter => "Filter",
            Self::Envelope => "Envelope",
            Self::Lfo => "LFO",
            Self::Destination => "Destination",
        }
    }
}

/// モジュール1個ぶんのパラメータ。UIスレッド・オーディオスレッド双方から
/// 直接読み書きできるロックフリーな共有状態（既存の`SharedParams`と同じ設計）。
#[derive(Debug)]
pub enum ModuleParams {
    Oscillator { freq: AtomicF32, waveform: AtomicU32 },
    Filter { cutoff: AtomicF32, resonance: AtomicF32 },
    Envelope {
        attack: AtomicF32,
        decay: AtomicF32,
        sustain: AtomicF32,
        release: AtomicF32,
        gate: AtomicBool,
    },
    Lfo { rate: AtomicF32, depth: AtomicF32 },
    Destination { gain: AtomicF32, velocity: AtomicF32 },
}

impl ModuleParams {
    /// 既存の`SharedParams::new()`と同じ既定値（固定チェーン版との一貫性のため）。
    pub fn default_for(kind: ModuleKind) -> Self {
        match kind {
            ModuleKind::Oscillator => Self::Oscillator {
                freq: AtomicF32::new(440.0),
                waveform: AtomicU32::new(Waveform::Saw as u32),
            },
            ModuleKind::Filter => Self::Filter {
                cutoff: AtomicF32::new(4000.0),
                resonance: AtomicF32::new(0.3),
            },
            ModuleKind::Envelope => Self::Envelope {
                attack: AtomicF32::new(0.01),
                decay: AtomicF32::new(0.15),
                sustain: AtomicF32::new(0.7),
                release: AtomicF32::new(0.2),
                gate: AtomicBool::new(false),
            },
            ModuleKind::Lfo => Self::Lfo {
                rate: AtomicF32::new(2.0),
                depth: AtomicF32::new(0.0),
            },
            ModuleKind::Destination => Self::Destination {
                gain: AtomicF32::new(0.6),
                velocity: AtomicF32::new(1.0),
            },
        }
    }
}

/// モジュール1個ぶんの非共有処理状態（既存の`Voice`の各フィールド相当）。
/// オーディオスレッドだけが触る。
#[derive(Debug)]
pub enum ModuleState {
    Oscillator { phase: f32 },
    Filter { svf: SvfState },
    Envelope { adsr: AdsrState },
    Lfo { phase: f32 },
    Destination,
}

impl ModuleState {
    pub fn default_for(kind: ModuleKind) -> Self {
        match kind {
            ModuleKind::Oscillator => Self::Oscillator { phase: 0.0 },
            ModuleKind::Filter => Self::Filter { svf: SvfState::default() },
            ModuleKind::Envelope => Self::Envelope { adsr: AdsrState::default() },
            ModuleKind::Lfo => Self::Lfo { phase: 0.0 },
            ModuleKind::Destination => Self::Destination,
        }
    }
}

pub struct ModuleInstance {
    pub kind: ModuleKind,
    pub params: ModuleParams,
}

impl ModuleInstance {
    pub fn new(kind: ModuleKind) -> Self {
        Self { kind, params: ModuleParams::default_for(kind) }
    }
}

/// オーディオ信号1本の配線（`from`モジュールの出力 -> `to`モジュールの入力）。
/// `modules`スライス内のインデックスで参照する。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Edge {
    pub from: usize,
    pub to: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphBuildError {
    /// 配線が閉路を作っている（トポロジカルソート不能）。
    Cycle,
    /// `from`/`to`が`modules`の範囲外を指している。
    InvalidEdge,
}

impl std::fmt::Display for GraphBuildError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Cycle => write!(f, "patch contains a cycle"),
            Self::InvalidEdge => write!(f, "edge references a module that doesn't exist"),
        }
    }
}

impl std::error::Error for GraphBuildError {}

/// 音を鳴らすための「構造」だけを持つ（パラメータのAtomicも内包するが、値の
/// 読み書きに構造の再構築は不要）。UIスレッドで組み立て、`Arc<Graph>`ごと
/// オーディオスレッドへ渡す想定。
///
/// `modules`は`Arc`で共有する。このMVPではモジュールの追加・削除は無く
/// （固定5種のまま）、配線(edges)だけを変更してGraphを作り直す場面が
/// ほとんどなので、**配線を変えるたびにモジュールを作り直すとAtomicパラメータ
/// (ユーザーが弄ったノブの値)がリセットされてしまう**。同じ`Arc<Vec<ModuleInstance>>`
/// を使い回して`edges`だけ差し替えれば、パラメータ値を保ったまま配線だけ
/// 変更できる。
pub struct Graph {
    pub modules: Arc<Vec<ModuleInstance>>,
    pub edges: Vec<Edge>,
    eval_order: Vec<usize>,
    output_module: Option<usize>,
}

impl Graph {
    /// トポロジカルソート・閉路検出を行い、妥当なら`Graph`を返す。
    /// 出力(Destination)に配線が届いていなくてもエラーにはしない
    /// （その場合`process_graph`は無音を返す）。
    pub fn build(modules: Arc<Vec<ModuleInstance>>, edges: Vec<Edge>) -> Result<Self, GraphBuildError> {
        for e in &edges {
            if e.from >= modules.len() || e.to >= modules.len() {
                return Err(GraphBuildError::InvalidEdge);
            }
        }

        let mut g = DiGraph::<(), ()>::with_capacity(modules.len(), edges.len());
        for _ in modules.iter() {
            g.add_node(());
        }
        for e in &edges {
            g.add_edge(NodeIndex::new(e.from), NodeIndex::new(e.to), ());
        }

        let order = toposort(&g, None).map_err(|_| GraphBuildError::Cycle)?;
        let eval_order = order.into_iter().map(|n| n.index()).collect();
        let output_module = modules.iter().position(|m| m.kind == ModuleKind::Destination);

        Ok(Self { modules, edges, eval_order, output_module })
    }

    /// 既定の5モジュール（Oscillator/Filter/Envelope/Destination/LFO、
    /// この順に0〜4のインデックスを持つ）を新規に作る。Patchタブ起動時に
    /// 一度だけ呼び、以降は返された`Arc`を使い回して配線だけ変更していく。
    pub fn default_modules() -> Arc<Vec<ModuleInstance>> {
        Arc::new(vec![
            ModuleInstance::new(ModuleKind::Oscillator), // 0
            ModuleInstance::new(ModuleKind::Filter),     // 1
            ModuleInstance::new(ModuleKind::Envelope),   // 2
            ModuleInstance::new(ModuleKind::Destination),// 3
            ModuleInstance::new(ModuleKind::Lfo),        // 4 (edgeには乗らない特別扱い)
        ])
    }

    /// 既定の固定チェーン（Oscillator -> Filter -> Envelope -> Destination）。
    /// 今までの`SharedParams`版と同じ既定挙動になる、Patchタブ起動時の初期グラフ。
    pub fn default_chain() -> Self {
        let modules = Self::default_modules();
        let edges = vec![
            Edge { from: 0, to: 1 },
            Edge { from: 1, to: 2 },
            Edge { from: 2, to: 3 },
        ];
        Self::build(modules, edges).expect("default_chain must always be a valid graph")
    }
}

/// 毎サンプルのスクラッチ領域。`Graph`と対になって差し替わる
/// （オーディオスレッド内でのアロケーションを避けるため、差し替えは
/// 送信側=UIスレッドで`GraphState::for_graph`により用意し、丸ごと渡す）。
pub struct GraphState {
    module_states: Vec<ModuleState>,
    module_outputs: Vec<f32>,
}

impl GraphState {
    pub fn for_graph(graph: &Graph) -> Self {
        Self {
            module_states: graph.modules.iter().map(|m| ModuleState::default_for(m.kind)).collect(),
            module_outputs: vec![0.0; graph.modules.len()],
        }
    }
}

/// 1サンプル分の信号を生成する。`process_voice`のグラフ版。
pub fn process_graph(graph: &Graph, state: &mut GraphState, sample_rate: f32) -> f32 {
    // LFOは配線(edges)とは独立した特別扱いの変調源（モジュール先頭のdocコメント参照）。
    // 存在すれば毎サンプル位相を進め、Filter評価時のcutoff変調に使う。
    let mut lfo_value = 0.0f32;
    let mut lfo_depth = 0.0f32;
    for (idx, module) in graph.modules.iter().enumerate() {
        let ModuleParams::Lfo { rate, depth } = &module.params else { continue };
        let ModuleState::Lfo { phase } = &mut state.module_states[idx] else { continue };
        lfo_value = osc_step(phase, rate.load(Ordering::Relaxed), sample_rate, Waveform::Sine);
        lfo_depth = depth.load(Ordering::Relaxed);
        break;
    }

    for &idx in &graph.eval_order {
        let module = &graph.modules[idx];
        if module.kind == ModuleKind::Lfo {
            // 上で既に評価済み。edge経由の出力としては使わないダミー値。
            state.module_outputs[idx] = 0.0;
            continue;
        }

        let input = graph
            .edges
            .iter()
            .find(|e| e.to == idx)
            .map(|e| state.module_outputs[e.from])
            .unwrap_or(0.0);

        let output = match (&module.params, &mut state.module_states[idx]) {
            (ModuleParams::Oscillator { freq, waveform }, ModuleState::Oscillator { phase }) => {
                let wf = Waveform::from_index(waveform.load(Ordering::Relaxed));
                osc_step(phase, freq.load(Ordering::Relaxed), sample_rate, wf)
            }
            (ModuleParams::Filter { cutoff, resonance }, ModuleState::Filter { svf }) => {
                let modulated_cutoff = (cutoff.load(Ordering::Relaxed) * (1.0 + lfo_depth * lfo_value))
                    .clamp(20.0, sample_rate * 0.45);
                svf.process(input, modulated_cutoff, resonance.load(Ordering::Relaxed), sample_rate)
            }
            (
                ModuleParams::Envelope { attack, decay, sustain, release, gate },
                ModuleState::Envelope { adsr },
            ) => {
                let env = adsr.process(
                    gate.load(Ordering::Relaxed),
                    attack.load(Ordering::Relaxed),
                    decay.load(Ordering::Relaxed),
                    sustain.load(Ordering::Relaxed),
                    release.load(Ordering::Relaxed),
                    sample_rate,
                );
                input * env
            }
            (ModuleParams::Destination { gain, velocity }, ModuleState::Destination) => {
                input * gain.load(Ordering::Relaxed).clamp(0.0, 1.0)
                    * velocity.load(Ordering::Relaxed).clamp(0.0, 1.0)
            }
            _ => 0.0, // kindとstateが食い違うことは構築が正しければ起きない
        };
        state.module_outputs[idx] = output;
    }

    // Phase 4で固定チェーン版に入れたのと同じ安全弁（暴走・NaN伝播の防止）。
    let raw = graph.output_module.map(|idx| state.module_outputs[idx]).unwrap_or(0.0);
    if raw.is_finite() {
        raw.clamp(-1.0, 1.0)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{SharedParams, Voice};

    fn set_gate(graph: &Graph, gated: bool) {
        for m in graph.modules.iter() {
            if let ModuleParams::Envelope { gate, .. } = &m.params {
                gate.store(gated, Ordering::Relaxed);
            }
        }
    }

    #[test]
    fn default_chain_matches_legacy_process_voice() {
        // 固定チェーン版(process_voice)とグラフ版(default_chain)が、同じ既定値・
        // 同じfreq/gate入力に対してほぼ同じ出力になることを確認する
        // （モジュラー化がPhase 1〜3の挙動を壊していないことの裏付け）。
        let sample_rate = 48_000.0;

        let shared = SharedParams::new();
        shared.freq.store(440.0, Ordering::Relaxed);
        let mut voice = Voice::default();

        let graph = Graph::default_chain();
        if let ModuleParams::Oscillator { freq, .. } = &graph.modules[0].params {
            freq.store(440.0, Ordering::Relaxed);
        }
        let mut state = GraphState::for_graph(&graph);

        shared.gate.store(true, Ordering::Relaxed);
        set_gate(&graph, true);

        let mut max_diff = 0.0f32;
        for i in 0..5000 {
            if i == 4000 {
                shared.gate.store(false, Ordering::Relaxed);
                set_gate(&graph, false);
            }
            let legacy = crate::process_voice(&mut voice, &shared, sample_rate);
            let graph_out = process_graph(&graph, &mut state, sample_rate);
            max_diff = max_diff.max((legacy - graph_out).abs());
        }
        assert!(
            max_diff < 1e-4,
            "graph-based chain diverged from legacy process_voice by {max_diff}"
        );
    }

    #[test]
    fn build_rejects_cycles() {
        let modules = Arc::new(vec![
            ModuleInstance::new(ModuleKind::Oscillator),
            ModuleInstance::new(ModuleKind::Filter),
        ]);
        let edges = vec![Edge { from: 0, to: 1 }, Edge { from: 1, to: 0 }];
        match Graph::build(modules, edges) {
            Err(GraphBuildError::Cycle) => {}
            other => panic!("expected Cycle error, got {}", other.is_ok()),
        }
    }

    #[test]
    fn build_rejects_out_of_range_edges() {
        let modules = Arc::new(vec![ModuleInstance::new(ModuleKind::Oscillator)]);
        let edges = vec![Edge { from: 0, to: 5 }];
        match Graph::build(modules, edges) {
            Err(GraphBuildError::InvalidEdge) => {}
            other => panic!("expected InvalidEdge error, got {}", other.is_ok()),
        }
    }

    #[test]
    fn disconnected_modules_produce_silence_without_crashing() {
        // Destinationへ何も配線されていない(孤立ノードだらけの)グラフでも
        // 構築でき、出力は無音(0.0)になる。
        let modules = Arc::new(vec![
            ModuleInstance::new(ModuleKind::Oscillator),
            ModuleInstance::new(ModuleKind::Destination),
        ]);
        let graph = Graph::build(modules, vec![]).expect("no edges is still a valid graph");
        let mut state = GraphState::for_graph(&graph);
        for _ in 0..100 {
            let out = process_graph(&graph, &mut state, 48_000.0);
            assert_eq!(out, 0.0);
        }
    }

    #[test]
    fn rewiring_preserves_parameter_values() {
        // 配線(edges)だけを変えてGraph::buildを呼び直しても、同じArc<Vec<ModuleInstance>>
        // を渡す限りAtomicパラメータの値は保たれる（ノブを弄った後に配線を
        // 変えても音色設定がリセットされない、というUI上の要件の裏付け）。
        let modules = Graph::default_modules();
        if let ModuleParams::Filter { cutoff, .. } = &modules[1].params {
            cutoff.store(1234.5, Ordering::Relaxed);
        }

        let edges_a = vec![Edge { from: 0, to: 1 }];
        let graph_a = Graph::build(modules.clone(), edges_a).unwrap();
        if let ModuleParams::Filter { cutoff, .. } = &graph_a.modules[1].params {
            assert_eq!(cutoff.load(Ordering::Relaxed), 1234.5);
        } else {
            panic!("expected Filter module at index 1");
        }

        // 配線を変えて作り直す(同じmodulesを再利用)。
        let edges_b = vec![Edge { from: 1, to: 0 }];
        let graph_b = Graph::build(modules, edges_b).unwrap();
        if let ModuleParams::Filter { cutoff, .. } = &graph_b.modules[1].params {
            assert_eq!(
                cutoff.load(Ordering::Relaxed),
                1234.5,
                "rewiring should not reset parameter values"
            );
        } else {
            panic!("expected Filter module at index 1");
        }
    }

    #[test]
    fn process_graph_output_is_always_finite_and_within_unit_range() {
        // Phase 4の安全弁と同じ意地悪な入力を、グラフ版でも検証する。
        let graph = Graph::default_chain();
        if let ModuleParams::Oscillator { freq, .. } = &graph.modules[0].params {
            freq.store(440.0, Ordering::Relaxed);
        }
        if let ModuleParams::Filter { cutoff, resonance } = &graph.modules[1].params {
            cutoff.store(50_000.0, Ordering::Relaxed);
            resonance.store(1.0, Ordering::Relaxed);
        }
        if let ModuleParams::Envelope { attack, gate, .. } = &graph.modules[2].params {
            attack.store(0.0, Ordering::Relaxed);
            gate.store(true, Ordering::Relaxed);
        }
        if let ModuleParams::Destination { gain, velocity } = &graph.modules[3].params {
            gain.store(999.0, Ordering::Relaxed);
            velocity.store(-5.0, Ordering::Relaxed);
        }
        if let ModuleParams::Lfo { rate, depth } = &graph.modules[4].params {
            rate.store(15.0, Ordering::Relaxed);
            depth.store(100.0, Ordering::Relaxed);
        }

        let mut state = GraphState::for_graph(&graph);
        for i in 0..10_000 {
            let sample = process_graph(&graph, &mut state, 48_000.0);
            assert!(sample.is_finite(), "output became non-finite at sample {i}");
            assert!(
                (-1.0..=1.0).contains(&sample),
                "output left [-1, 1] at sample {i}: {sample}"
            );
        }
    }
}
