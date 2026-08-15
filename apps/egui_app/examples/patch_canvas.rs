//! 自由配線キャンバスの見た目・操作感だけを検証する使い捨てプロトタイプ。
//! 実際の音声信号には一切繋がらない（ノード名は今のシグナルチェーンの実名を
//! 借りているだけの見た目）。本体(src/main.rs)・audio_engineには一切触れない。
//!
//! **実際に配線が音へ反映されるのは本体の「Patch」タブ**
//! （`src/main.rs`起動後、上部のSimple/Patch切り替え。実装は`src/patch_ui.rs`）。
//! こちらはそれ以前の、見た目だけの検証用に残してある。
//!
//! 実行: cargo run --example patch_canvas -p synth_app

use eframe::egui;

const NODE_SIZE: egui::Vec2 = egui::vec2(140.0, 70.0);
const PORT_RADIUS: f32 = 6.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct NodeId(usize);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PortSide {
    Input,
    Output,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct PortRef {
    node: NodeId,
    side: PortSide,
}

struct Node {
    id: NodeId,
    title: &'static str,
    /// キャンバス座標系（パンのオフセットは含まない）での左上位置。
    pos: egui::Pos2,
}

struct Connection {
    from: PortRef,
    to: PortRef,
}

struct DragWire {
    from: PortRef,
    from_pos: egui::Pos2,
}

struct PatchCanvasApp {
    nodes: Vec<Node>,
    connections: Vec<Connection>,
    canvas_offset: egui::Vec2,
    drag_wire: Option<DragWire>,
}

impl Default for PatchCanvasApp {
    fn default() -> Self {
        let nodes = vec![
            Node { id: NodeId(0), title: "Oscillator", pos: egui::pos2(40.0, 60.0) },
            Node { id: NodeId(1), title: "Filter", pos: egui::pos2(260.0, 40.0) },
            Node { id: NodeId(2), title: "ADSR", pos: egui::pos2(260.0, 180.0) },
            Node { id: NodeId(3), title: "Output", pos: egui::pos2(480.0, 110.0) },
        ];
        Self {
            nodes,
            connections: Vec::new(),
            canvas_offset: egui::Vec2::ZERO,
            drag_wire: None,
        }
    }
}

fn node_rect(node: &Node, offset: egui::Vec2) -> egui::Rect {
    egui::Rect::from_min_size(node.pos + offset, NODE_SIZE)
}

fn port_pos(rect: egui::Rect, side: PortSide) -> egui::Pos2 {
    match side {
        PortSide::Input => rect.left_center(),
        PortSide::Output => rect.right_center(),
    }
}

fn draw_wire(painter: &egui::Painter, from: egui::Pos2, to: egui::Pos2, color: egui::Color32) {
    let dx = ((to.x - from.x).abs() * 0.5).max(30.0);
    let c1 = from + egui::vec2(dx, 0.0);
    let c2 = to - egui::vec2(dx, 0.0);
    let bezier = egui::epaint::CubicBezierShape::from_points_stroke(
        [from, c1, c2, to],
        false,
        egui::Color32::TRANSPARENT,
        egui::Stroke::new(2.5, color),
    );
    painter.add(bezier);
}

impl eframe::App for PatchCanvasApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // ワイヤーをドラッグ中の追従・接続済みワイヤーの再描画のため常時再描画。
        ui.ctx().request_repaint();

        ui.label("配線プロトタイプ（見た目のみ・実際の音声には繋がりません）");
        ui.label("ノードをドラッグで移動 / ポート(丸)からドラッグで配線 / 背景ドラッグでパン");
        ui.separator();

        let (canvas_rect, _) = ui.allocate_exact_size(ui.available_size(), egui::Sense::hover());
        let painter = ui.painter_at(canvas_rect);
        painter.rect_filled(canvas_rect, 0.0, egui::Color32::from_gray(22));

        let offset = canvas_rect.min.to_vec2() + self.canvas_offset;

        // 「無限キャンバス」感の最小限の目印: パンに追従する薄いドットグリッド。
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
        let mut input_ports: Vec<(PortRef, egui::Pos2)> = Vec::new();

        for node in &mut self.nodes {
            let rect = node_rect(node, offset);
            let body_id = ui.id().with(("patch_node", node.id.0));
            let body_resp = ui.interact(rect, body_id, egui::Sense::drag());
            if body_resp.dragged() {
                node.pos += body_resp.drag_delta();
                any_node_dragged = true;
            }
            let rect = node_rect(node, offset); // ドラッグ後の位置で描画する

            painter.rect_filled(rect, 6.0, egui::Color32::from_rgb(45, 65, 58));
            painter.rect_stroke(
                rect,
                6.0,
                egui::Stroke::new(1.5, egui::Color32::from_gray(190)),
                egui::StrokeKind::Outside,
            );
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                node.title,
                egui::FontId::proportional(14.0),
                egui::Color32::WHITE,
            );

            // 出力ポート（右）: ここからドラッグでワイヤーを引き出す。
            let out_pos = port_pos(rect, PortSide::Output);
            let out_rect = egui::Rect::from_center_size(out_pos, egui::Vec2::splat(PORT_RADIUS * 2.0));
            let out_id = ui.id().with(("patch_out", node.id.0));
            let out_resp = ui.interact(out_rect, out_id, egui::Sense::drag());
            if out_resp.drag_started() {
                self.drag_wire = Some(DragWire {
                    from: PortRef { node: node.id, side: PortSide::Output },
                    from_pos: out_pos,
                });
            }
            painter.circle_filled(out_pos, PORT_RADIUS, egui::Color32::from_rgb(120, 200, 160));

            // 入力ポート（左）: ワイヤーのリリース先として当たり判定だけ持つ。
            let in_pos = port_pos(rect, PortSide::Input);
            input_ports.push((PortRef { node: node.id, side: PortSide::Input }, in_pos));
            painter.circle_filled(in_pos, PORT_RADIUS, egui::Color32::from_rgb(200, 160, 120));
        }

        // 確定済みの配線を毎フレーム再描画（ノードが動けば追従する）。
        for conn in &self.connections {
            let from_pos = self
                .nodes
                .iter()
                .find(|n| n.id == conn.from.node)
                .map(|n| port_pos(node_rect(n, offset), conn.from.side));
            let to_pos = self
                .nodes
                .iter()
                .find(|n| n.id == conn.to.node)
                .map(|n| port_pos(node_rect(n, offset), conn.to.side));
            if let (Some(a), Some(b)) = (from_pos, to_pos) {
                draw_wire(&painter, a, b, egui::Color32::from_rgb(150, 210, 255));
            }
        }

        // ドラッグ中のワイヤー: カーソルまで追従描画し、離したら入力ポート上か判定する。
        if let Some(drag) = &self.drag_wire {
            let cur = ui
                .ctx()
                .pointer_latest_pos()
                .unwrap_or(drag.from_pos);
            draw_wire(&painter, drag.from_pos, cur, egui::Color32::from_rgb(255, 220, 140));

            if ui.input(|i| i.pointer.primary_released()) {
                let hit = input_ports
                    .iter()
                    .find(|(_, pos)| pos.distance(cur) < PORT_RADIUS * 2.5)
                    .map(|(port_ref, _)| *port_ref);
                if let Some(to) = hit
                    && to.node != drag.from.node
                {
                    self.connections.push(Connection { from: drag.from, to });
                }
                self.drag_wire = None;
            }
        }

        // 背景（ノード・ポート以外）のドラッグでキャンバス全体をパンする。
        let bg_id = ui.id().with("patch_canvas_bg");
        let bg_resp = ui.interact(canvas_rect, bg_id, egui::Sense::drag());
        if bg_resp.dragged() && !any_node_dragged && self.drag_wire.is_none() {
            self.canvas_offset += bg_resp.drag_delta();
        }
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([720.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        "synth-builder — patch canvas prototype",
        options,
        Box::new(|_cc| Ok(Box::new(PatchCanvasApp::default()))),
    )
}
