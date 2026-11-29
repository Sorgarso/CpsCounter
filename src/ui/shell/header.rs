use crate::ui::{
    components::{card::label, header_button},
    state::App,
    theme::*,
};
use egui::{Color32, CornerRadius, Rect, Sense, Stroke, Ui, pos2, vec2};

pub(crate) fn draw(app: &mut App, ui: &mut Ui, header: Rect) {
    let p = ui.painter();
    p.rect_filled(
        header,
        CornerRadius {
            nw: 20,
            ne: 20,
            sw: 0,
            se: 0,
        },
        Color32::from_rgb(20, 18, 25),
    );
    p.line_segment(
        [header.left_bottom(), header.right_bottom()],
        Stroke::new(1.0, BORDER),
    );
    let close = Rect::from_center_size(header.right_center() - vec2(25.0, 0.0), vec2(35.0, 35.0));
    let minimize = close.translate(vec2(-38.0, 0.0));
    let drag = Rect::from_min_max(header.min, pos2(minimize.left() - 6.0, header.bottom()));
    if ui
        .interact(drag, ui.id().with("window-drag"), Sense::drag())
        .drag_started_by(egui::PointerButton::Primary)
    {
        app.drag_requested = true;
    }
    if let Some(logo) = &app.logo {
        p.image(
            logo.id(),
            Rect::from_center_size(header.left_center() + vec2(27.0, 0.0), vec2(27.0, 27.0)),
            Rect::from_min_max(pos2(0.03, 0.03), pos2(0.97, 0.97)),
            Color32::WHITE,
        );
    }
    label(
        p,
        header.left_center() + vec2(49.0, 0.0),
        egui::Align2::LEFT_CENTER,
        "cps counter",
        15.0,
        TEXT,
    );
    let mut button_ui = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("minimize")
            .max_rect(minimize),
    );
    if header_button::minimize_button::minimize_button(&mut button_ui).clicked() {
        app.minimize_requested = true;
    }
    let mut button_ui = ui.new_child(egui::UiBuilder::new().id_salt("close").max_rect(close));
    if header_button::close_button::close_button(&mut button_ui).clicked() {
        app.close_requested = true;
    }
}
