//! A controlled, continuous slider. Values are fractions of the rail.
use super::*;
const PAD: f32 = 15.;

type Change = Rc<dyn Fn(&f32, &mut Window, &mut App)>;

#[derive(gpui::IntoElement)]
pub struct Slider {
    id: &'static str,
    label: SharedString,
    value: f32,
    width: f32,
    step: f32,
    color: Option<u32>,
    change: Change,
}

impl Slider {
    /// A unique, stable id keeps pointer capture and springs local to this rail.
    pub fn new(
        id: &'static str,
        label: impl Into<SharedString>,
        value: f32,
        change: impl Fn(&f32, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            label: label.into(),
            value: unit(value),
            width: 220.,
            step: 0.01,
            color: None,
            change: Rc::new(change),
        }
    }
    pub fn width(mut self, width: f32) -> Self {
        self.width = if width.is_finite() {
            width.max(60.)
        } else {
            220.
        };
        self
    }
    /// Tint the filled track without changing the handle or focus ring.
    pub fn color(mut self, color: u32) -> Self {
        self.color = Some(color);
        self
    }
    /// Keyboard increment as fraction of the full range.
    pub fn step(mut self, step: f32) -> Self {
        self.step = unit(step).max(0.001);
        self
    }
}

struct State {
    bounds: Bounds<Pixels>,
    origin: Option<f32>,
    contact: Option<f32>,
    grip: Grip<f32>,
    motion: Liquid,
    hover: Slide,
    over: bool,
    focus: FocusHandle,
    change: Change,
}

fn unit(x: f32) -> f32 {
    if x.is_finite() { x.clamp(0., 1.) } else { 0. }
}
fn fraction(x: f32, width: f32) -> f32 {
    unit((x - PAD) / (width - 2. * PAD).max(1.))
}
fn center(value: f32, width: f32) -> f32 {
    PAD + unit(value) * (width - 2. * PAD)
}

impl State {
    fn drag(&mut self, at: Point<Pixels>, w: &mut Window, cx: &mut Context<Self>) {
        if self.origin.is_none() {
            return;
        }
        let width = self.bounds.size.width.into();
        let (x, value) = self
            .grip
            .sample(f32::from(at.x - self.bounds.left()), |x| fraction(x, width));
        self.contact = Some(x);
        (self.change)(&value, w, cx);
        cx.notify();
    }
    fn finish(&mut self, at: Option<Point<Pixels>>, w: &mut Window, cx: &mut Context<Self>) {
        let Some(value) = self.origin else {
            return;
        };
        if let Some(at) = at {
            self.drag(at, w, cx);
            let width = f32::from(self.bounds.size.width);
            self.motion.release(
                self.contact
                    .unwrap_or(PAD)
                    .clamp(PAD - 12., (width - PAD + 12.).max(PAD)),
            );
        } else {
            (self.change)(&value, w, cx);
        }
        self.origin = None;
        self.contact = None;
        cx.notify();
    }
}

