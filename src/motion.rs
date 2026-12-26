//! Motion is local to a window. GPUI owns the frame clock and the per-element springs.
use gpui_kit as gpui;
use gpui_kit::{
    App, Context, Div, ElementId, Pixels, ScrollDelta, ScrollEvent, ScrollHandle, SpringAnimation,
    SpringConfig, SpringState, Window, point, prelude::*, px,
};
use std::time::{Duration, Instant};

pub mod liquid;
pub mod menu;

/// The optional capture driver advances the same springs by exact time steps.
/// Production builds always use the monotonic platform clock.
pub fn now() -> Instant {
    #[cfg(feature = "capture")]
    if let Some(frame) = crate::capture::frame_time() {
        return frame;
    }
    Instant::now()
}

// A little overshoot on small markers, less on split panes, none while reading.
const MARK: SpringConfig = SpringConfig::new(1156., 50., 1.);
const PANE: SpringConfig = SpringConfig::new(900., 47., 1.);
const WHEEL: SpringConfig = SpringConfig::new(1764., 84., 1.);

pub fn marker(target: f32) -> SpringAnimation<f32> {
    SpringAnimation::new(MARK).to(target).with_epsilon(0.025)
}

/// Enter once per page identity. Filtering, polling and row changes keep their position.
pub fn enter(id: impl Into<ElementId>, body: Div) -> impl IntoElement {
    Entrance {
        id: id.into(),
        body,
        style: Arrival::Page,
    }
}

/// Move away from the input without fading the text plane.
pub(crate) fn suggestions(id: impl Into<ElementId>, body: Div, up: bool) -> impl IntoElement {
    Entrance {
        id: id.into(),
        body,
        style: Arrival::Suggestions { up },
    }
}

#[derive(Clone, Copy)]
enum Arrival {
    Page,
    Suggestions { up: bool },
}

impl Arrival {
    fn frame(self, elapsed: Duration, reduced: bool) -> (f32, f32, bool) {
        let (duration, offset, tension) = match self {
            Self::Page => (Duration::from_millis(240), 12., 1.9),
            Self::Suggestions { up } => {
                (Duration::from_millis(210), if up { 6. } else { -6. }, 2.4)
            }
        };
        if reduced || elapsed >= duration {
            return (0., 1., false);
        }
        let t = elapsed.div_duration_f32(duration);
        let rest = 1. - t;
        let remaining = rest * rest * (1. - tension * t);
        let alpha = match self {
            Self::Page => 1. - 0.42 * remaining.max(0.),
            Self::Suggestions { .. } => 1.,
        };
        (offset * remaining, alpha, true)
    }
}

// GPUI's built-in tween uses its executor's clock. Use the same monotonic
// sample as the lenses and anchor geometry, including in a frame replay.
#[derive(gpui::IntoElement)]
struct Entrance {
    id: ElementId,
    body: Div,
    style: Arrival,
}

impl RenderOnce for Entrance {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let current = now();
        let start = w.use_keyed_state((self.id.clone(), "entrance"), cx, |_, _| current);
        let elapsed = current.saturating_duration_since(*start.read(cx));
        let (offset, alpha, running) = self.style.frame(elapsed, cx.reduce_motion());
        if running {
            w.request_animation_frame();
        }
        self.body
            .id(self.id)
            .relative()
            .top(px(offset))
            .opacity(alpha)
    }
}

/// Split panes also feed the width calculations of tables and canvas plots, before layout.
#[derive(Default)]
pub struct Slide(Option<Travel>);

struct Travel {
    state: SpringState,
    target: f32,
    last: Instant,
}

impl Travel {
    fn new(position: f32, now: Instant) -> Self {
        Self {
            state: SpringState {
                position,
                velocity: 0.,
            },
            target: position,
            last: now,
        }
    }

