use crate::ui::{components::card::label, theme::*};
use egui::{Painter, Pos2, Shape, Stroke, vec2};
use std::f32::consts::{FRAC_PI_2, TAU};

pub(crate) fn gauge(p: &Painter, center: Pos2, value: &str, progress: f32) {
    const RADIUS: f32 = 74.0;
    p.circle_filled(center, 64.0, egui::Color32::from_rgb(20, 17, 25));
    p.circle_stroke(center, 82.0, Stroke::new(1.0, ACCENT.gamma_multiply(0.17)));
    p.circle_stroke(center, RADIUS, Stroke::new(9.0, WIDGET));
    p.circle_stroke(center, 64.0, Stroke::new(1.0, ACCENT.gamma_multiply(0.15)));
    let start = center - vec2(0.0, RADIUS);
    if progress <= 0.0 {
        p.circle_filled(start, 3.0, ACCENT.gamma_multiply(0.48));
    } else if progress == 1.0 {
        p.circle_stroke(
            center,
            RADIUS,
            Stroke::new(16.0, ACCENT.gamma_multiply(0.12)),
        );
        p.circle_stroke(center, RADIUS, Stroke::new(9.0, ACCENT));
    } else {
        let segments = (96.0 * progress).ceil() as usize;
        let arc: Vec<_> = (0..=segments)
            .map(|i| {
                let angle = -FRAC_PI_2 + TAU * progress * i as f32 / segments as f32;
                center + RADIUS * vec2(angle.cos(), angle.sin())
            })
            .collect();
        let end = arc[segments];
        p.add(Shape::line(
            arc.clone(),
            Stroke::new(17.0, ACCENT.gamma_multiply(0.12)),
        ));
        p.add(Shape::line(arc, Stroke::new(9.0, ACCENT)));
        for cap in [start, end] {
            p.circle_filled(cap, 4.5, ACCENT);
        }
    }
    label(
        p,
        center - vec2(0.0, 10.0),
        egui::Align2::CENTER_CENTER,
        value,
        49.0,
        TEXT,
    );
    label(
        p,
        center + vec2(0.0, 25.0),
        egui::Align2::CENTER_CENTER,
        "CURRENT CPS",
        11.0,
        MUTED,
    );
}
