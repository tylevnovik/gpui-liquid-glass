//! Quiet information graphics for document surfaces. The view owns progress.
use super::*;
use std::f32::consts::{PI, TAU};

fn elapsed() -> Duration {
    static ZERO: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    let now = motion::now();
    now.saturating_duration_since(*ZERO.get_or_init(|| now))
}

fn cycle(w: &Window, cx: &App) -> f32 {
    if cx.reduce_motion() {
        return 0.35;
    }
    w.request_animation_frame();
    elapsed().as_secs_f32().fract()
}

fn spoke(elapsed: Duration) -> (usize, Duration) {
    const STEP: u32 = 125_000_000;
    let ns = elapsed.subsec_nanos();
    (
        (ns / STEP) as usize,
        Duration::from_nanos((STEP - ns % STEP).into()),
    )
}

fn activity_phase(w: &mut Window, cx: &mut App) -> usize {
    if cx.reduce_motion() {
        return 2;
    }
    // Only eight distinct pictures per second. Recompute from the clock on
    // wake, so a late timer never slows the spinner or skips ahead on hover.
    let (phase, wait) = spoke(elapsed());
    let wake = w.use_state(cx, |_, _| None::<Task<()>>);
    if wake.read(cx).is_none() {
        wake.update(cx, |task, cx| {
            let timer = cx.background_executor().timer(wait);
            *task = Some(cx.spawn(async move |wake, cx| {
                timer.await;
                let _ = wake.update(cx, |task, cx| {
                    *task = None;
                    cx.notify();
                });
            }));
        });
    }
    phase
}

fn polar(c: Point<Pixels>, r: f32, theta: f32) -> Point<Pixels> {
    c + point(px(theta.cos() * r), px(theta.sin() * r))
}
fn cap(w: &mut Window, at: Point<Pixels>, thickness: f32, color: Rgba) {
    let r = px(thickness * 0.5);
    w.paint_quad(
        fill(
            Bounds::new(at - point(r, r), gpui::size(r * 2., r * 2.)),
            color,
        )
        .corner_radii(r),
    )
}

fn stroke(
    w: &mut Window,
    points: impl IntoIterator<Item = Point<Pixels>>,
    width: f32,
    color: Rgba,
) {
    let mut points = points.into_iter();
    let Some(mut last) = points.next() else {
        return;
    };
    let mut path = PathBuilder::stroke(px(width));
    path.move_to(last);
    cap(w, last, width, color);
    for p in points {
        path.line_to(p);
        last = p;
    }
    if let Ok(path) = path.build() {
        w.paint_path(path, color);
    }
    cap(w, last, width, color)
}

#[derive(gpui::IntoElement)]
pub struct ActivityIndicator {
    size: f32,
    color: Option<u32>,
}
impl Default for ActivityIndicator {
    fn default() -> Self {
        Self::new()
    }
}
impl ActivityIndicator {
    pub fn new() -> Self {
        Self {
            size: 22.,
            color: None,
        }
    }
    pub fn size(mut self, v: f32) -> Self {
        self.size = if v.is_finite() {
            v.clamp(10., 96.)
        } else {
            22.
        };
        self
    }
    pub fn color(mut self, color: u32) -> Self {
        self.color = Some(color);
        self
    }
}
impl RenderOnce for ActivityIndicator {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self.color.unwrap_or(Palette::get(cx).muted);
        let phase = activity_phase(w, cx);
        canvas(
            |_, _, _| (),
            move |b, _, w, _| {
                let size = self.size;
                for i in 0..8 {
                    let angle = (i + phase) as f32 * TAU / 8.;
                    let alpha = 0.22 + 0.78 * (i as f32 / 7.).powf(1.7);
                    stroke(
                        w,
                        [
                            polar(b.center(), size * 0.25, angle),
                            polar(b.center(), size * 0.43, angle),
                        ],
                        size * 0.115,
                        rgb(color).opacity(alpha),
                    );
                }
            },
        )
        .size(px(self.size))
        .flex_shrink_0()
    }
}