    fn advance(&mut self, spring: SpringConfig, now: Instant, reduce: bool) {
        let dt = now.duration_since(self.last).as_secs_f32();
        self.last = now;
        // Consume idle time before a possible reversal without integrating
        // a spring whose position and velocity are already exact.
        if !self.moving() {
            return;
        }
        self.state = spring.step(self.state, self.target, dt);
        if reduce || spring.is_settled(self.state, self.target, 0.08) {
            self.state = SpringState {
                position: self.target,
                velocity: 0.,
            };
        }
    }

    fn moving(&self) -> bool {
        self.state.position != self.target || self.state.velocity != 0.
    }
}

impl Slide {
    /// Hand a directly manipulated position back to a spring without a jump.
    pub fn snap(&mut self, position: f32) {
        self.0 = Some(Travel::new(position, now()));
    }
    /// Start with a visible response even if down and up arrive between paints.
    pub fn press(&mut self) {
        if self.0.as_ref().is_none_or(|t| t.state.position < 52.) {
            self.0 = Some(Travel::new(52., crate::motion::now()));
        }
    }

    pub fn level(&mut self, on: bool, w: &Window, cx: &App) -> f32 {
        let value = self
            .update(if on { 100. } else { 0. }, MARK, w, cx)
            .position;
        (value * 0.01).clamp(0., 1.)
    }

    /// Keep signed overshoot for a button's outline. Opacity is clamped
    /// separately, so the returning edge can flex past its resting shape.
    pub fn pressure(&mut self, on: bool, w: &Window, cx: &App) -> f32 {
        const PRESS: SpringConfig = SpringConfig::new(1380., 23., 1.);
        let value = self.update(if on { 100. } else { 0. }, PRESS, w, cx);
        (value.position * 0.01).clamp(-0.32, 1.21)
    }

    pub fn follow(&mut self, target: f32, w: &Window, cx: &App) -> f32 {
        self.update(target, SpringConfig::new(2401., 98., 1.), w, cx)
            .position
    }

    pub fn width(&mut self, target: f32, w: &Window, cx: &App) -> f32 {
        self.update(target, PANE, w, cx).position
    }

    fn update(&mut self, target: f32, spring: SpringConfig, w: &Window, cx: &App) -> SpringState {
        let now = crate::motion::now();
        let track = self.0.get_or_insert_with(|| Travel::new(target, now));
        if cx.reduce_motion() {
            *track = Travel::new(target, now);
        } else {
            // Advance with the old target before retargeting, even after a long idle period.
            track.advance(spring, now, false);
            track.target = target;
            if track.moving() {
                w.request_animation_frame();
            }
        }
        track.state
    }
}

/// Only physical wheel notches glide. Precise touchpad deltas already include OS momentum.
#[derive(Default)]
pub struct Glide(Option<Travel>);

impl Glide {
    pub fn cancel(&mut self) {
        self.0 = None;
    }

    pub fn scroll_to(&mut self, handle: &ScrollHandle, y: Pixels, cx: &App) {
        let current = handle.offset();
        let target = y.clamp(-handle.max_offset().y, px(0.));
        self.cancel();
        if cx.reduce_motion() {
            handle.set_offset(point(current.x, target));
        } else if target != current.y {
            let mut path = Travel::new(current.y.into(), now());
            path.target = target.into();
            self.0 = Some(path);
        }
    }

