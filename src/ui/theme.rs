use egui::{Color32, Stroke, Theme, Vec2};
pub const BG: Color32 = Color32::from_rgb(15, 14, 19);
pub const CARD: Color32 = Color32::from_rgb(23, 21, 28);
pub const BORDER: Color32 = Color32::from_rgb(40, 36, 47);
pub const WIDGET: Color32 = Color32::from_rgb(29, 26, 35);
pub const HOVER: Color32 = Color32::from_rgb(40, 35, 46);
pub const TEXT: Color32 = Color32::from_rgb(240, 236, 244);
pub const MUTED: Color32 = Color32::from_rgb(138, 128, 150);
pub const ACCENT: Color32 = Color32::from_rgb(217, 163, 191);
pub const CLOSE_IDLE: Color32 = Color32::TRANSPARENT;
pub const CLOSE_HOVER: Color32 = Color32::from_rgb(232, 90, 110);
pub const MIN_IDLE: Color32 = Color32::TRANSPARENT;
pub const MIN_HOVER: Color32 = Color32::from_rgb(46, 41, 53);
pub fn apply_theme(ctx: &egui::Context) {
    ctx.set_visuals(egui::Visuals::dark());
    ctx.style_mut_of(Theme::Dark, |s| {
        s.visuals.panel_fill = BG;
        s.visuals.window_fill = CARD;
        s.visuals.override_text_color = Some(TEXT);
        s.spacing.item_spacing = Vec2::new(8.0, 8.0);
        s.spacing.button_padding = Vec2::new(14.0, 8.0);
        s.visuals.widgets.inactive.bg_fill = WIDGET;
        s.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
        s.visuals.widgets.hovered.bg_fill = HOVER;
        s.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
    });
}
