use crate::ui::{
    components::{
        card::{label, stat_card},
        chart, ring,
    },
    shell::header,
    state::App,
    theme::*,
};
use egui::{Align2, Rect, Stroke, StrokeKind, Vec2, pos2, vec2};
use std::time::{Duration, Instant};

const HEADER_HEIGHT: f32 = 42.0;
const CARD_SIZE: Vec2 = Vec2::new(190.0, 128.0);
const CHART_HEIGHT: f32 = 170.0;

struct Layout {
    header: Rect,
    body: Rect,
    left_card: Rect,
    right_card: Rect,
    gauge: egui::Pos2,
    chart: Rect,
    live: Rect,
}
impl Layout {
    fn new(full: Rect) -> Self {
        let header = Rect::from_min_size(full.min, vec2(full.width(), HEADER_HEIGHT));
        let body = Rect::from_min_max(pos2(full.left(), header.bottom()), full.max);
        let center_x = full.center().x;
        let content_width = (full.width() - 48.0).clamp(0.0, 760.0);
        let live = Rect::from_center_size(pos2(center_x, full.bottom() - 28.0), vec2(66.0, 24.0));
        let chart = Rect::from_center_size(
            pos2(center_x, live.top() - 14.0 - CHART_HEIGHT / 2.0),
            vec2(content_width, CHART_HEIGHT),
        );
        let gauge = pos2(center_x, body.top() + 163.0);
        let left_card =
            Rect::from_min_size(pos2(chart.left(), gauge.y - CARD_SIZE.y / 2.0), CARD_SIZE);
        let right_card = left_card.translate(vec2(chart.width() - CARD_SIZE.x, 0.0));
        Self {
            header,
            body,
            left_card,
            right_card,
            gauge,
            chart,
            live,
        }
    }
}
pub fn draw(ui: &mut egui::Ui, app: &mut App) {
    app.ui(ui);
}
impl App {
    pub(crate) fn ui(&mut self, ui: &mut egui::Ui) {
        let layout = Layout::new(ui.max_rect());
        let now = Instant::now();
        let presses=ui.input(|input|input.events.iter().filter(|event|matches!(event,egui::Event::PointerButton{pos,button:egui::PointerButton::Primary,pressed:true,..} if layout.body.contains(*pos))).count());
        self.update_cps(now, presses);
        let animated_cps = ui.ctx().animate_value_with_time(
            ui.id().with("animated-cps"),
            self.clicks.len() as f32,
            0.12,
        );
        let animated_total = ui.ctx().animate_value_with_time(
            ui.id().with("animated-total"),
            self.total as f32,
            0.18,
        );
        let animated_best =
            ui.ctx()
                .animate_value_with_time(ui.id().with("animated-best"), self.best as f32, 0.12);
        let p = ui.painter().clone();
        p.rect_filled(ui.max_rect(), 20, BG);
        p.rect_stroke(
            ui.max_rect().shrink(0.5),
            20,
            Stroke::new(1.0, egui::Color32::from_white_alpha(22)),
            StrokeKind::Inside,
        );
        header::draw(self, ui, layout.header);
        let x = layout.gauge.x;
        let y = layout.body.top();
        label(
            &p,
            pos2(x, y + 30.0),
            Align2::CENTER_CENTER,
            "CPS Counter",
            27.0,
            TEXT,
        );
        label(
            &p,
            pos2(x, y + 54.0),
            Align2::CENTER_CENTER,
            "Track your clicking speed in real time",
            12.0,
            MUTED,
        );
        let current = format!("{animated_cps:.0}");
        let total = format!("{animated_total:.0}");
        let best = format!("{animated_best:.0}");
        let elapsed = now.duration_since(self.started).as_secs();
        stat_card(
            &p,
            layout.left_card,
            "CURRENT CPS",
            &current,
            "PEAK CPS",
            &best,
            true,
        );
        stat_card(
            &p,
            layout.right_card,
            "TOTAL CLICKS",
            &total,
            "SESSION TIME",
            &format!(
                "{:02}:{:02}:{:02}",
                elapsed / 3600,
                elapsed / 60 % 60,
                elapsed % 60
            ),
            false,
        );
        ring::gauge(
            &p,
            layout.gauge,
            &current,
            (animated_cps / 100.0).clamp(0.0, 1.0),
        );
        chart::draw(self, ui, layout.chart, now);
        p.rect_filled(layout.live, 12, WIDGET);
        p.rect_stroke(
            layout.live,
            12,
            Stroke::new(1.0, BORDER),
            StrokeKind::Inside,
        );
        let dot = layout.live.left_center() + vec2(15.0, 0.0);
        p.circle_filled(dot, 5.5, ACCENT.gamma_multiply(0.18));
        p.circle_filled(dot, 2.5, ACCENT);
        label(
            &p,
            dot + vec2(10.0, 0.0),
            Align2::LEFT_CENTER,
            "Live",
            12.0,
            ACCENT,
        );
    }
    fn update_cps(&mut self, now: Instant, presses: usize) {
        while self
            .clicks
            .front()
            .is_some_and(|t| now.duration_since(*t) >= Duration::from_secs(1))
        {
            self.clicks.pop_front();
        }
        self.clicks.extend(std::iter::repeat_n(now, presses));
        self.total += presses as u64;
        self.best = self.best.max(self.clicks.len());
        if now.duration_since(self.last_sample) >= Duration::from_millis(100) {
            self.history.push_back((now, self.clicks.len()));
            self.last_sample = now;
        }
        while self
            .history
            .front()
            .is_some_and(|(t, _)| now.duration_since(*t) > Duration::from_secs(60))
        {
            self.history.pop_front();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::state::App;
    use egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Rect, pos2, vec2};
    fn press(pos: Pos2, button: PointerButton, pressed: bool) -> Event {
        Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers: Modifiers::NONE,
        }
    }
    fn frame(app: &mut App, events: Vec<Event>) {
        let raw = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(840.0, 534.0))),
            events,
            ..Default::default()
        };
        let _ = app.ctx.clone().run_ui(raw, |ui| app.ui(ui));
    }
    #[test]
    fn only_primary_presses_in_the_dashboard_count() {
        let mut app = App::new();
        let body = pos2(420.0, 200.0);
        frame(&mut app, vec![]);
        frame(
            &mut app,
            vec![
                press(pos2(200.0, 20.0), PointerButton::Primary, true),
                press(pos2(200.0, 20.0), PointerButton::Primary, false),
                press(pos2(841.0, 200.0), PointerButton::Primary, true),
                press(pos2(841.0, 200.0), PointerButton::Primary, false),
                press(body, PointerButton::Secondary, true),
                press(body, PointerButton::Secondary, false),
                press(body, PointerButton::Primary, true),
                press(body, PointerButton::Primary, false),
                press(body, PointerButton::Primary, true),
            ],
        );
        assert_eq!((app.clicks.len(), app.total, app.best), (2, 2, 2));
    }
    #[test]
    fn title_drag_starts_on_press_and_range_changes_on_click() {
        let mut app = App::new();
        frame(&mut app, vec![]);
        let title = pos2(200.0, 20.0);
        frame(&mut app, vec![press(title, PointerButton::Primary, true)]);
        assert!(app.drag_requested);
        assert_eq!(app.total, 0);
        frame(&mut app, vec![press(title, PointerButton::Primary, false)]);
        let ten = pos2(675.0, 339.0);
        frame(&mut app, vec![press(ten, PointerButton::Primary, true)]);
        frame(&mut app, vec![press(ten, PointerButton::Primary, false)]);
        assert_eq!(app.range, 10);
    }
    #[test]
    fn header_buttons_do_not_start_drag_and_trigger_independently() {
        for (position, minimize) in [(pos2(777.0, 21.0), true), (pos2(815.0, 21.0), false)] {
            let mut app = App::new();
            frame(&mut app, vec![]);
            frame(&mut app, vec![egui::Event::PointerMoved(position)]);
            frame(
                &mut app,
                vec![press(position, PointerButton::Primary, true)],
            );
            assert!(!app.drag_requested);
            frame(
                &mut app,
                vec![press(position, PointerButton::Primary, false)],
            );
            assert_eq!(app.minimize_requested, minimize);
            assert_eq!(app.close_requested, !minimize);
            assert_eq!(app.total, 0);
        }
    }
    #[test]
    fn rates_expire_at_one_second_without_losing_peak_or_total() {
        let mut app = App::new();
        let t = app.started + Duration::from_millis(100);
        app.update_cps(t, 3);
        assert_eq!(app.history.back(), Some(&(t, 3)));
        app.update_cps(t + Duration::from_secs(1), 1);
        assert_eq!((app.clicks.len(), app.total, app.best), (1, 4, 3));
        app.update_cps(t + Duration::from_secs(62), 0);
        assert_eq!(app.history.len(), 1);
        assert_eq!(app.history.back().map(|(_, v)| *v), Some(0));
    }
    #[test]
    fn smoothing_preserves_samples_without_overshoot() {
        let start = pos2(0.0, 6.0);
        let trough = pos2(10.0, 2.0);
        let end = pos2(20.0, 4.0);
        let points = chart::smooth_curve([start, trough, end]);
        assert_eq!(points.first(), Some(&start));
        assert_eq!(points.last(), Some(&end));
        assert!(points.contains(&trough));
        assert!(points.iter().all(|p| (2.0..=6.0).contains(&p.y)));
        assert!(points.windows(2).all(|pair| pair[0].x < pair[1].x));
    }
}