/// A horizontal bar. `None` means that the duration is unknown.
#[derive(gpui::IntoElement)]
pub struct ProgressView {
    id: ElementId,
    height: f32,
    track: Option<Rgba>,
    meter: bool,
    label: SharedString,
    value: Option<f32>,
    color: Option<u32>,
}
impl ProgressView {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: Option<f32>,
    ) -> Self {
        Self {
            id: id.into(),
            height: 5.,
            track: None,
            meter: false,
            label: label.into(),
            value: value.map(fraction),
            color: None,
        }
    }
    /// Report a measured proportion rather than the progress of an operation.
    /// For a missing observation (`None`), leave the track empty and omit any
    /// numeric accessibility value. A genuine zero is still announced.
    pub fn meter(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: Option<f32>,
    ) -> Self {
        Self {
            meter: true,
            ..Self::new(id, label, value.filter(|v| v.is_finite()))
        }
    }
    pub fn height(mut self, pts: f32) -> Self {
        if pts.is_finite() {
            self.height = pts.clamp(1., 48.)
        }
        self
    }
    pub fn track(mut self, color: Rgba) -> Self {
        self.track = Some(color);
        self
    }
    pub fn color(mut self, color: u32) -> Self {
        self.color = Some(color);
        self
    }
}

// Keep both caps inside the track while the unknown-duration band enters
// and leaves. A rectangular overflow mask alone would cut both ends square.
fn moving_band(phase: f32) -> std::ops::Range<f32> {
    let head = phase * 1.34;
    fraction(head - 0.34)..fraction(head)
}

fn progress_band(track: Bounds<Pixels>, span: &std::ops::Range<f32>) -> Bounds<Pixels> {
    let mut band = track;
    band.origin.x += track.size.width * span.start;
    band.size.width = track.size.width * (span.end - span.start);
    band
}

impl RenderOnce for ProgressView {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::get(cx);
        let color = self.color.unwrap_or(p.blue);
        let value = self.value;
        let span = if let Some(v) = value {
            // Progress is a measurement. Interpolate without spring overshoot.
            let state = w.use_keyed_state(self.id.clone(), cx, |_, _| Slide::default());
            let displayed = state.update(cx, |s, _cx| s.follow(v * 1000., w, _cx) * 0.001);
            0.0..fraction(displayed)
        } else if self.meter {
            0.0..0.0
        } else {
            moving_band(cycle(w, cx))
        };
        let bar = canvas(
            |_, _, _| (),
            move |track, _, w, _| {
                let band = progress_band(track, &span);
                if band.size.width <= px(0.) || band.size.height <= px(0.) {
                    return;
                }
                let radius = track.size.height.min(track.size.width) * 0.5;
                // A tiny fraction must not become a full dot or leak into
                // the track's corners. Reveal just that slice of the track.
                if band.size.width < track.size.height {
                    w.with_content_mask(Some(ContentMask { bounds: band }), |w| {
                        w.paint_quad(fill(track, rgb(color)).corner_radii(radius));
                    });
                } else {
                    w.paint_quad(fill(band, rgb(color)).corner_radii(radius));
                }
            },
        )
        .absolute()
        .inset_0();
        div()
            .relative()
            .w_full()
            .h(px(self.height))
            .rounded_full()
            .bg(self.track.unwrap_or_else(|| p.shade(30)))
            .child(bar)
            .id(self.id)
            .role(if self.meter {
                Role::Meter
            } else {
                Role::ProgressIndicator
            })
            .aria_label(self.label)
            .when_some(value, |d, v| {
                d.aria_numeric_value(v.into())
                    .aria_min_numeric_value(0.)
                    .aria_max_numeric_value(1.)
                    .aria_value(format!("{:.0}%", v * 100.))
            })
    }
}

