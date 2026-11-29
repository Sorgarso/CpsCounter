use crate::ui::theme::*;
use egui::{Align2, Color32, FontId, Painter, Rect, Shape, Stroke, StrokeKind, vec2};

pub(crate) fn label(
    p: &Painter,
    pos: egui::Pos2,
    align: Align2,
    text: &str,
    size: f32,
    color: Color32,
) {
    p.text(pos, align, text, FontId::proportional(size), color);
}

pub(crate) fn panel(p: &Painter, rect: Rect) {
    p.rect_filled(
        rect.translate(vec2(0.0, 2.0)),
        13,
        Color32::from_black_alpha(45),
    );
    p.rect_filled(rect, 13, CARD);
    p.rect_stroke(rect, 13, Stroke::new(1.0, BORDER), StrokeKind::Inside);
}

pub(crate) fn stat_card(
    p: &Painter,
    card: Rect,
    title: &str,
    value: &str,
    sub_title: &str,
    sub_value: &str,
    speed: bool,
) {
    panel(p, card);
    let icon = Rect::from_center_size(card.right_top() + vec2(-29.0, 30.0), vec2(27.0, 27.0));
    p.rect_filled(icon, 7, ACCENT.gamma_multiply(0.12));
    let center = icon.center();
    let stroke = Stroke::new(1.3, ACCENT);
    if speed {
        p.add(Shape::line(
            [
                (-7.0, 0.0),
                (-4.0, 0.0),
                (-2.0, -4.0),
                (1.0, 4.0),
                (3.0, 0.0),
                (7.0, 0.0),
            ]
            .map(|(x, y)| center + vec2(x, y))
            .to_vec(),
            stroke,
        ));
    } else {
        p.add(Shape::closed_line(
            [(-4.0, -6.0), (6.0, 0.0), (1.5, 1.0), (0.0, 5.0)]
                .map(|(x, y)| center + vec2(x, y))
                .to_vec(),
            stroke,
        ));
    }
    let origin = card.min + vec2(15.0, 0.0);
    label(
        p,
        origin + vec2(0.0, 16.0),
        Align2::LEFT_TOP,
        title,
        11.0,
        MUTED,
    );
    let value_size = (30.0 * 8.0 / value.len().max(8) as f32).max(12.0);
    label(
        p,
        origin + vec2(0.0, 49.0),
        Align2::LEFT_CENTER,
        value,
        value_size,
        TEXT,
    );
    p.hline(
        origin.x..=(card.right() - 15.0),
        card.top() + 74.0,
        Stroke::new(1.0, BORDER),
    );
    label(
        p,
        origin + vec2(0.0, 101.0),
        Align2::LEFT_CENTER,
        sub_title,
        11.0,
        MUTED,
    );
    label(
        p,
        card.right_top() + vec2(-15.0, 101.0),
        Align2::RIGHT_CENTER,
        sub_value,
        if speed { 20.0 } else { 16.0 },
        if speed { ACCENT } else { TEXT },
    );
}
