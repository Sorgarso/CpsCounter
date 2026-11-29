use crate::ui::theme::{ACCENT, CLOSE_HOVER, CLOSE_IDLE, MUTED};
use egui::{Color32, Stroke, Vec2, pos2};

pub(crate) fn close_button(ui: &mut egui::Ui) -> egui::Response {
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
    let background = CLOSE_IDLE.lerp_to_gamma(CLOSE_HOVER, hover);
    let foreground = MUTED.lerp_to_gamma(Color32::WHITE, hover);
    let painter = ui.painter();
    painter.rect_filled(rect, 8, background);
    if response.has_focus() {
        painter.rect_stroke(rect, 8, Stroke::new(1.0, ACCENT), egui::StrokeKind::Inside);
    }
    let center = rect.center();
    let distance = 4.5;
    let stroke = Stroke::new(1.6, foreground);
    painter.line_segment(
        [
            pos2(center.x - distance, center.y - distance),
            pos2(center.x + distance, center.y + distance),
        ],
        stroke,
    );
    painter.line_segment(
        [
            pos2(center.x - distance, center.y + distance),
            pos2(center.x + distance, center.y - distance),
        ],
        stroke,
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}
