//! A paired minus/plus control. Display the value next to it in the host.
use super::*;
use std::ops::RangeInclusive;

const HALF_WIDTH: f32 = 46.;

#[derive(Clone, Copy)]
struct Limits {
    min: i64,
    max: i64,
    step: i64,
    wrap: bool,
}

impl Limits {
    fn next(self, current: i64, plus: bool, fast: bool) -> i64 {
        let n = current.clamp(self.min, self.max);
        let delta = i128::from(self.step) * (if fast { 10 } else { 1 });
        let result = i128::from(n) + if plus { delta } else { -delta };
        if self.wrap && ((plus && n == self.max) || (!plus && n == self.min)) {
            if plus { self.min } else { self.max }
        } else {
            result.clamp(self.min.into(), self.max.into()) as i64
        }
    }
}

#[derive(gpui::IntoElement)]
pub struct Stepper {
    id: &'static str,
    label: SharedString,
    value: i64,
    limits: Limits,
    repeat: bool,
    change: Handler<i64>,
}
impl Stepper {
    pub fn new(
        id: &'static str,
        label: impl Into<SharedString>,
        value: i64,
        range: RangeInclusive<i64>,
        change: impl Fn(&i64, &mut Window, &mut App) + 'static,
    ) -> Self {
        let (min, max) = range.into_inner();
        Self {
            id,
            label: label.into(),
            value: value.clamp(min, max.max(min)),
            limits: Limits {
                min,
                max: max.max(min),
                step: 1,
                wrap: false,
            },
            repeat: true,
            change: Rc::new(change),
        }
    }
    pub fn step(mut self, step: i64) -> Self {
        self.limits.step = step.max(1);
        self
    }
    pub fn wraps(mut self, wrap: bool) -> Self {
        self.limits.wrap = wrap;
        self
    }
    pub fn autorepeat(mut self, repeat: bool) -> Self {
        self.repeat = repeat;
        self
    }
}

struct Hold {
    timer: Option<Task<()>>,
    repeated: bool,
    value: i64,
    limits: Limits,
    change: Handler<i64>,
}
impl Hold {
    fn adjust(&self, plus: bool, fast: bool, w: &mut Window, cx: &mut App) -> bool {
        let v = self.limits.next(self.value, plus, fast);
        if v != self.value {
            (self.change)(&v, w, cx);
            true
        } else {
            false
        }
    }
    fn start(
        &mut self,
        plus: bool,
        fast: bool,
        repeat: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.repeated = false;
        self.timer = None;
        if repeat {
            self.timer = Some(cx.spawn_in(w, async move |state, cx| {
                let mut delay = 420;
                loop {
                    cx.background_executor()
                        .timer(Duration::from_millis(delay))
                        .await;
                    let keep = state
                        .update_in(cx, |s, w, cx| {
                            s.repeated = true;
                            s.adjust(plus, fast, w, cx)
                        })
                        .unwrap_or(false);
                    if !keep {
                        break;
                    }
                    delay = 94;
                }
            }));
        }
    }
}
impl RenderOnce for Stepper {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::get(cx);
        let value = self.value;
        let limits = self.limits;
        let state = w.use_keyed_state(self.id, cx, |w, cx: &mut Context<Hold>| {
            cx.observe_window_activation(w, |s, w, _| {
                if !w.is_window_active() {
                    s.timer = None;
                }
            })
            .detach();
            Hold {
                timer: None,
                repeated: false,
                value,
                limits,
                change: self.change.clone(),
            }
        });
        state.update(cx, |s, _| {
            s.limits = limits;
            s.value = value;
            s.change = self.change;
        });
        let radius = p.radius(7., 17.);
        let half = |plus: bool| {
            let enabled = limits.next(value, plus, false) != value;
            let label = format!(
                "{} · {} · {}",
                self.label,
                if plus { "+" } else { "−" },
                value
            );
            let node = if !enabled {
                row()
                    .id(("part", plus as usize))
                    .role(Role::Button)
                    .opacity(0.32)
            } else {
                let repeat = self.repeat;
                tap(("part", plus as usize))
                    .relative()
                    .on_mouse_down(
                        MouseButton::Left,
                        w.listener_for(&state, move |s, e: &MouseDownEvent, w, cx| {
                            s.start(plus, e.modifiers.shift, repeat, w, cx);
                        }),
                    )
                    .on_mouse_up_out(
                        MouseButton::Left,
                        w.listener_for(&state, |s, _, _, _| s.timer = None),
                    )
                    .on_mouse_up(
                        MouseButton::Left,
                        w.listener_for(&state, |s, _, _, _| s.timer = None),
                    )
                    .on_hover(w.listener_for(&state, |s, over: &bool, _, _| {
                        if !over {
                            s.timer = None
                        }
                    }))
                    .on_click(w.listener_for(&state, move |s, e: &ClickEvent, w, cx| {
                        if !matches!(e, ClickEvent::Mouse(_)) || !s.repeated {
                            s.adjust(plus, e.modifiers().shift, w, cx);
                        }
                    }))
                    .on_key_down(w.listener_for(&state, move |s, e: &KeyDownEvent, w, cx| {
                        let plus = match e.keystroke.key.as_str() {
                            "up" | "right" => true,
                            "down" | "left" => false,
                            "escape" => {
                                s.timer = None;
                                s.repeated = true;
                                return;
                            }
                            _ => return,
                        };
                        s.adjust(plus, e.keystroke.modifiers.shift, w, cx);
                        w.prevent_default();
                        cx.stop_propagation();
                    }))
            };
            node.aria_label(label)
                .h(px(34.))
                .w(px(HALF_WIDTH))
                .flex_shrink_0()
                .rounded_l(if plus { px(0.) } else { radius })
                .rounded_r(if plus { radius } else { px(0.) })
                .when(enabled, |d| d.with_feedback(p.feedback().confined()))
                .justify_center()
                .child(icon(
                    if plus { Symbol::Plus } else { Symbol::Minus },
                    18.,
                    p.ink,
                ))
                .a11y_disabled(!enabled)
        };
        targets(
            self.id,
            row()
                .relative()
                .child(half(false))
                .child(
                    crate::components::rule(p)
                        .absolute()
                        .left(px(HALF_WIDTH - 0.5)),
                )
                .child(half(true)),
        )
        .rounded(radius)
        .bg(p.shade(if p.dark { 30 } else { 17 }))
        .flex_shrink_0()
        .id(self.id)
        .role(Role::Group)
        .aria_label(self.label)
        .aria_value(value.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::Limits;
    #[test]
    fn bounded_steps_wrap_only_at_the_end() {
        let l = Limits {
            min: -2,
            max: 5,
            step: 3,
            wrap: true,
        };
        assert_eq!(l.next(4, true, false), 5);
        assert_eq!(l.next(5, true, false), -2);
        assert_eq!(l.next(-2, false, true), 5);
        let l = Limits {
            min: i64::MIN,
            max: i64::MAX,
            step: i64::MAX,
            wrap: false,
        };
        assert_eq!(l.next(0, true, true), i64::MAX);
        assert_eq!(l.next(0, false, true), i64::MIN);
    }
}