impl RenderOnce for Slider {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::get(cx);
        let Self {
            id,
            label,
            value,
            width,
            step,
            color,
            change,
        } = self;
        let width = f32::from(w.pixel_snap(px(width)));
        let state = w.use_keyed_state(id, cx, |w, cx: &mut Context<State>| {
            cx.observe_window_activation(w, |s, w, cx| {
                if !w.is_window_active() {
                    s.finish(None, w, cx)
                }
            })
            .detach();
            State {
                bounds: Default::default(),
                origin: None,
                contact: None,
                grip: Default::default(),
                motion: Default::default(),
                hover: Default::default(),
                over: false,
                focus: cx.focus_handle().tab_stop(true),
                change: change.clone(),
            }
        });
        let (body, hover, held, focus) = state.update(cx, |s, cx| {
            s.change = change.clone();
            let held = s.contact.is_some();
            let x = s.contact.unwrap_or_else(|| center(value, width));
            let dy = f32::from(w.mouse_position().y - s.bounds.center().y);
            let body = s.motion.frame(
                Target {
                    center: x.clamp(PAD - 12., width - PAD + 12.),
                    length: 26.,
                    sideways: if held {
                        (dy * 0.26).clamp(-3.5, 3.5)
                    } else {
                        0.
                    },
                    held,
                },
                w,
                cx,
            );
            (body, s.hover.level(s.over, w, cx), held, s.focus.clone())
        });
        let clear = if p.glass { body.glass } else { 0. };
        let lift = body.lift * if p.glass { 1. } else { 0.24 };
        let x = resist(body.center, PAD, width - PAD, 7.);
        let length = (body.length + hover * (1. - clear) + lift * 16.) * (1. + body.strain);
        let height = (18. + hover * (1. - clear) + lift * 11.) / (1. + body.strain * 0.76);
        let progress = x.clamp(PAD, width - PAD);
        let rail = div()
            .relative()
            .size_full()
            .child(
                div()
                    .absolute()
                    .left(px(3.))
                    .right(px(3.))
                    .top(px(13.))
                    .h(px(6.))
                    .rounded_full()
                    .bg(p.shade(if p.dark { 65 } else { 39 }))
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .w(px(progress - 3.))
                            .h_full()
                            .rounded_full()
                            .bg(color.map(rgb).unwrap_or_else(|| p.action_fill())),
                    ),
            )
            .child(knob(
                p,
                body,
                clear,
                lift,
                point(px(x), px(16.)),
                size(px(length), px(height)),
            ));
        #[cfg(feature = "capture")]
        let rail = rail.on_children_prepainted(move |b, _, cx| {
            crate::capture::record(&format!("{id}-planes"), &b, cx)
        });

        let measure = state.clone();
        div()
            .relative()
            .w(px(width))
            .h(px(32.))
            .flex_shrink_0()
            .cursor_pointer()
            .on_children_prepainted(move |b, _, cx| {
                #[cfg(feature = "capture")]
                crate::capture::record(id, &b[..1], cx);
                measure.update(cx, |s, _| s.bounds = b[0]);
            })
            .id(id)
            .track_focus(&focus)
            .role(Role::Slider)
            .aria_label(label)
            .aria_value(format!("{:.0}%", value * 100.))
            .when(w.last_input_was_keyboard() && focus.is_focused(w), |d| {
                d.child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded_full()
                        .border_1()
                        .border_color(rgb(p.blue)),
                )
            })
            .on_hover(w.listener_for(&state, |s, over: &bool, _, cx| {
                s.over = *over;
                cx.notify();
            }))
            .on_key_down(w.listener_for(&state, move |s, e: &KeyDownEvent, w, cx| {
                let v = match e.keystroke.key.as_str() {
                    "left" | "down" => value - step,
                    "right" | "up" => value + step,
                    "home" => 0.,
                    "end" => 1.,
                    "escape" if s.origin.is_some() => {
                        s.finish(None, w, cx);
                        cx.stop_propagation();
                        return;
                    }
                    _ => return,
                };
                cx.stop_propagation();
                w.prevent_default();
                (s.change)(&unit(v), w, cx);
            }))
            .on_mouse_down(
                MouseButton::Left,
                w.listener_for(&state, move |s, e: &MouseDownEvent, w, cx| {
                    w.focus(&s.focus, cx);
                    w.prevent_default();
                    cx.stop_propagation();
                    s.motion.press();
                    s.origin = Some(value);
                    s.grip = Grip::new(
                        f32::from(e.position.x - s.bounds.left()),
                        center(value, s.bounds.size.width.into()),
                        value,
                    );
                    s.drag(e.position, w, cx);
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                w.listener_for(&state, |s, e: &MouseUpEvent, w, cx| {
                    s.finish(Some(e.position), w, cx)
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                w.listener_for(&state, |s, e: &MouseUpEvent, w, cx| {
                    let close = (e.position.y - s.bounds.center().y).abs() < px(44.);
                    s.finish(close.then_some(e.position), w, cx);
                }),
            )
            .child(rail)
            .when(held, |d| {
                d.child(drag_events(move |at, w, cx| {
                    state.update(cx, |s, cx| match at {
                        Some(at) => s.drag(at, w, cx),
                        None => s.finish(None, w, cx),
                    })
                }))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::{Grip, center, fraction};
    #[test]
    fn contact_is_continuous_and_reaches_both_stops() {
        let x = center(0.35, 224.);
        for at in [x - 12., x, x + 12.] {
            let g = Grip::new(at, x, 0.35);
            let level = |at| g.sample(at, |x| fraction(x, 224.)).1;
            assert_eq!(level(at), 0.35);
            assert_eq!(level(0.), 0.);
            assert_eq!(level(224.), 1.);
        }
    }

    #[test]
    fn fractional_width_preserves_the_original_value_only_on_thumb_contact() {
        let width = 279. / 1.25;
        for value in [0., 0.12345679, 0.5, 0.65, 1.] {
            let x = center(value, width);
            let at = x + 9.;
            let grip = Grip::new(at, x, value);
            assert_eq!(grip.sample(at, |x| fraction(x, width)).1, value);
            let moved = grip.sample(at - 10., |x| fraction(x, width)).1;
            if value == 0. {
                assert_eq!(moved, 0.);
            } else {
                assert!(moved < value);
            }
        }
        let grip = Grip::new(60., center(0.5, width), 0.5);
        assert_eq!(
            grip.sample(60., |x| fraction(x, width)).1,
            fraction(60., width)
        );
    }
}
