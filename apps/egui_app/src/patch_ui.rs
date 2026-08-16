//! 「Patch」タブ: `examples/patch_canvas.rs`（見た目のみ）のノード/ワイヤー
//! 描画を、実際に`audio_engine::graph`を駆動するところまで昇格させたもの。
//!
//! ノードは固定5つ（[`audio_engine::graph::Graph::default_modules`]の順序と
//! 一致させる）: 0=Oscillator, 1=Filter, 2=Envelope, 3=Destination, 4=LFO。
//! LFOはポートを持たない（配線経由ではなく、今まで通り固定の組み込み変調源
//! ——`graph.rs`のdocコメント参照）。配線を変更するたびに`Graph`を作り直し、
//! オーディオスレッドへ送る（`modules`はArcで使い回すのでパラメータ値は
//! 保たれる）。

use audio_engine::graph::{Edge, Graph, ModuleInstance, ModuleParams};
use audio_engine::{spawn_graph_synth_thread, AtomicF32, GraphUpdate};
use eframe::egui;
use std::sync::atomic::Ordering;
use std::sync::mpsc::Sender;
use std::sync::Arc;

const NODE_SIZE: egui::Vec2 = egui::vec2(140.0, 70.0);
const PORT_RADIUS: f32 = 6.0;
const NUM_NODES: usize = 5;
const NODE_TITLES: [&str; NUM_NODES] = ["Oscillator", "Filter", "Envelope", "Output", "LFO"];
/// 配線可能(ポートを持つ)なノードかどうか。LFOのみポート無し。
const HAS_PORTS: [bool; NUM_NODES] = [true, true, true, true, false];

struct DragWire {
    from_node: usize,
    from_pos: egui::Pos2,
}

pub struct PatchTab {
    modules: Arc<Vec<ModuleInstance>>,
    graph_tx: Sender<GraphUpdate>,
    node_pos: [egui::Pos2; NUM_NODES],
    connections: Vec<(usize, usize)>,
    canvas_offset: egui::Vec2,
    drag_wire: Option<DragWire>,
    selected: Option<usize>,
    error: String,
}

fn default_connections() -> Vec<(usize, usize)> {
    vec![(0, 1), (1, 2), (2, 3)] // Oscillator -> Filter -> Envelope -> Destination
}

impl PatchTab {
    pub fn new() -> Self {
        let modules = Graph::default_modules();
        let graph = Graph::build(
            modules.clone(),
            default_connections()
                .into_iter()
                .map(|(from, to)| Edge { from, to })
                .collect(),
        )
        .expect("default chain is always valid");
        // JoinHandleは保持しない(spawn_synth_threadと同じ設計。プロセス終了まで
        // スレッドは動き続ける)。
        let (_handle, graph_tx) = spawn_graph_synth_thread(GraphUpdate::new(graph));

        Self {
            modules,
            graph_tx,
            node_pos: [
                egui::pos2(40.0, 60.0),
                egui::pos2(260.0, 20.0),
                egui::pos2(260.0, 160.0),
                egui::pos2(480.0, 90.0),
                egui::pos2(40.0, 230.0),
            ],
            connections: default_connections(),
            canvas_offset: egui::Vec2::ZERO,
            drag_wire: None,
            selected: None,
            error: String::new(),
        }
    }

    fn rebuild_and_send(&mut self) {
        let edges: Vec<Edge> = self
            .connections
            .iter()
            .map(|&(from, to)| Edge { from, to })
            .collect();
        match Graph::build(self.modules.clone(), edges) {
            Ok(graph) => {
                self.error.clear();
                let _ = self.graph_tx.send(GraphUpdate::new(graph));
            }
            Err(e) => {
                self.error = format!("配線が無効です（元に戻しました）: {e}");
            }
        }
    }