/// A single dial or several concentric progress rings, outermost first.
#[derive(gpui::IntoElement)]
pub struct Gauge {
    id: &'static str,
    label: SharedString,
    values: Vec<(f32, u32)>,
    size: f32,
    closed: bool,
    caption: Option<SharedString>,
}
impl Gauge {
    pub fn new(
        id: &'static str,
        label: impl Into<SharedString>,
        fraction: f32,
        color: u32,
    ) -> Self {
        Self::rings(id, label, [(fraction, color)]).dial()
    }
    pub fn rings(
        id: &'static str,
        label: impl Into<SharedString>,
        values: impl IntoIterator<Item = (f32, u32)>,
    ) -> Self {
        Self {
            id,
            label: label.into(),
            values: values
                .into_iter()
                .take(4)
                .map(|(v, c)| (fraction(v), c))
                .collect(),
            size: 124.,
            closed: true,
            caption: None,
        }
    }
    pub fn dial(mut self) -> Self {
        self.closed = false;
        self
    }
    pub fn caption(mut self, text: impl Into<SharedString>) -> Self {
        self.caption = Some(text.into());
        self
    }
    pub fn size(mut self, size: f32) -> Self {
        if size.is_finite() {
            self.size = size.clamp(64., 280.)
        }
        self
    }
}
impl RenderOnce for Gauge {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::get(cx);
        let states = w.use_keyed_state(self.id, cx, |_, _| {
            [
                Slide::default(),
                Slide::default(),
                Slide::default(),
                Slide::default(),
            ]
        });
        let a11y = self
            .values
            .iter()
            .map(|(v, _)| format!("{:.0}%", v * 100.))
            .collect::<Vec<_>>()
            .join(", ");
        let values = states.update(cx, |springs, cx| {
            self.values
                .into_iter()
                .zip(springs)
                .map(|((v, c), s)| (fraction(s.follow(v * 1000., w, cx) / 1000.), c))
                .collect::<Vec<_>>()
        });
        let thickness = self.size * (0.36 / (values.len().max(1) as f32)).min(0.087);
        let start = if self.closed { -PI / 2. } else { PI * 0.75 };
        let span = if self.closed { TAU } else { PI * 1.5 };
        let picture = canvas(
            |_, _, _| (),
            move |b, _, w, _| {
                for (i, (v, color)) in values.iter().enumerate() {
                    let r = self.size * 0.5 - thickness * (0.65 + i as f32 * 1.28);
                    let arc = |w: &mut Window, end: f32, c: Rgba| {
                        if end <= 0. {
                            return;
                        }
                        let n = (90. * end).ceil().max(1.) as usize;
                        stroke(
                            w,
                            (0..=n).map(|j| {
                                polar(b.center(), r, start + span * end * j as f32 / n as f32)
                            }),
                            thickness,
                            c,
                        );
                    };
                    arc(w, 1., tint(*color, if p.dark { 57 } else { 34 }));
                    arc(w, *v, rgb(*color));
                }
            },
        )
        .absolute()
        .inset_0();
        col()
            .relative()
            .size(px(self.size))
            .items_center()
            .justify_center()
            .child(picture)
            .when_some(self.caption, |d, s| {
                d.child(bold(s, self.size * 0.165, p.ink))
            })
            .id(self.id)
            .role(Role::Meter)
            .aria_label(self.label)
            .aria_value(a11y)
    }
}

