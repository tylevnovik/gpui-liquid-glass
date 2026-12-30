//! A bottom-attached sheet with two resting heights. The grabber responds
//! immediately to dragging and hands its current height back to a spring.
use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Detent {
    #[default]
    Medium,
    Large,
}
impl Detent {
    fn other(self) -> Self {
        match self {
            Self::Medium => Self::Large,
            Self::Large => Self::Medium,
        }
    }
}

#[derive(Clone, Copy)]
struct Heights {
    medium: f32,
    large: f32,
}
impl Heights {
    fn new(viewport: f32, preferred: f32) -> Self {
        let large = (viewport - 58.).max(1.);
        let medium = preferred.clamp(164., (large * 0.82).max(164.)).min(large);
        Self { medium, large }
    }
    fn height(self, level: Detent) -> f32 {
        if level == Detent::Large {
            self.large
        } else {
            self.medium
        }
    }
    fn limit(self, h: f32) -> f32 {
        if h > self.large {
            self.large + ((h - self.large) * 0.18).min(22.)
        } else {
            h.max(52.).min(self.large)
        }
    }
    fn settle(self, height: f32, velocity: f32) -> Option<Detent> {
        let projected = height + 0.12 * velocity.clamp(-1700., 1700.);
        if projected < self.medium * 0.55 {
            None
        } else if projected < (self.medium + self.large) * 0.5 {
            Some(Detent::Medium)
        } else {
            Some(Detent::Large)
        }
    }
}
struct Drag {
    origin: Pixels,
    initial: f32,
    position: f32,
    last: Instant,
    velocity: f32,
    moved: bool,
}
impl Drag {
    fn track(&mut self, y: Pixels, limits: Heights) {
        let now = motion::now();
        let dy = f32::from(self.origin - y);
        self.moved |= dy.abs() > 4.;
        let h = limits.limit(self.initial + dy);
        let dt = now.duration_since(self.last).as_secs_f32();
        if dt > 0.12 {
            self.velocity = 0.;
        } else if dt > 0.001 && (h - self.position).abs() > 0.01 {
            let v = (h - self.position) / dt;
            self.velocity = 0.35 * self.velocity + 0.65 * v;
        }
        if h != self.position {
            self.last = now;
        }
        self.position = h;
    }
}
#[derive(Default)]
struct Pull {
    drag: Option<Drag>,
    travel: Slide,
    pressure: Slide,
    level: Detent,
}
impl Pull {
    fn cancel(&mut self, cx: &mut Context<Self>) {
        if self.drag.take().is_some() {
            cx.notify()
        }
    }
    fn track(&mut self, at: Pixels, limits: Heights, cx: &mut Context<Self>) {
        if let Some(drag) = &mut self.drag {
            drag.track(at, limits);
            self.travel.snap(drag.position);
            cx.notify()
        }
    }
}

