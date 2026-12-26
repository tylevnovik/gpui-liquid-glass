//! Bounded picker drums. Drag a continuous strip; snap only on release.
//! Offscreen choices stay in the data model rather than the element tree.
use super::*;
use time::Time;

const ROW: f32 = 36.;
const HEIGHT: f32 = ROW * 5.;

#[derive(gpui::IntoElement)]
pub struct WheelPicker {
    id: SharedString,
    label: SharedString,
    values: Vec<SharedString>,
    selected: usize,
    change: Handler<usize>,
    width: f32,
    band: bool,
}
impl WheelPicker {
    pub fn new<L: Into<SharedString>>(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        values: impl IntoIterator<Item = L>,
        selected: usize,
        change: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            values: values.into_iter().map(Into::into).collect(),
            selected,
            change: Rc::new(change),
            width: 166.,
            band: true,
        }
    }
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(48.);
        self
    }
    fn unbanded(mut self) -> Self {
        self.band = false;
        self
    }
}

struct Drag {
    origin: Pixels,
    last: Pixels,
    at: Instant,
    start: f32,
    tapped: usize,
    velocity: f32,
    moved: bool,
}
impl Drag {
    fn new(y: Pixels, position: f32, tapped: usize) -> Self {
        Self {
            origin: y,
            last: y,
            at: motion::now(),
            start: position,
            tapped,
            velocity: 0.,
            moved: false,
        }
    }
    fn index(&self) -> f32 {
        self.start + f32::from(self.origin - self.last) / ROW
    }
    fn track(&mut self, y: Pixels) {
        let now = motion::now();
        let dt = now.saturating_duration_since(self.at).as_secs_f32();
        let delta = f32::from(self.last - y);
        self.last = y;
        self.at = now;
        self.moved |= (y - self.origin).abs() > px(3.);
        if dt > 0.001 {
            self.velocity = (0.45 * self.velocity + 0.55 * delta / (ROW * dt)).clamp(-18., 18.);
        }
    }
    fn position(&self, last: usize) -> f32 {
        if !self.moved {
            return self.start;
        }
        let index = self.index();
        let limited = index.clamp(0., last as f32);
        let extra = index - limited;
        limited + extra / (1. + extra.abs() * 2.)
    }
    fn release(&self, last: usize, reduce: bool) -> usize {
        if !self.moved {
            return self.tapped.min(last);
        }
        let delay = motion::now()
            .saturating_duration_since(self.at)
            .as_secs_f32();
        let coast = if reduce || delay > 0.12 {
            0.
        } else {
            self.velocity * 0.11
        };
        let target = self.index() + coast;
        (target.round() as usize).min(last)
    }
}

#[derive(Default)]
struct Drum {
    count: usize,
    centers: Vec<(usize, Pixels)>,
    drag: Option<Drag>,
    travel: Slide,
    remainder: f32,
}
impl Drum {
    fn reconcile(&mut self, count: usize, selected: usize) {
        if self.count != count {
            // A new time interval can turn sixty rows into just four. An old
            // spring coordinate or pointer contact no longer names a value.
            self.count = count;
            self.drag = None;
            self.remainder = 0.;
            self.centers.clear();
            self.travel.snap(selected as f32 * ROW);
        }
    }
    fn measure(&mut self, first: usize, viewport: Bounds<Pixels>, cells: &[Bounds<Pixels>]) {
        self.centers.clear();
        self.centers
            .extend(cells.iter().enumerate().filter_map(|(i, cell)| {
                let y = cell.center().y;
                (y >= viewport.top() && y <= viewport.bottom()).then_some((first + i, y))
            }));
    }
    fn press(&mut self, y: Pixels, position: f32) {
        // A running spring can be several rows away from the committed value.
        // Acquire the visible strip, using snapped and compressed cell centers
        // for taps and a constant logical pull distance for drags.
        let tapped = self
            .centers
            .iter()
            .rev()
            .min_by(|a, b| f32::from((a.1 - y).abs()).total_cmp(&f32::from((b.1 - y).abs())));
        self.drag = tapped.map(|&(i, _)| Drag::new(y, position, i));
        self.remainder = 0.;
    }
    fn cancel(&mut self, cx: &mut Context<Self>) {
        if self.drag.take().is_some() {
            cx.notify()
        }
    }
}