    /// 鍵盤入力(freq/gate)をこのタブのグラフのOscillator/Envelopeへ反映する。
    /// `main.rs`の`Simple`モードと共通の`keyboard_row`ヘルパーから呼ばれる。
    pub fn set_note(&self, freq: Option<f32>, gate: bool) {
        if let Some(freq) = freq
            && let ModuleParams::Oscillator { freq: f, .. } = &self.modules[0].params
        {
            f.store(freq, Ordering::Relaxed);
        }
        if let ModuleParams::Envelope { gate: g, .. } = &self.modules[2].params {
            g.store(gate, Ordering::Relaxed);
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.label(
            "ノードをドラッグで移動 / 右の丸からドラッグで配線 / 配線をクリックで削除 / \
             背景ドラッグでパン / ノードをクリックでパラメータ表示（MIDI未対応、A-K鍵盤のみ）",
        );
        ui.horizontal(|ui| {
            if ui.button("配線をリセット").clicked() {
                self.connections = default_connections();
                self.rebuild_and_send();
            }
            if !self.error.is_empty() {
                ui.colored_label(egui::Color32::from_rgb(255, 140, 140), &self.error);
            }
        });
        ui.separator();

        egui::Panel::right("patch_params")
            .resizable(false)
            .default_size(220.0)
            .show(ui, |ui| self.param_panel(ui));

        egui::CentralPanel::default().show(ui, |ui| self.canvas(ui));
    }

    fn param_panel(&mut self, ui: &mut egui::Ui) {
        let Some(idx) = self.selected else {
            ui.label("(ノードをクリックしてパラメータを表示)");
            return;
        };
        ui.heading(NODE_TITLES[idx]);
        match &self.modules[idx].params {
            ModuleParams::Oscillator { waveform, .. } => {
                ui.label(format!(
                    "waveform index: {} (Simpleタブと違い波形選択UIは未実装)",
                    waveform.load(Ordering::Relaxed)
                ));
            }
            ModuleParams::Filter { cutoff, resonance } => {
                slider(ui, "Cutoff", cutoff, 20.0..=12000.0, true, " Hz");
                slider(ui, "Resonance", resonance, 0.0..=0.95, false, "");
            }
            ModuleParams::Envelope { attack, decay, sustain, release, .. } => {
                slider(ui, "Attack", attack, 0.001..=3.0, true, " s");
                slider(ui, "Decay", decay, 0.001..=3.0, true, " s");
                slider(ui, "Sustain", sustain, 0.0..=1.0, false, "");
                slider(ui, "Release", release, 0.001..=4.0, true, " s");
            }
            ModuleParams::Lfo { rate, depth } => {
                slider(ui, "Rate", rate, 0.1..=15.0, true, " Hz");
                slider(ui, "Depth", depth, 0.0..=1.0, false, "");
            }
            ModuleParams::Destination { gain, .. } => {
                slider(ui, "Gain", gain, 0.0..=1.0, false, "");
            }
        }
    }

    fn canvas(&mut self, ui: &mut egui::Ui) {
        ui.ctx().request_repaint();

        let (canvas_rect, _) = ui.allocate_exact_size(ui.available_size(), egui::Sense::hover());
        let painter = ui.painter_at(canvas_rect);
        painter.rect_filled(canvas_rect, 0.0, egui::Color32::from_gray(22));
        let offset = canvas_rect.min.to_vec2() + self.canvas_offset;

        let grid = 40.0;
        let start_x = canvas_rect.min.x - (offset.x % grid);
        let start_y = canvas_rect.min.y - (offset.y % grid);
        let mut x = start_x;
        while x < canvas_rect.max.x {
            let mut y = start_y;
            while y < canvas_rect.max.y {
                painter.circle_filled(egui::pos2(x, y), 1.0, egui::Color32::from_gray(50));
                y += grid;
            }
            x += grid;
        }

        let mut any_node_dragged = false;
        let mut input_ports: Vec<(usize, egui::Pos2)> = Vec::new();
        let mut clicked_node: Option<usize> = None;

        for idx in 0..NUM_NODES {
            let rect = egui::Rect::from_min_size(self.node_pos[idx] + offset, NODE_SIZE);
            let body_id = ui.id().with(("patch_ui_node", idx));
            let body_resp = ui.interact(rect, body_id, egui::Sense::click_and_drag());
            if body_resp.dragged() {
                self.node_pos[idx] += body_resp.drag_delta();
                any_node_dragged = true;
            }
            if body_resp.clicked() {
                clicked_node = Some(idx);
            }
            let rect = egui::Rect::from_min_size(self.node_pos[idx] + offset, NODE_SIZE);

            let fill = if self.selected == Some(idx) {
                egui::Color32::from_rgb(70, 95, 85)
            } else {
                egui::Color32::from_rgb(45, 65, 58)
            };
            painter.rect_filled(rect, 6.0, fill);
            painter.rect_stroke(
                rect,
                6.0,
                egui::Stroke::new(1.5, egui::Color32::from_gray(190)),
                egui::StrokeKind::Outside,
            );
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                NODE_TITLES[idx],
                egui::FontId::proportional(14.0),
                egui::Color32::WHITE,
            );

            if HAS_PORTS[idx] {
                let out_pos = rect.right_center();
                let out_rect = egui::Rect::from_center_size(out_pos, egui::Vec2::splat(PORT_RADIUS * 2.0));
                let out_id = ui.id().with(("patch_ui_out", idx));
                let out_resp = ui.interact(out_rect, out_id, egui::Sense::drag());
                if out_resp.drag_started() {
                    self.drag_wire = Some(DragWire { from_node: idx, from_pos: out_pos });
                }
                painter.circle_filled(out_pos, PORT_RADIUS, egui::Color32::from_rgb(120, 200, 160));

                let in_pos = rect.left_center();
                input_ports.push((idx, in_pos));
                painter.circle_filled(in_pos, PORT_RADIUS, egui::Color32::from_rgb(200, 160, 120));
            }
        }

        if let Some(idx) = clicked_node {
            self.selected = Some(idx);
        }

        // 配線の削除: ワイヤーにカーソルを近づけるとハイライトし、クリックで削除する。
        let hover_pos = ui.ctx().pointer_hover_pos();
        let hovered_wire = self.drag_wire.is_none().then(|| {
            hover_pos.and_then(|p| {
                self.connections.iter().position(|&(from, to)| {
                    let a = egui::Rect::from_min_size(self.node_pos[from] + offset, NODE_SIZE)
                        .right_center();
                    let b = egui::Rect::from_min_size(self.node_pos[to] + offset, NODE_SIZE)
                        .left_center();
                    point_near_bezier(a, b, p, PORT_RADIUS * 1.5)
                })
            })
        }).flatten();

        for (i, &(from, to)) in self.connections.iter().enumerate() {
            let a = egui::Rect::from_min_size(self.node_pos[from] + offset, NODE_SIZE).right_center();
            let b = egui::Rect::from_min_size(self.node_pos[to] + offset, NODE_SIZE).left_center();
            let color = if hovered_wire == Some(i) {
                egui::Color32::from_rgb(255, 140, 140)
            } else {
                egui::Color32::from_rgb(150, 210, 255)
            };
            draw_wire(&painter, a, b, color);
        }

        if let Some(i) = hovered_wire
            && clicked_node.is_none()
            && ui.input(|inp| inp.pointer.primary_clicked())
        {
            self.connections.remove(i);
            self.rebuild_and_send();
        }

        if let Some(drag) = &self.drag_wire {
            let cur = ui.ctx().pointer_latest_pos().unwrap_or(drag.from_pos);
            draw_wire(&painter, drag.from_pos, cur, egui::Color32::from_rgb(255, 220, 140));

            if ui.input(|i| i.pointer.primary_released()) {
                let hit = input_ports
                    .iter()
                    .find(|(_, pos)| pos.distance(cur) < PORT_RADIUS * 2.5)
                    .map(|(idx, _)| *idx);
                if let Some(to) = hit {
                    let from = drag.from_node;
                    if to != from && !self.connections.contains(&(from, to)) {
                        self.connections.push((from, to));
                        self.rebuild_and_send();
                    }
                }
                self.drag_wire = None;
            }
        }

        let bg_id = ui.id().with("patch_ui_bg");
        let bg_resp = ui.interact(canvas_rect, bg_id, egui::Sense::drag());
        if bg_resp.dragged() && !any_node_dragged && self.drag_wire.is_none() {
            self.canvas_offset += bg_resp.drag_delta();
        }
    }
}