    pub fn wheel<T: 'static>(
        &mut self,
        event: &ScrollEvent,
        handle: &ScrollHandle,
        cx: &mut Context<T>,
    ) {
        let ScrollDelta::Lines(lines) = event.delta else {
            self.cancel();
            return;
        };
        if cx.reduce_motion() || lines.y == 0. || lines.x != 0. {
            self.cancel();
            return;
        }
        let limit = f32::from(handle.max_offset().y);
        if limit <= 0. {
            return;
        }
        let current = f32::from(handle.offset().y);
        self.push(current, lines.y * 19., limit, crate::motion::now());
        cx.stop_propagation();
        cx.notify();
    }

    fn push(&mut self, current: f32, delta: f32, limit: f32, now: Instant) {
        let path = self.0.get_or_insert_with(|| Travel::new(current, now));
        // Reverse immediately and give scrollbar drags and programmatic jumps priority.
        if current != path.state.position || (path.target - current) * delta < 0. {
            *path = Travel::new(current, now);
        }
        path.target = (path.target + delta).clamp(-limit, 0.);
    }

    pub fn tick(&mut self, handle: &ScrollHandle, w: &Window, cx: &App) {
        let Some(path) = &mut self.0 else { return };
        let mut offset = handle.offset();
        if f32::from(offset.y) != path.state.position {
            self.cancel();
            return;
        }
        let limit = f32::from(handle.max_offset().y);
        path.target = path.target.clamp(-limit, 0.);
        path.advance(WHEEL, crate::motion::now(), cx.reduce_motion());
        offset.y = px(path.state.position.clamp(-limit, 0.));
        handle.set_offset(offset);
        if path.moving() {
            w.request_animation_frame();
        } else {
            self.cancel();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_and_suggestions_settle_on_the_same_clock_as_the_picker() {
        let at = |millis| Duration::from_millis(millis);
        let rest = (0., 1., false);
        assert_eq!(Arrival::Page.frame(at(0), false), (12., 1. - 0.42, true));
        assert!(Arrival::Page.frame(at(145), false).0 < 0.);
        assert_eq!(Arrival::Page.frame(at(240), false), rest);
        for (up, y) in [(true, 6.), (false, -6.)] {
            let style = Arrival::Suggestions { up };
            assert_eq!(style.frame(at(0), false), (y, 1., true));
            assert_eq!(style.frame(at(210), false), rest);
            for motion in [style, Arrival::Page] {
                assert_eq!(motion.frame(at(0), true), rest);
                assert_eq!(motion.frame(at(1_200), false), rest);
            }
        }
    }
    #[test]
    fn pane_keeps_velocity_on_reversal_and_settles_after_a_stall() {
        let start = Instant::now();
        let mut t = Travel::new(188., start);
        t.target = 56.;
        t.advance(PANE, start + Duration::from_millis(48), false);
        let before = t.state;
        assert!((56.0..188.0).contains(&before.position) && before.velocity < 0.);
        t.target = 188.;
        t.advance(PANE, t.last, false);
        assert!((before.position - t.state.position).abs() < 0.001);
        assert_eq!(before.velocity, t.state.velocity);
        t.advance(PANE, start + Duration::from_secs(1), false);
        assert_eq!(t.state.position, 188.);
        assert!(!t.moving());
    }

    #[test]
    fn markers_rebound_but_scroll_does_not() {
        let mut mark = false;
        for ms in 1..=400 {
            let dt = ms as f32 / 1000.;
            let pos = MARK.step(SpringState::default(), 1., dt).position;
            mark |= pos > 1.01;
            assert!(pos < 1.05);
            assert!(WHEEL.step(SpringState::default(), 1., dt).position <= 1.);
        }
        assert!(mark);
    }

    #[test]
    fn wheel_accumulates_clamps_reverses_and_stops_with_reduced_motion() {
        let mut g = Glide::default();
        let now = Instant::now();
        g.push(0., -57., 100., now);
        g.push(0., -57., 100., now);
        let t = g.0.as_mut().unwrap();
        assert_eq!(t.target, -100.);
        t.advance(WHEEL, now + Duration::from_millis(60), false);
        let y = t.state.position;
        assert!((-100.0..-57.0).contains(&y));
        g.push(y, 57., 100., now + Duration::from_millis(60));
        let t = g.0.as_mut().unwrap();
        assert_eq!(t.target, y + 57.);
        t.advance(WHEEL, t.last, true);
        assert!(!t.moving());
    }
}
