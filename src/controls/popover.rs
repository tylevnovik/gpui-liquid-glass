//! Nonmodal anchored details. Keep the owner in control of the open state.
//! A click in the document dismisses the panel and can activate another tool.
use super::*;
use crate::components::menu as material;
use gpui_kit::base::Popup;
use std::cell::Cell;

struct Presentation {
    motion: motion::menu::Motion,
    open: bool,
    anchor: Rc<Cell<Bounds<Pixels>>>,
    button: FocusHandle,
    body: FocusHandle,
    offset: Pixels,
}

#[derive(gpui::IntoElement)]
pub struct Popover {
    id: &'static str,
    label: SharedString,
    trigger: Option<AnyElement>,
    initial_focus: Option<FocusHandle>,
    content: AnyElement,
    visible: bool,
    width: f32,
    inset: f32,
    scroll: Option<ScrollHandle>,
    change: Handler<bool>,
}
impl Popover {
    pub fn new(
        id: &'static str,
        label: impl Into<SharedString>,
        visible: bool,
        content: impl IntoElement,
        change: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            label: label.into(),
            trigger: None,
            initial_focus: None,
            content: content.into_any_element(),
            visible,
            width: 326.,
            inset: 0.,
            scroll: None,
            change: Rc::new(change),
        }
    }
    /// Noninteractive contents. The popover supplies button and focus behavior.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }
    /// Focus an editor in the panel on entry. The default is the panel.
    pub fn initial_focus(mut self, handle: &FocusHandle) -> Self {
        self.initial_focus = Some(handle.clone());
        self
    }
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(100.);
        self
    }
    pub fn top_inset(mut self, inset: f32) -> Self {
        self.inset = inset.max(0.);
        self
    }
    pub fn track_scroll(mut self, scroll: &ScrollHandle) -> Self {
        self.scroll = Some(scroll.clone());
        self
    }
}

fn arrow(anchor: Rc<Cell<Bounds<Pixels>>>, p: Palette) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |b, _, w, _| {
            let a = anchor.get();
            let from_top = b.top() >= a.bottom();
            if b.size.width < px(70.) || (!from_top && b.bottom() > a.top()) {
                return;
            }
            let x = a.center().x.clamp(b.left() + px(30.), b.right() - px(30.));
            let y = if from_top { b.top() } else { b.bottom() };
            let sign = if from_top { -1. } else { 1. };
            // Tangent at the rim and at the tip on both sides of the anchor.
            let at = |dx: f32, dy: f32| point(x + px(dx), y + px(sign * dy));
            let mut path = PathBuilder::fill();
            path.move_to(at(-15., -0.5));
            path.cubic_bezier_to(at(0., 9.), at(-6., -0.5), at(-5., 9.));
            path.cubic_bezier_to(at(15., -0.5), at(5., 9.), at(6., -0.5));
            path.close();
            if let Ok(path) = path.build() {
                w.paint_path(
                    path,
                    if p.glass {
                        p.sheet_fill()
                    } else {
                        rgb(p.sheet)
                    },
                )
            }
        },
    )
    .absolute()
    .inset_0()
}

impl RenderOnce for Popover {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::get(cx);
        let id = self.id;
        let visible = self.visible;
        let state = w.use_keyed_state((ElementId::from(id), "panel"), cx, |_, cx| Presentation {
            motion: Default::default(),
            open: false,
            anchor: Default::default(),
            button: cx.focus_handle(),
            body: cx.focus_handle(),
            offset: px(0.),
        });
        let offset = self.scroll.as_ref().map_or(px(0.), |s| s.offset().y);
        let motion = state.update(cx, |s, cx| {
            if visible != s.open {
                s.open = visible;
                s.offset = offset;
                s.motion.toward(visible);
                if visible {
                    w.focus(self.initial_focus.as_ref().unwrap_or(&s.body), cx)
                } else if s.body.contains_focused(w, cx) {
                    w.focus(&s.button, cx)
                }
            } else if visible && (offset - s.offset).abs() > px(0.5) {
                s.offset = offset;
                let close = self.change.clone();
                w.defer(cx, move |w, cx| close(&false, w, cx));
            }
            s.motion.draw(w, cx)
        });
        let s = state.read(cx);
        let trigger = self.trigger.unwrap_or_else(|| {
            row()
                .px(px(15.))
                .h(px(36.))
                .rounded_full()
                .bg(if visible {
                    tint(p.blue, 27)
                } else {
                    p.shade(17)
                })
                .child(text(self.label.clone(), 14., p.blue).font_weight(FontWeight::MEDIUM))
                .into_any_element()
        });
        let anchor = s.anchor.clone();
        let click = self.change.clone();
        let label = self.label;
        let button = tap((ElementId::from(id), "trigger"))
            .relative()
            .rounded_full()
            .track_focus(&s.button)
            .aria_label(label.clone())
            .aria_expanded(visible)
            .child(trigger)
            .with_feedback(p.feedback())
            .on_click(move |_, w, cx| {
                click(&!visible, w, cx);
                cx.stop_propagation()
            });
        let trigger = div()
            .child(button)
            .on_children_prepainted(move |bounds, _, _cx| {
                anchor.set(bounds[0]);
                #[cfg(feature = "capture")]
                crate::capture::record(id, &bounds, _cx);
            });
        let viewport = w.viewport_size();
        let top = px(self.inset).min(viewport.height * 0.5);
        let boundary = Bounds::new(
            point(px(0.), top),
            size(viewport.width, viewport.height - top),
        );
        let host = Popup::new(id, trigger)
            .flex_shrink_0()
            .anchor(Anchor::TopCenter)
            .offset(px(12.))
            .boundary(boundary);
        let Some(frame) = motion else { return host };
        let outside = self.change.clone();
        let anchor = s.anchor.clone();
        let escape = self.change;
        let radius = if p.glass {
            material::radius(frame)
        } else {
            px(10.)
        };
        let panel = col()
            .relative()
            .w(px(self.width).min((viewport.width - px(20.)).max(px(1.))))
            .rounded(radius)
            .shadow(material::shadow(p, frame))
            .when_else(
                p.glass,
                |d| d.child(material::surface(p, frame, 0.)),
                |d| d.bg(rgb(p.sheet)).border_1().border_color(p.stroke()),
            )
            .child(arrow(s.anchor.clone(), p))
            .child(
                div()
                    .w_full()
                    .max_h((boundary.size.height - px(32.)).max(px(64.)))
                    .p(px(16.))
                    .id((ElementId::from(id), "scroll"))
                    .overflow_y_scroll()
                    .child(self.content),
            )
            .id((ElementId::from(id), "content"))
            .occlude()
            .track_focus(&s.body)
            .role(Role::Group)
            .aria_label(label)
            .on_mouse_move(|_, w, _| w.refresh())
            .on_mouse_down_out(move |e, w, cx| {
                if visible && !anchor.get().contains(&e.position) {
                    outside(&false, w, cx)
                }
            })
            .on_key_down(move |e, w, cx| {
                if visible && e.keystroke.key == "escape" {
                    escape(&false, w, cx);
                    cx.stop_propagation();
                    w.prevent_default()
                }
            })
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .opacity((frame.height * 1.28).clamp(0., 1.));
        host.content(
            div()
                .relative()
                .top(px(-12. * (1. - frame.height)))
                .child(panel),
        )
    }
}