fn slider(
    ui: &mut egui::Ui,
    label: &str,
    param: &AtomicF32,
    range: std::ops::RangeInclusive<f32>,
    logarithmic: bool,
    suffix: &str,
) {
    let mut value = param.load(Ordering::Relaxed);
    let mut s = egui::Slider::new(&mut value, range).text(label).suffix(suffix);
    if logarithmic {
        s = s.logarithmic(true);
    }
    if ui.add(s).changed() {
        param.store(value, Ordering::Relaxed);
    }
}

fn bezier_control_points(from: egui::Pos2, to: egui::Pos2) -> (egui::Pos2, egui::Pos2) {
    let dx = ((to.x - from.x).abs() * 0.5).max(30.0);
    (from + egui::vec2(dx, 0.0), to - egui::vec2(dx, 0.0))
}

fn draw_wire(painter: &egui::Painter, from: egui::Pos2, to: egui::Pos2, color: egui::Color32) {
    let (c1, c2) = bezier_control_points(from, to);
    let bezier = egui::epaint::CubicBezierShape::from_points_stroke(
        [from, c1, c2, to],
        false,
        egui::Color32::TRANSPARENT,
        egui::Stroke::new(2.5, color),
    );
    painter.add(bezier);
}

fn cubic_bezier_point(p0: egui::Pos2, p1: egui::Pos2, p2: egui::Pos2, p3: egui::Pos2, t: f32) -> egui::Pos2 {
    let mt = 1.0 - t;
    let (a, b, c, d) = (mt * mt * mt, 3.0 * mt * mt * t, 3.0 * mt * t * t, t * t * t);
    egui::pos2(
        a * p0.x + b * p1.x + c * p2.x + d * p3.x,
        a * p0.y + b * p1.y + c * p2.y + d * p3.y,
    )
}