fn band(p: Palette) -> Div {
    div()
        .absolute()
        .left_0()
        .right_0()
        .h(px(ROW))
        .top(px(ROW * 2.))
        .rounded(p.radius(6., 11.))
        .bg(p.shade(if p.dark { 29 } else { 15 }))
}

impl RenderOnce for WheelPicker {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            label,
            values,
            selected,
            change,
            width,
            band: show,
        } = self;
        let Some(last) = values.len().checked_sub(1) else {
            return div().into_any_element();
        };
        let p = Palette::get(cx);
        let selected = selected.min(last);
        let state = w.use_keyed_state(id.clone(), cx, |w, cx: &mut Context<Drum>| {
            cx.observe_window_activation(w, |s, w, cx| {
                if !w.is_window_active() {
                    s.cancel(cx)
                }
            })
            .detach();
            Drum::default()
        });
        let position = state.update(cx, |s, cx| {
            s.reconcile(last + 1, selected);
            if let Some(drag) = &s.drag {
                let pos = drag.position(last);
                s.travel.snap(pos * ROW);
                pos
            } else {
                (s.travel.width(selected as f32 * ROW, w, cx) / ROW).clamp(-0.5, last as f32 + 0.5)
            }
        });
        let mid = (position.round() as usize).min(last);
        let first = mid.saturating_sub(3);
        let cells = (first..=last.min(mid + 3)).map(|i| {
            let offset = (i as f32 - position).clamp(-3.5, 3.5);
            let d = offset.abs();
            // Keep drag pitch constant while compressing the visible strip.
            let y = ROW * 2. + ROW * offset * (1. - 0.018 * d * d);
            row()
                .absolute()
                .left_0()
                .right_0()
                .justify_center()
                .h(px(ROW))
                .top(px(y))
                .px(px(4.))
                .opacity((1. - d * 0.28).clamp(0., 1.))
                .child(
                    text(
                        values[i].clone(),
                        (19. - 1.45 * d).max(13.),
                        if i == mid { p.ink } else { p.muted },
                    )
                    .font_weight(if i == mid {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::NORMAL
                    })
                    .truncate(),
                )
        });
        let measure = state.clone();
        let probe = id.clone();
        let keys = change.clone();
        let wheel = change.clone();
        div()
            .relative()
            .overflow_hidden()
            .w(px(width))
            .h(px(HEIGHT))
            .flex_shrink_0()
            .child(div().absolute().inset_0())
            .when(show, |d| d.child(band(p)))
            .children(cells)
            .on_children_prepainted(move |b, _, cx| {
                let cells = &b[1 + usize::from(show)..];
                measure.update(cx, |s, _| s.measure(first, b[0], cells));
                #[cfg(feature = "capture")]
                {
                    crate::capture::record(&probe, &b[..1], cx);
                    crate::capture::record(&format!("{probe}-cells"), cells, cx);
                }
                #[cfg(not(feature = "capture"))]
                let _ = &probe;
            })
            .id(id)
            .role(Role::SpinButton)
            .aria_label(label)
            .aria_value(values[selected].clone())
            .aria_numeric_value(selected as f64)
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(last as f64)
            .rounded(p.radius(7., 12.))
            .focusable()
            .tab_stop(true)
            .cursor_grab()
            .focus_visible(move |s| s.shadow(focus_ring(p.blue)))
            .on_key_down(w.listener_for(&state, move |s, e: &KeyDownEvent, w, cx| {
                let n = match e.keystroke.key.as_str() {
                    "up" => selected.saturating_sub(1),
                    "down" => last.min(selected + 1),
                    "pageup" => selected.saturating_sub(5),
                    "pagedown" => last.min(selected + 5),
                    "home" => 0,
                    "end" => last,
                    "escape" if s.drag.is_some() => {
                        s.cancel(cx);
                        cx.stop_propagation();
                        return;
                    }
                    _ => return,
                };
                s.cancel(cx);
                if n != selected {
                    keys(&n, w, cx)
                }
                w.prevent_default();
                cx.stop_propagation()
            }))
            .on_scroll(w.listener_for(&state, move |s, e: &ScrollEvent, w, cx| {
                if s.drag.is_some() {
                    cx.stop_propagation();
                    return;
                }
                let delta = match e.delta {
                    ScrollDelta::Lines(lines) => {
                        -lines.y.signum() * if lines.y == 0. { 0. } else { 1. }
                    }
                    ScrollDelta::Pixels(p) => -f32::from(p.y) / ROW,
                };
                if delta == 0. {
                    return;
                }
                if delta.signum() != s.remainder.signum() {
                    s.remainder = 0.;
                }
                s.remainder += delta;
                let n = s.remainder.trunc() as isize;
                s.remainder -= n as f32;
                let next = selected.saturating_add_signed(n).min(last);
                if next != selected {
                    wheel(&next, w, cx)
                }
                cx.stop_propagation();
            }))
            .on_mouse_down(
                MouseButton::Left,
                w.listener_for(&state, move |s, e: &MouseDownEvent, _, cx| {
                    s.press(e.position.y, position);
                    cx.notify()
                }),
            )
            .on_mouse_move(w.listener_for(&state, |s, e: &MouseMoveEvent, _, cx| {
                if let Some(d) = s.drag.as_mut() {
                    if e.pressed_button != Some(MouseButton::Left) {
                        s.cancel(cx);
                        return;
                    }
                    d.track(e.position.y);
                    cx.notify()
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                w.listener_for(&state, move |s, e: &MouseUpEvent, w, cx| {
                    if let Some(mut d) = s.drag.take() {
                        if d.last != e.position.y {
                            d.track(e.position.y);
                        }
                        let next = d.release(last, cx.reduce_motion());
                        if next != selected {
                            change(&next, w, cx)
                        }
                        cx.notify();
                    }
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                w.listener_for(&state, |s, _, _, cx| s.cancel(cx)),
            )
            .on_mouse_exit(w.listener_for(&state, |s, _, _, cx| s.cancel(cx)))
            .into_any_element()
    }
}

/// Local wall clock. The caller chooses the time zone, 12/24-hour convention
/// and how to persist the value. Hours and minutes scroll independently.
#[derive(gpui::IntoElement)]
pub struct TimePicker {
    id: &'static str,
    value: Time,
    interval: u8,
    periods: Option<[SharedString; 2]>,
    labels: [SharedString; 3],
    change: Handler<Time>,
}
impl TimePicker {
    pub fn new(
        id: &'static str,
        value: Time,
        change: impl Fn(&Time, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            value,
            interval: 1,
            periods: None,
            labels: ["Hour".into(), "Minute".into(), "Period".into()],
            change: Rc::new(change),
        }
    }
    /// Accepted intervals divide 60 and are shorter than one hour. A minute
    /// between ticks stays available until the user changes it.
    pub fn minute_interval(mut self, interval: u8) -> Self {
        self.interval = if (1..60).contains(&interval) && 60 % interval == 0 {
            interval
        } else {
            1
        };
        self
    }
    pub fn periods(mut self, am: impl Into<SharedString>, pm: impl Into<SharedString>) -> Self {
        self.periods = Some([am.into(), pm.into()]);
        self
    }
    pub fn labels(mut self, labels: [SharedString; 3]) -> Self {
        self.labels = labels;
        self
    }
}
fn hour12(index: usize, pm: bool) -> u8 {
    ((index + 1) % 12) as u8 + if pm { 12 } else { 0 }
}
impl RenderOnce for TimePicker {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::get(cx);
        let Self {
            id,
            value,
            interval,
            periods,
            labels,
            change,
        } = self;
        let ampm = periods.is_some();
        let pm = value.hour() >= 12;
        let hours = if ampm {
            (1..=12).map(|h| h.to_string()).collect::<Vec<_>>()
        } else {
            (0..24).map(|h| format!("{h:02}")).collect()
        };
        let hour = if ampm {
            (value.hour() + 11) % 12
        } else {
            value.hour()
        };
        let mut minutes = (0..60).step_by(interval as usize).collect::<Vec<u8>>();
        let minute = match minutes.binary_search(&value.minute()) {
            Ok(i) => i,
            Err(i) => {
                minutes.insert(i, value.minute());
                i
            }
        };
        let h = change.clone();
        let m = change.clone();
        let hour = WheelPicker::new(
            format!("{id}-hour"),
            labels[0].clone(),
            hours,
            hour as usize,
            move |&i, w, cx| {
                let hour = if ampm { hour12(i, pm) } else { i as u8 };
                if let Ok(next) = value.replace_hour(hour) {
                    h(&next, w, cx)
                }
            },
        )
        .width(66.)
        .unbanded();
        let names = minutes
            .iter()
            .map(|m| format!("{m:02}"))
            .collect::<Vec<_>>();
        let minute = WheelPicker::new(
            format!("{id}-minute"),
            labels[1].clone(),
            names,
            minute,
            move |&i, w, cx| {
                if let Ok(next) = value.replace_minute(minutes[i]) {
                    m(&next, w, cx)
                }
            },
        )
        .width(66.)
        .unbanded();
        row()
            .relative()
            .flex_shrink_0()
            .h(px(HEIGHT))
            .child(band(p))
            .child(hour)
            .child(bold(":", 17., p.ink))
            .child(minute)
            .when_some(periods, |d, options| {
                d.child(
                    WheelPicker::new(
                        format!("{id}-period"),
                        labels[2].clone(),
                        options,
                        pm as usize,
                        move |&i, w, cx| {
                            if let Ok(next) = value.replace_hour(value.hour() % 12 + i as u8 * 12) {
                                change(&next, w, cx)
                            }
                        },
                    )
                    .width(74.)
                    .unbanded(),
                )
            })
    }
}
#[cfg(test)]
mod tests {
    use super::{Drag, Drum, ROW, hour12, px};
    use gpui_kit::{Bounds, Pixels, point, size};

    fn rect(center: f32, height: f32) -> Bounds<Pixels> {
        Bounds::new(
            point(px(0.), px(center - height * 0.5)),
            size(px(66.), px(height)),
        )
    }

    #[test]
    fn grabbing_a_moving_drum_holds_the_frame_and_taps_the_visible_row() {
        let mut drum = Drum::default();
        drum.reconcile(10, 9);
        // End was pressed while row 3 was centered. Row 9 is the model
        // destination, but the first frame still displays rows 2, 3 and 4.
        drum.measure(
            2,
            rect(90., 180.),
            &[rect(54.8, ROW), rect(90., ROW), rect(125.2, ROW)],
        );
        for (y, expected) in [(90., 3), (54.8, 2), (125.2, 4)] {
            drum.press(px(y), 3.);
            let mut drag = drum.drag.take().unwrap();
            drag.track(px(y + 1.));
            assert_eq!(drag.position(9), 3.);
            assert_eq!(drag.release(9, false), expected);
        }
    }

    #[test]
    fn tap_uses_actual_snapped_centers_and_excludes_clipped_rows() {
        let mut drum = Drum::default();
        drum.measure(
            5,
            rect(90., 180.),
            &[
                rect(90., ROW),
                rect(125.2, ROW),
                rect(156.4, ROW),
                rect(180.4, ROW),
            ],
        );
        // The midpoint between rows 6 and 7 is 140.8, not 144.
        for (y, expected) in [(140.4, 6), (141.2, 7), (179.6, 7)] {
            drum.press(px(y), 5.);
            assert_eq!(drum.drag.take().unwrap().release(10, true), expected);
        }
    }

    #[test]
    fn a_drag_reverses_from_the_displayed_fraction_without_accumulating_error() {
        let mut drag = Drag::new(px(90.4), 3.25, 3);
        for i in 0..1000 {
            drag.track(px(90.4 - (i % 41) as f32 * 0.8));
        }
        drag.track(px(90.4));
        assert_eq!(drag.position(9), 3.25);
        drag.track(px(54.4));
        assert_eq!(drag.release(9, true), 4);
        drag.track(px(126.4));
        assert_eq!(drag.release(9, true), 2);
    }

    #[test]
    fn changing_minute_interval_invalidates_only_the_old_gesture() {
        let mut drum = Drum::default();
        drum.reconcile(60, 58);
        drum.measure(58, rect(90., 180.), &[rect(90., ROW)]);
        drum.press(px(90.), 58.);
        drum.reconcile(60, 58);
        assert!(drum.drag.is_some());
        drum.remainder = 0.7;
        drum.reconcile(5, 4);
        assert!(drum.drag.is_none());
        assert!(drum.centers.is_empty());
        assert_eq!(drum.remainder, 0.);
    }
    #[test]
    fn noon_and_midnight_have_distinct_hours() {
        assert_eq!((hour12(11, false), hour12(11, true)), (0, 12));
        assert_eq!(hour12(0, true), 13);
    }
    #[test]
    fn drag_has_bounded_overscroll_and_settles() {
        let d = Drag {
            velocity: 15.,
            moved: true,
            ..Drag::new(px(50.), 4.2, 4)
        };
        assert_eq!(d.release(9, true), 4);
        assert!(d.position(3) < 3.5);
        assert_eq!(d.release(3, false), 3);
    }
}
