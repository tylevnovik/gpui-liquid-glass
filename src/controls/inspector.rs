//! A nonmodal inspector lives above the document, but never blocks it.
//! Position is window-relative so scrolling the inspected content won't
//! inadvertently move, close or reset the panel.
use super::*;
use crate::{components::menu as lens, motion::menu::Motion};

#[derive(Clone, Copy)]
struct Drag {
    start: Point<Pixels>,
    from: Point<Pixels>,
}

struct State {
    focus: FocusHandle,
    previous: Option<FocusHandle>,
    scroll: ScrollHandle,
    showing: bool,
    origin: Option<Point<Pixels>>,
    drag: Option<Drag>,
    spring: Motion,
}

impl State {
    fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_window_activation(w, |s, w, cx| {
            if !w.is_window_active() {
                s.cancel(cx)
            }
        })
        .detach();
        Self {
            focus: cx.focus_handle().tab_stop(true),
            previous: None,
            scroll: ScrollHandle::new(),
            showing: false,
            origin: None,
            drag: None,
            spring: Default::default(),
        }
    }
    fn cancel(&mut self, cx: &mut Context<Self>) {
        if let Some(drag) = self.drag.take() {
            self.origin = Some(drag.from);
            cx.notify();
        }
    }
    fn drag_to(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        if let Some(drag) = self.drag {
            self.origin = Some(drag.from + (at - drag.start));
            cx.notify();
        }
    }
    fn key(
        &mut self,
        e: &KeyDownEvent,
        dismiss: &Handler<()>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.showing {
            return;
        }
        if e.keystroke.key == "escape" {
            if self.drag.is_some() {
                self.cancel(cx)
            } else if !e.is_held {
                dismiss(&(), w, cx)
            }
        } else if self.focus.is_focused(w) && self.drag.is_none() {
            let step = px(if e.keystroke.modifiers.shift { 32. } else { 8. });
            let mut at = self.origin.unwrap_or_default();
            match e.keystroke.key.as_str() {
                "left" => at.x -= step,
                "right" => at.x += step,
                "up" => at.y -= step,
                "down" => at.y += step,
                "home" => {}
                _ => return,
            }
            self.origin = (e.keystroke.key != "home").then_some(at);
            cx.notify();
        } else {
            return;
        }
        w.prevent_default();
        cx.stop_propagation()
    }
}

fn fit(
    screen: Size<Pixels>,
    requested: Size<Pixels>,
    top: Pixels,
    at: Option<Point<Pixels>>,
) -> Bounds<Pixels> {
    let margin = px(12.).min(screen.width * 0.08).min(screen.height * 0.08);
    let top = top.min(screen.height * 0.4).max(margin);
    let size = size(
        requested.width.min(screen.width - margin * 2.).max(px(1.)),
        requested
            .height
            .min(screen.height - top - margin)
            .max(px(1.)),
    );
    let right = (screen.width - margin - size.width).max(margin);
    let bottom = (screen.height - margin - size.height).max(top);
    let at = at.unwrap_or(point(right - px(18.), top + px(18.)));
    Bounds::new(
        point(at.x.clamp(margin, right), at.y.clamp(top, bottom)),
        size,
    )
}

/// Persistent, draggable supplementary controls in the same GPUI window.
/// Keep it mounted while closed for focus restoration and the exit spring.
/// Supply the current selection's content on every render.
#[derive(gpui::IntoElement)]
pub struct Inspector {
    id: &'static str,
    title: SharedString,
    close: SharedString,
    showing: bool,
    content: AnyElement,
    size: Size<Pixels>,
    top: Pixels,
    dismiss: Handler<()>,
}
impl Inspector {
    pub fn new(
        id: &'static str,
        title: impl Into<SharedString>,
        showing: bool,
        content: impl IntoElement,
        dismiss: impl Fn(&(), &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            title: title.into(),
            close: "Close".into(),
            showing,
            content: content.into_any_element(),
            size: size(px(278.), px(248.)),
            top: px(12.),
            dismiss: Rc::new(dismiss),
        }
    }
    pub fn size(mut self, width: f32, height: f32) -> Self {
        if width.is_finite() && height.is_finite() {
            self.size = size(px(width.max(182.)), px(height.max(98.)))
        }
        self
    }
    pub fn top_inset(mut self, top: f32) -> Self {
        if top.is_finite() {
            self.top = px(top.max(0.))
        }
        self
    }
    pub fn close_label(mut self, close: impl Into<SharedString>) -> Self {
        self.close = close.into();
        self
    }
}

