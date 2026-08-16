//! `#628878`（nattsuの個人識別色、名前の電話キーパッド変換由来）を基調にした
//! egui全体のテーマ設定。詳細はnattsu-hubの`profile/preferences.md`の美意識メモ
//! （「シンプルだが情報量は多い／装飾は少ない」「落ち着いた灰色」）を参照。
//! eguiの既定ダークテーマ（青系アクセント）を置き換えるだけで、装飾は増やさない。

use eframe::egui;

pub const ACCENT: egui::Color32 = egui::Color32::from_rgb(0x62, 0x88, 0x78);

const PANEL_BG: egui::Color32 = egui::Color32::from_gray(24);

/// Patchタブのキャンバス配色。ACCENTと調和する落ち着いた色調に揃える
/// （既定の原色的な緑/オレンジ/青ではなく、彩度を落としたバリエーション）。
pub const NODE_FILL: egui::Color32 = egui::Color32::from_rgb(42, 52, 47);
pub const NODE_FILL_SELECTED: egui::Color32 = egui::Color32::from_rgb(70, 92, 82);
pub const PORT_OUT: egui::Color32 = egui::Color32::from_rgb(120, 168, 148);
pub const PORT_IN: egui::Color32 = egui::Color32::from_rgb(176, 156, 120);
/// 通常時の配線色。ドラッグ中・削除ハイライトとは意味が異なるため別定数。
pub const WIRE_NORMAL: egui::Color32 = egui::Color32::from_rgb(150, 190, 205);
pub const WIRE_DRAGGING: egui::Color32 = egui::Color32::from_rgb(214, 188, 120);
pub const WIRE_DELETE_HOVER: egui::Color32 = egui::Color32::from_rgb(196, 110, 110);

pub fn apply(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();

    visuals.hyperlink_color = ACCENT;
    visuals.selection.bg_fill = ACCENT;
    visuals.selection.stroke.color = egui::Color32::from_rgb(190, 214, 202);

    visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(58, 74, 68);
    visuals.widgets.hovered.weak_bg_fill = egui::Color32::from_rgb(58, 74, 68);
    visuals.widgets.active.bg_fill = egui::Color32::from_rgb(74, 98, 88);
    visuals.widgets.active.weak_bg_fill = egui::Color32::from_rgb(74, 98, 88);
    visuals.widgets.active.fg_stroke.color = egui::Color32::from_rgb(220, 232, 226);

    visuals.panel_fill = PANEL_BG;
    visuals.window_fill = PANEL_BG;
    visuals.extreme_bg_color = egui::Color32::from_gray(16);

    ctx.set_visuals(visuals);
}