/// ワイヤー削除のクリック当たり判定: `point`が`from`→`to`のベジェ曲線上
/// (`threshold`px以内)にあるかを、曲線をサンプリングして近似判定する。
fn point_near_bezier(from: egui::Pos2, to: egui::Pos2, point: egui::Pos2, threshold: f32) -> bool {
    let (c1, c2) = bezier_control_points(from, to);
    const SAMPLES: u32 = 24;
    (0..=SAMPLES).any(|i| {
        let t = i as f32 / SAMPLES as f32;
        cubic_bezier_point(from, c1, c2, to, t).distance(point) < threshold
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn point_on_straight_wire_is_detected() {
        let from = egui::pos2(0.0, 0.0);
        let to = egui::pos2(200.0, 0.0);
        // 直線に近いケース(dxがdyを圧倒)では曲線はほぼfrom-to線分に一致する。
        assert!(point_near_bezier(from, to, egui::pos2(100.0, 0.0), 5.0));
    }

    #[test]
    fn point_far_from_wire_is_not_detected() {
        let from = egui::pos2(0.0, 0.0);
        let to = egui::pos2(200.0, 0.0);
        assert!(!point_near_bezier(from, to, egui::pos2(100.0, 100.0), 5.0));
    }

    #[test]
    fn point_near_curved_wire_endpoint_is_detected() {
        // fromとtoが縦にずれている(曲線が大きく湾曲する)ケースでも端点付近は検出できる。
        let from = egui::pos2(0.0, 0.0);
        let to = egui::pos2(50.0, 200.0);
        assert!(point_near_bezier(from, to, from, 1.0));
        assert!(point_near_bezier(from, to, to, 1.0));
    }
}