#[derive(gpui::IntoElement)]
pub struct Sheet {
    id: &'static str,
    title: SharedString,
    detent: Option<Detent>,
    content: AnyElement,
    change: Handler<Option<Detent>>,
    width: f32,
    medium: f32,
    close: Option<SharedString>,
    trailing: Option<AnyElement>,
    fixed: Option<AnyElement>,
    scroll: Option<ScrollHandle>,
    expandable: bool,
}
impl Sheet {
    /// The change callback receives `None` on dismissal. Keep the element
    /// mounted for both states. Provide a new content tree on every render.
    pub fn new(
        id: &'static str,
        title: impl Into<SharedString>,
        detent: Option<Detent>,
        content: impl IntoElement,
        change: impl Fn(&Option<Detent>, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            title: title.into(),
            detent,
            content: content.into_any_element(),
            change: Rc::new(change),
            width: 548.,
            medium: 364.,
            close: None,
            trailing: None,
            fixed: None,
            scroll: None,
            expandable: true,
        }
    }
    pub fn width(mut self, v: f32) -> Self {
        self.width = v.max(280.);
        self
    }
    pub fn medium_height(mut self, v: f32) -> Self {
        self.medium = v.max(164.);
        self
    }
    pub fn close_label(mut self, text: impl Into<SharedString>) -> Self {
        self.close = Some(text.into());
        self
    }
    pub fn trailing(mut self, button: impl IntoElement) -> Self {
        self.trailing = Some(button.into_any_element());
        self
    }
    /// Keep a compact filter, segmented control or validation message below
    /// the title. Only the body scrolls. The header must fit the smaller detent.
    pub fn fixed_header(mut self, header: impl IntoElement) -> Self {
        self.fixed = Some(header.into_any_element());
        self
    }
    /// Give the host control of the body scroll position and show a vertical
    /// scrollbar. Keep the handle on the view. Switch or reset it when moving
    /// to another draft. A pop-up in the body can share this handle.
    pub fn track_scroll(mut self, handle: &ScrollHandle) -> Self {
        self.scroll = Some(handle.clone());
        self
    }
    pub fn expandable(mut self, can_expand: bool) -> Self {
        self.expandable = can_expand;
        self
    }
}
fn dismiss(change: Handler<Option<Detent>>) -> Handler<()> {
    Rc::new(move |_, w, cx| change(&None, w, cx))
}
impl RenderOnce for Sheet {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            title,
            detent,
            content,
            change,
            width,
            medium,
            close,
            trailing,
            fixed,
            scroll,
            expandable,
        } = self;
        let shown = detent.is_some();
        let Some(layer) = present(id, shown, w, cx) else {
            return div().absolute().size_0();
        };
        let area = layer.viewport;
        let frame = layer.frame;
        let p = Palette::get(cx);
        let width = px(width).min((area.width - px(26.)).max(px(1.)));
        let mut limits = Heights::new(area.height.into(), medium);
        if !expandable {
            limits.large = limits.medium;
        }
        let state = w.use_keyed_state(
            (ElementId::from(id), "pull"),
            cx,
            |w, cx: &mut Context<Pull>| {
                cx.observe_window_activation(w, |s, w, cx| {
                    if !w.is_window_active() {
                        s.cancel(cx)
                    }
                })
                .detach();
                Pull::default()
            },
        );
        let (level, height, held) = state.update(cx, |s, cx| {
            if let Some(level) = detent {
                s.level = level
            } else {
                s.drag = None
            }
            let h = if let Some(d) = &s.drag {
                d.position
            } else {
                s.travel.width(limits.height(s.level), w, cx)
            };
            let held = s.pressure.pressure(s.drag.is_some(), w, cx);
            (s.level, h, held)
        });
        let active = state.read(cx).drag.is_some();
        let finish = change.clone();
        let keys = change.clone();
        let toggle = change.clone();
        let release = Rc::new(w.listener_for(&state, move |s, e: &MouseUpEvent, w, cx| {
            s.track(e.position.y, limits, cx);
            if let Some(d) = s.drag.take() {
                let next = if d.moved {
                    limits
                        .settle(d.position, d.velocity)
                        .map(|v| if expandable { v } else { Detent::Medium })
                } else if expandable {
                    Some(level.other())
                } else {
                    Some(level)
                };
                if next != Some(level) {
                    finish(&next, w, cx);
                }
                cx.stop_propagation();
                cx.notify()
            }
        }));
        let quick = release.clone();
        let grab = row()
            .w_full()
            .justify_center()
            .h(px(25.))
            .flex_shrink_0()
            .child(
                div()
                    .rounded_full()
                    .w(px(39. + held * 11.))
                    .h(px(5. + held * 1.5))
                    .bg(p.shade(68)),
            )
            .id((ElementId::from(id), "grab"))
            .cursor_ns_resize()
            .when(!active, |d| {
                d.on_mouse_up(MouseButton::Left, move |e, w, cx| quick(e, w, cx))
            })
            .focusable()
            .tab_stop(expandable)
            .role(Role::Button)
            .aria_label(title.clone())
            .aria_expanded(level == Detent::Large)
            .focus_visible(move |s| s.bg(tint(p.blue, 34)))
            .on_click(move |ev, w, cx| {
                if shown && expandable && !matches!(ev, ClickEvent::Mouse(_)) {
                    toggle(&Some(level.other()), w, cx)
                }
            })
            .on_mouse_down(
                MouseButton::Left,
                w.listener_for(&state, move |s, e: &MouseDownEvent, _, cx| {
                    if shown {
                        s.drag = Some(Drag {
                            origin: e.position.y,
                            initial: height,
                            position: height,
                            last: motion::now(),
                            velocity: 0.,
                            moved: false,
                        });
                        s.pressure.press();
                        cx.notify()
                    }
                }),
            )
            .on_key_down(w.listener_for(&state, move |s, e: &KeyDownEvent, w, cx| {
                match e.keystroke.key.as_str() {
                    "escape" if active => s.cancel(cx),
                    "up" if expandable => keys(&Some(Detent::Large), w, cx),
                    "down" if expandable => keys(&Some(Detent::Medium), w, cx),
                    _ => return,
                }
                w.prevent_default();
                cx.stop_propagation();
            }));

        let done = dismiss(change.clone());
        let close_action = done.clone();
        let close = close.unwrap_or_else(|| crate::components::Labels::get(cx).close.into());
        let close = ActionButton::new((id, 0usize), close, move |e, w, cx| {
            if shown {
                close_action(e, w, cx)
            }
        })
        .style(ButtonStyle::Gray)
        .symbol_only(Symbol::X);
        let head = row()
            .w_full()
            .relative()
            .min_h(px(42.))
            .flex_shrink_0()
            .child(close)
            .child(
                bold(title.clone(), 17., p.ink)
                    .flex_1()
                    .text_center()
                    .px(px(8.))
                    .truncate(),
            )
            .child(trailing.unwrap_or_else(|| div().size(px(36.)).into_any_element()));
        #[cfg(feature = "capture")]
        let head = head.on_children_prepainted(move |b, _, cx| {
            crate::capture::record(&format!("{id}-head"), &b, cx)
        });
        let opaque = if expandable {
            fraction((height - limits.medium) / (limits.large - limits.medium).max(1.))
        } else {
            0.
        };
        let height = px(height.max(1.));
        let settle = frame.height;
        let opacity = (frame.depth * 1.5).clamp(0., 1.);
        let angle = p.radius(13., 29. + held * 2.);
        let body = div()
            .size_full()
            .id((ElementId::from(id), "body"))
            .overflow_y_scroll()
            .when_some(scroll.as_ref(), |d, handle| {
                d.pr(px(10.)).track_scroll(handle)
            })
            .child(content);
        let panel = col()
            .absolute()
            .w(width)
            .h(height)
            .left((area.width - width) * 0.5)
            .bottom(px(12.) - (height + px(14.)) * (1. - settle))
            .glass_surface(p, Glass::Frosted, angle, rgb(p.sheet))
            .shadow(crate::components::menu::shadow(p, frame))
            .opacity(opacity)
            .px(px(17.))
            .pb(px(17.))
            .overflow_hidden()
            .occlude()
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(angle)
                    .bg(tint(p.sheet, (opaque * 245.) as u8)),
            )
            .child(grab)
            .child(head)
            .when_some(fixed, |d, header| {
                d.child(div().w_full().mt(px(8.)).flex_shrink_0().child(header))
            })
            .child(
                div()
                    .relative()
                    .w_full()
                    .flex_1()
                    .min_h_0()
                    .mt(px(12.))
                    .child(body)
                    .when_some(scroll.as_ref(), |d, handle| {
                        d.child(gpui::component::scroll::Scrollbar::vertical(handle))
                    }),
            );
        #[cfg(feature = "capture")]
        let panel =
            panel.on_children_prepainted(move |b, _, cx| crate::capture::record(id, &b[1..], cx));
        let host = div().absolute().inset_0().child(panel).when(active, |d| {
            d.child(
                div()
                    .absolute()
                    .inset_0()
                    .occlude()
                    .cursor_ns_resize()
                    .on_mouse_move(w.listener_for(&state, move |s, e: &MouseMoveEvent, _, cx| {
                        if e.pressed_button == Some(MouseButton::Left) {
                            s.track(e.position.y, limits, cx)
                        } else {
                            s.cancel(cx)
                        }
                    }))
                    .on_mouse_up(MouseButton::Left, move |e, w, cx| release(e, w, cx))
                    .on_mouse_exit(w.listener_for(&state, |s, _, _, cx| s.cancel(cx)))
                    .on_mouse_up_out(
                        MouseButton::Left,
                        w.listener_for(&state, |s, _, _, cx| s.cancel(cx)),
                    ),
            )
        });
        layer.cover(title, host, done, w, cx)
    }
}
#[cfg(test)]
mod tests {
    use super::{Detent, Heights};
    #[test]
    fn drag_follows_initial_height_and_projected_velocity() {
        let limits = Heights::new(780., 340.);
        assert_eq!(limits.settle(415., 0.), Some(Detent::Medium));
        assert_eq!(limits.settle(415., 1400.), Some(Detent::Large));
        assert_eq!(limits.settle(300., -1400.), None);
        assert!(limits.limit(900.) < 750.);
        let short = Heights::new(175., 300.);
        assert!(short.medium <= short.large && short.large < 175.);
    }
}
