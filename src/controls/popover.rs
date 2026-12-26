//! Nonmodal anchored details. Keep the owner in control of the open state.
//! A click in the document dismisses the panel and can activate another tool.
use super::*;
use crate::components::menu as material;
use gpui_kit::base::{POPUP_PRIORITY, layer_priority};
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

const GAP: Pixels = px(12.);

// Reserve the final gap even on the first frame. Choosing a side from the
// animated gap can make a panel jump across its trigger partway through.
struct Placement {
    anchor: Bounds<Pixels>,
    area: Bounds<Pixels>,
    above: Pixels,
    below: Pixels,
}

impl Placement {
    fn new(anchor: Bounds<Pixels>, viewport: Size<Pixels>, inset: Pixels) -> Self {
        let x = px(8.).min(viewport.width * 0.5);
        let y = px(8.).min(viewport.height * 0.5);
        let top = inset.max(y).min(viewport.height * 0.5);
        let area = Bounds::from_corners(
            point(x, top),
            point(viewport.width - x, viewport.height - y),
        );
        Self {
            anchor,
            area,
            above: (anchor.top() - GAP - area.top()).max(px(0.)),
            below: (area.bottom() - GAP - anchor.bottom()).max(px(0.)),
        }
    }

    fn max_height(&self) -> Pixels {
        self.above
            .max(self.below)
            .max(px(64.))
            .min(self.area.size.height)
    }

    fn origin(&self, panel: Size<Pixels>, progress: f32) -> Point<Pixels> {
        let gap = GAP * progress.clamp(0., 1.);
        let x = self.anchor.center().x - panel.width * 0.5;
        let y = if panel.height > self.below && self.above > self.below {
            self.anchor.top() - gap - panel.height
        } else {
            self.anchor.bottom() + gap
        };
        point(
            x.clamp(
                self.area.left(),
                (self.area.right() - panel.width).max(self.area.left()),
            ),
            y.clamp(
                self.area.top(),
                (self.area.bottom() - panel.height).max(self.area.top()),
            ),
        )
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
        let offset = self
            .scroll
            .as_ref()
            .map_or(px(0.), |s| s.offset().y.clamp(-s.max_offset().y, px(0.)));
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
                {
                    crate::capture::record(id, &bounds, _cx);
                    // Embedded calendars also publish their header under id.
                    crate::capture::record(&format!("{id}-trigger"), &bounds, _cx);
                }
            });
        let viewport = w.viewport_size();
        let host = div().id(id).flex_shrink_0().child(trigger);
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
                    .min_h_0()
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
        // Measure after this frame's trigger, before scheduling any paint.
        // The whole panel (including its hitboxes) uses one absolute origin.
        let trigger = s.anchor.clone();
        let priority = layer_priority(POPUP_PRIORITY);
        host.child(
            canvas(
                move |_, w, cx| {
                    let placement = Placement::new(trigger.get(), viewport, px(self.inset));
                    let mut panel = panel.max_h(placement.max_height()).into_any_element();
                    let space = size(AvailableSpace::MaxContent, AvailableSpace::MaxContent);
                    let measured = panel.layout_as_root(space, w, cx);
                    let origin = w.pixel_snap_point(placement.origin(measured, frame.height));
                    #[cfg(feature = "capture")]
                    crate::capture::record(
                        &format!("{id}-panel"),
                        &[Bounds::new(origin, measured)],
                        cx,
                    );
                    w.defer_draw(panel, origin, priority, None);
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{Bounds, Placement, point, px, size};

    #[test]
    fn a_low_trigger_opens_above_from_the_first_frame() {
        let anchor = Bounds::new(point(px(240.), px(520.)), size(px(120.), px(36.)));
        let plan = Placement::new(anchor, size(px(600.), px(600.)), px(68.));
        let panel = size(px(288.), px(200.));
        for progress in [0., 0.25, 0.8, 1., 1.06] {
            let origin = plan.origin(panel, progress);
            assert_eq!(origin.x, px(156.));
            assert!(origin.y + panel.height <= anchor.top());
        }
        assert_eq!(plan.origin(panel, 1.).y, px(308.));
        assert_eq!(plan.max_height(), px(440.));
    }

    #[test]
    fn prefer_below_when_it_fits_and_reserve_the_full_arrow_gap() {
        let anchor = Bounds::new(point(px(0.), px(400.)), size(px(90.), px(36.)));
        let plan = Placement::new(anchor, size(px(600.), px(600.)), px(0.));
        let fits = size(px(288.), px(144.));
        assert_eq!(plan.origin(fits, 1.), point(px(8.), px(448.)));
        let tall = size(px(288.), px(145.));
        assert_eq!(plan.origin(tall, 0.).y, px(255.));
        assert_eq!(plan.origin(tall, 1.).y, px(243.));
    }

    #[test]
    fn a_tall_panel_scrolls_on_the_roomier_side_inside_both_edges() {
        let anchor = Bounds::new(point(px(250.), px(110.)), size(px(64.), px(36.)));
        let plan = Placement::new(anchor, size(px(320.), px(400.)), px(68.));
        let panel = size(px(288.), plan.max_height());
        let origin = plan.origin(panel, 1.);
        assert_eq!(origin, point(px(24.), px(158.)));
        assert_eq!(origin.y + panel.height, px(392.));
        let tiny = Placement::new(anchor, size(px(8.), px(8.)), px(68.));
        assert_eq!(tiny.origin(panel, 1.), point(px(4.), px(4.)));
    }
}