impl RenderOnce for Inspector {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            title,
            close,
            showing,
            content,
            size,
            top,
            dismiss,
        } = self;
        let p = Palette::get(cx);
        let state = w.use_keyed_state((ElementId::from(id), "inspector"), cx, State::new);
        let screen = w.viewport_size();
        let frame = state.update(cx, |s, cx| {
            if s.showing != showing {
                s.showing = showing;
                s.spring.toward(showing);
                if showing {
                    s.previous = w.focused(cx);
                    w.focus(&s.focus, cx);
                } else {
                    s.cancel(cx);
                    if let Some(prev) = s.previous.take()
                        && s.focus.contains_focused(w, cx)
                    {
                        w.focus(&prev, cx)
                    }
                }
            }
            let rect = fit(screen, size, top, s.origin);
            s.origin = Some(rect.origin);
            s.spring.draw(w, cx).map(|frame| (rect, frame))
        });
        let Some((rect, frame)) = frame else {
            return div().absolute().size_0();
        };
        let s = state.read(cx);
        let button = dismiss.clone();
        let close_button = tap((id, 1usize))
            .size(px(28.))
            .flex_shrink_0()
            .rounded_full()
            .aria_label(close)
            .bg(p.shade(17))
            .hover(move |d| d.bg(p.shade(30)))
            .flex()
            .items_center()
            .justify_center()
            .child(icon(Symbol::X, 15., p.muted))
            .on_click(move |_, w, cx| {
                if showing {
                    button(&(), w, cx)
                }
                cx.stop_propagation()
            });
        let handle = row()
            .flex_1()
            .min_w_0()
            .h(px(34.))
            .gap(px(7.))
            .pl(px(3.))
            .child(icon(Symbol::GripVertical, 14., p.muted))
            .child(bold(title.clone(), 15., p.ink).truncate())
            .id((id, 0usize))
            .cursor_move()
            .on_mouse_down(
                MouseButton::Left,
                w.listener_for(&state, move |s, e: &MouseDownEvent, w, cx| {
                    w.focus(&s.focus, cx);
                    if e.click_count == 2 {
                        s.origin = None;
                        s.drag = None;
                    } else {
                        s.drag = Some(Drag {
                            start: e.position,
                            from: rect.origin,
                        })
                    }
                    w.prevent_default();
                    cx.stop_propagation();
                    cx.notify()
                }),
            );
        let header = targets(
            id,
            row()
                .w_full()
                .gap(px(5.))
                .flex_shrink_0()
                .child(handle)
                .child(close_button),
        );
        let body = div()
            .id((id, 2usize))
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&s.scroll)
            .child(content);
        let width = rect.size.width * (0.87 + 0.13 * frame.width);
        let height = rect.size.height * (0.82 + 0.18 * frame.height);
        let panel = col()
            .absolute()
            .left(rect.center().x - width * 0.5)
            .top(rect.top())
            .w(width)
            .h(height)
            .rounded(if p.glass {
                lens::radius(frame)
            } else {
                px(10.)
            })
            .shadow(lens::shadow(p, frame))
            .overflow_hidden()
            .occlude()
            .when_else(
                p.glass,
                |d| d.child(lens::surface(p, frame, 0.)),
                |d| d.bg(rgb(p.sheet)).border_1().border_color(p.stroke()),
            )
            .child(
                col()
                    .w(rect.size.width)
                    .h(rect.size.height)
                    .flex_shrink_0()
                    .p(px(13.))
                    .gap(px(9.))
                    .child(header)
                    .child(body)
                    .opacity((frame.height * 1.8 - 0.8).clamp(0., 1.)),
            )
            .opacity((frame.height * 2.).clamp(0., 1.))
            .id((id, 3usize))
            .role(Role::Dialog)
            .aria_label(title)
            .track_focus(&s.focus)
            .focus_visible(move |d| d.shadow(focus_ring(p.blue)))
            .on_key_down(w.listener_for(&state, move |s, e, w, cx| s.key(e, &dismiss, w, cx)))
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .on_mouse_move(|_, w, _| w.refresh());
        let mut layer = div().size_full().child(panel);
        if s.drag.is_some() {
            layer = layer.child(
                div()
                    .absolute()
                    .inset_0()
                    .occlude()
                    .cursor_move()
                    .on_mouse_move(w.listener_for(&state, |s, e: &MouseMoveEvent, _, cx| {
                        if e.pressed_button == Some(MouseButton::Left) {
                            s.drag_to(e.position, cx)
                        } else {
                            s.cancel(cx)
                        }
                    }))
                    .on_mouse_up(
                        MouseButton::Left,
                        w.listener_for(&state, |s, e: &MouseUpEvent, _, cx| {
                            s.drag_to(e.position, cx);
                            s.drag = None;
                            cx.notify()
                        }),
                    )
                    .on_mouse_exit(w.listener_for(&state, |s, _, _, cx| s.cancel(cx))),
            );
        }
        window_layer(layer, w)
    }
}

#[cfg(test)]
mod tests {
    use super::{fit, point, px, size};
    #[test]
    fn handle_stays_reachable_after_resizing() {
        let screen = size(px(241.), px(152.));
        let rect = fit(
            screen,
            size(px(300.), px(320.)),
            px(80.),
            Some(point(px(900.), -px(190.))),
        );
        assert!(
            rect.left() >= px(0.)
                && rect.top() >= px(0.)
                && rect.right() <= screen.width
                && rect.bottom() <= screen.height
        );
    }
}