/// Five stars with a hover preview and one tab stop. Activate the current
/// rating a second time to clear it. Home clears, End selects all stars.
#[derive(gpui::IntoElement)]
pub struct Rating {
    id: &'static str,
    label: SharedString,
    value: usize,
    change: Handler<usize>,
}
impl Rating {
    pub fn new(
        id: &'static str,
        label: impl Into<SharedString>,
        value: usize,
        change: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            label: label.into(),
            value: value.min(5),
            change: Rc::new(change),
        }
    }
}
impl RenderOnce for Rating {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::get(cx);
        let value = self.value;
        let hover = w.use_keyed_state(self.id, cx, |_, _| None::<usize>);
        let selected = hover.read(cx).unwrap_or(value);
        let stars = (1..=5).map(|i: usize| {
            let choose = self.change.clone();
            let color = if i <= selected { p.amber } else { p.faint };
            row()
                .id(("star", i))
                .relative()
                .cursor_pointer()
                .size(px(34.))
                .justify_center()
                .on_hover(w.listener_for(&hover, move |h, over: &bool, _, cx| {
                    if *over {
                        *h = Some(i)
                    } else if *h == Some(i) {
                        *h = None
                    }
                    cx.notify()
                }))
                .on_click(move |_, w, cx| choose(&(if value == i { 0 } else { i }), w, cx))
                .with_feedback(p.feedback())
                .child(
                    canvas(
                        |_, _, _| (),
                        move |b, _, w, _| {
                            let mut star = if i <= selected {
                                PathBuilder::fill()
                            } else {
                                PathBuilder::stroke(px(1.6))
                            };
                            for j in 0..10 {
                                let xy = polar(
                                    b.center(),
                                    if j % 2 == 0 { 12. } else { 6.3 },
                                    -PI * 0.5 + j as f32 * PI / 5.,
                                );
                                if j == 0 {
                                    star.move_to(xy)
                                } else {
                                    star.line_to(xy)
                                }
                            }
                            star.close();
                            if let Ok(star) = star.build() {
                                w.paint_path(star, rgb(color));
                            }
                        },
                    )
                    .size(px(28.))
                    .with_spring(
                        "star-pop",
                        motion::marker(if i <= selected { 1. } else { 0. }),
                        |d, t| d.relative().top(px(-9. * t * (1. - t))),
                    ),
                )
        });
        let key = self.change.clone();
        targets(self.id, row().children(stars))
            .rounded(px(10.))
            .id(self.id)
            .role(Role::Slider)
            .aria_label(self.label)
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(5.)
            .aria_numeric_value(value as f64)
            .aria_value(format!("{value} / 5"))
            .focusable()
            .tab_stop(true)
            .focus_visible(move |s| s.shadow(focus_ring(p.blue)))
            .on_key_down(move |e, w, cx| {
                let n = match e.keystroke.key.as_str() {
                    "left" | "down" => value.saturating_sub(1),
                    "right" | "up" => (value + 1).min(5),
                    "home" | "delete" => 0,
                    "end" => 5,
                    _ => return,
                };
                if n != value {
                    key(&n, w, cx)
                }
                w.prevent_default();
                cx.stop_propagation();
            })
    }
}

#[cfg(test)]
mod tests {
    use super::{Bounds, Duration, fraction, moving_band, point, progress_band, px, spoke};
    use gpui_kit::size;

    #[test]
    fn entering_and_leaving_progress_preserves_the_visible_length() {
        let track = Bounds::new(point(px(14.), px(7.)), size(px(200.), px(8.)));
        assert_eq!(progress_band(track, &(0.0..0.01)).size.width, px(2.));
        assert_eq!(progress_band(track, &(0.0..1.0)), track);
        for n in 0..=1_000 {
            let phase = n as f32 / 1000.;
            let span = moving_band(phase);
            let band = progress_band(track, &span);
            assert!(span.start >= 0. && span.end <= 1. && span.end >= span.start);
            assert!(band.left() >= track.left() && band.right() <= track.right() + px(0.001));
            let expected = (phase.min(1. - phase) * 1.34).min(0.34) * 200.;
            assert!((band.size.width - px(expected)).abs() < px(0.001));
        }
    }
    #[test]
    fn spinner_wakes_only_for_a_changed_spoke_without_drift() {
        for ms in 0..=2000 {
            let (phase, wait) = spoke(Duration::from_millis(ms));
            assert_eq!(phase, (ms % 1000 / 125) as usize);
            assert_eq!(wait, Duration::from_millis(125 - ms % 125));
        }
        assert_eq!(
            spoke(Duration::from_nanos(999_999_999)),
            (7, Duration::from_nanos(1))
        );
    }
    #[test]
    fn progress_stays_in_the_unit_interval() {
        assert_eq!(fraction(f32::NAN), 0.);
        assert_eq!(fraction(3.), 1.);
        assert_eq!(fraction(-0.2), 0.);
        assert_eq!(fraction(0.4), 0.4);
    }
}
