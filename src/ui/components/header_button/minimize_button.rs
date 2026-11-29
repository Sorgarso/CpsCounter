use crate::ui::theme::{ACCENT, MIN_HOVER, MIN_IDLE, MUTED};
use egui::{Color32, Stroke, Vec2, pos2};

pub(crate) fn minimize_button(ui: &mut egui::Ui) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(35.0), egui::Sense::click());
    let hover = ui.ctx().animate_bool_with_time(
        response.id.with("hover"),
        response.contains_pointer(),
        0.2,
    );
    let press = ui.ctx().animate_bool_with_time(
        response.id.with("press"),
        response.is_pointer_button_down_on(),
        0.1,
    );
    let rect = rect.shrink(press * 1.5);
    let background = MIN_IDLE.lerp_to_gamma(MIN_HOVER, hover);
    let foreground = MUTED.lerp_to_gamma(Color32::WHITE, hover);
    let painter = ui.painter();
    painter.rect_filled(rect, 8, background);
    if response.has_focus() {
        painter.rect_stroke(rect, 8, Stroke::new(1.0, ACCENT), egui::StrokeKind::Inside);
    }
    let center = rect.center();
    painter.line_segment(
        [
            pos2(center.x - 5.5, center.y),
            pos2(center.x + 5.5, center.y),
        ],
        Stroke::new(1.6, foreground),
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}
