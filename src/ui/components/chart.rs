use crate::ui::{
    components::card::{label, panel},
    state::App,
    theme::*,
};
use egui::{Mesh, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui, pos2, vec2};
use std::time::Instant;

const RANGES: [u64; 3] = [10, 30, 60];

pub(crate) fn draw(app: &mut App, ui: &Ui, chart: Rect, now: Instant) {
    let p = ui.painter();
    panel(p, chart);
    label(
        p,
        chart.min + vec2(17.0, 16.0),
        egui::Align2::LEFT_TOP,
        "CPS Chart",
        15.0,
        TEXT,
    );
    label(
        p,
        chart.min + vec2(17.0, 36.0),
        egui::Align2::LEFT_TOP,
        "Clicks per second over time",
        11.0,
        MUTED,
    );
    selector(app, ui, chart);
    const ROWS: usize = 4;
    let animated_range = ui.ctx().animate_value_with_time(
        ui.id().with("animated-chart-range"),
        app.range as f32,
        0.25,
    );
    let window = animated_range.max(1.0);
    let newest = app.clicks.len();
    let peak = app
        .history
        .iter()
        .rev()
        .take_while(|(t, _)| now.duration_since(*t).as_secs_f32() <= window)
        .map(|(_, v)| *v)
        .max()
        .unwrap_or(0)
        .max(newest);
    let step = peak.max(8).div_ceil(ROWS);
    let max = (step * ROWS) as f32;
    let plot = Rect::from_min_max(chart.min + vec2(39.0, 62.0), chart.max - vec2(18.0, 25.0));
    let position = |age: f32, value: usize| {
        pos2(
            plot.right() - age / window * plot.width(),
            plot.bottom() - value as f32 / max * plot.height(),
        )
    };
    for i in 0..=ROWS {
        let value = i * step;
        let y = position(0.0, value).y;
        p.hline(plot.x_range(), y, Stroke::new(1.0, BORDER));
        label(
            p,
            pos2(plot.left() - 8.0, y),
            egui::Align2::RIGHT_CENTER,
            &value.to_string(),
            11.0,
            MUTED,
        );
    }
    for i in 0..=4 {
        p.vline(
            plot.left() + plot.width() * i as f32 / 4.0,
            plot.y_range(),
            Stroke::new(1.0, BORDER.gamma_multiply(0.72)),
        );
    }
    let samples = app
        .history
        .iter()
        .filter_map(|(t, v)| {
            let age = now.duration_since(*t).as_secs_f32();
            (age > 0.0 && age <= window).then(|| {
                let target = position(age, *v);
                let animated = ui.ctx().animate_value_with_time(
                    ui.id().with((
                        "chart-sample",
                        t.duration_since(app.started).as_nanos(),
                    )),
                    target.y,
                    0.16,
                );
                pos2(target.x, animated)
            })
        })
        .chain(std::iter::once({
            let target = position(0.0, newest);
            let animated = ui.ctx().animate_value_with_time(
                ui.id().with("chart-current-value"),
                target.y,
                0.16,
            );
            pos2(target.x, animated)
        }));
    let points = smooth_curve(samples);
    let end = position(0.0, newest);
    let clipped = p.with_clip_rect(plot.expand(4.0));
    if points.len() > 1 {
        let mut fill = Mesh::default();
        for (i, point) in points.iter().enumerate() {
            fill.colored_vertex(*point, ACCENT.gamma_multiply(0.20));
            fill.colored_vertex(pos2(point.x, plot.bottom()), egui::Color32::TRANSPARENT);
            if i > 0 {
                let n = i as u32 * 2;
                fill.add_triangle(n - 2, n, n - 1);
                fill.add_triangle(n, n + 1, n - 1);
            }
        }
        clipped.add(Shape::mesh(fill));
        clipped.add(Shape::line(
            points.clone(),
            Stroke::new(5.0, ACCENT.gamma_multiply(0.12)),
        ));
        clipped.add(Shape::line(points, Stroke::new(1.8, ACCENT)));
    }
    clipped.circle_filled(end, 4.0, ACCENT.gamma_multiply(0.25));
    clipped.circle_filled(end, 2.25, ACCENT);
    let axis = plot.bottom() + 8.0;
    label(
        p,
        pos2(plot.left(), axis),
        egui::Align2::LEFT_TOP,
            &format!("−{}s", window.round() as u64),
        11.0,
        MUTED,
    );
    label(
        p,
        pos2(plot.center().x, axis),
        egui::Align2::CENTER_TOP,
            &format!("−{}s", (window / 2.0).round() as u64),
        11.0,
        MUTED,
    );
    label(
        p,
        pos2(plot.right(), axis),
        egui::Align2::RIGHT_TOP,
        "Now",
        11.0,
        MUTED,
    );
}
fn selector(app: &mut App, ui: &Ui, chart: Rect) {
    let p = ui.painter();
    let group = Rect::from_min_size(chart.right_top() + vec2(-151.0, 14.0), vec2(134.0, 30.0));
    p.rect_filled(group, 8, BG);
    p.rect_stroke(group, 8, Stroke::new(1.0, BORDER), StrokeKind::Inside);
    for (i, seconds) in RANGES.iter().copied().enumerate() {
        let rect = Rect::from_min_size(
            group.min + vec2(3.0 + i as f32 * 43.0, 3.0),
            vec2(42.0, 24.0),
        );
        let response = ui.interact(rect, ui.id().with(("chart-range", seconds)), Sense::click());
        if response.clicked() {
            app.range = seconds;
        }
        let selected = app.range == seconds;
        let hover = ui.ctx().animate_bool_with_time(
            response.id.with("hover"),
            response.hovered(),
            0.16,
        );
        let selected_mix = if selected { 1.0 } else { hover };
        if selected_mix > 0.0 {
            p.rect_filled(rect, 5, HOVER.lerp_to_gamma(ACCENT, selected_mix));
        }
        if response.has_focus() && !selected {
            p.rect_stroke(rect, 5, Stroke::new(1.0, ACCENT), StrokeKind::Inside);
        }
        label(
            p,
            rect.center(),
            egui::Align2::CENTER_CENTER,
            &format!("{seconds}s"),
            12.0,
            MUTED.lerp_to_gamma(if selected { BG } else { TEXT }, selected_mix),
        );
    }
}
pub(crate) fn smooth_curve(samples: impl IntoIterator<Item = Pos2>) -> Vec<Pos2> {
    let mut it = samples.into_iter();
    let Some(mut from) = it.next() else {
        return Vec::new();
    };
    let mut points = vec![from];
    for to in it {
        let width = to.x - from.x;
        let segments = if width >= 2.0 && from.y != to.y {
            (width / 2.0).ceil().clamp(3.0, 12.0) as usize
        } else {
            1
        };
        for i in 1..=segments {
            let t = i as f32 / segments as f32;
            let smooth = t * t * (3.0 - 2.0 * t);
            points.push(pos2(
                egui::lerp(from.x..=to.x, t),
                egui::lerp(from.y..=to.y, smooth),
            ));
        }
        from = to;
    }
    points
}
