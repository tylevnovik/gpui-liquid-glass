//! One anchored control for application preferences and data choices.
//! The trigger retains its layout while the lens owns the moving pixels.
use super::*;
use gpui_kit::{
    base::{
        A11yDisabledExt, Popup, Select,
        actions::{SelectDown, SelectUp},
    },
    component::scroll::Scrollbar,
};
use std::{cell::Cell, rc::Rc};

use crate::components::menu as lens;
mod shape;
use crate::motion::menu::{Frame, Motion};
use shape::{GAP, PAD, Plan, ROW, Shape, menu_width};

#[derive(Clone, Copy)]
struct Layer {
    frame: Frame,
    pressure: f32,
    marker_y: f32,
    scroll_y: f32,
    intensity: f32,
}

// Keep the trigger and the positioner's fitted origin in one allocation.
// The origin is published just before the deferred subtree is prepainted.
#[derive(Default)]
struct PopupPlacement {
    trigger: Cell<Bounds<Pixels>>,
    resolved: Cell<Option<Point<Pixels>>>,
}

struct AlignedPopup {
    placement: Rc<PopupPlacement>,
    source_top: Option<Pixels>,
    child: AnyElement,
}

// GPUI Base rounds the relative displacement to whole logical pixels.
// Restore the fitted device-pixel origin, including in scrolled parents.
// The child, its hitboxes and the positioner's occluding region then agree.
fn fitted_offset(
    offset: Point<Pixels>,
    observed: Point<Pixels>,
    fitted: Point<Pixels>,
) -> Point<Pixels> {
    offset + (fitted - observed)
}

fn baseline_adjustment(trigger: Pixels, popup: Pixels, source: Pixels, scale: f32) -> Pixels {
    let delta = trigger - popup - source;
    // A real flip or viewport constraint must take precedence over alignment.
    if delta.abs() <= px(0.501 + 1. / scale) {
        delta
    } else {
        px(0.)
    }
}

impl Element for AlignedPopup {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        w: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(w, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        w: &mut Window,
        cx: &mut App,
    ) {
        let origin = self.placement.resolved.take().unwrap_or(bounds.origin);
        let mut fitted = w.pixel_snap_point(origin);
        if let Some(source) = self.source_top {
            fitted.y += baseline_adjustment(
                self.placement.trigger.get().top(),
                fitted.y,
                source,
                w.scale_factor(),
            );
        }
        let offset = fitted_offset(
            w.pixel_snap_point(w.element_offset()),
            bounds.origin,
            fitted,
        );
        w.with_absolute_element_offset(offset, |w| self.child.prepaint(w, cx));
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        w: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(w, cx);
    }
}

/// An action menu does not store a selection. Even repeated invocations
/// of the same command are dispatched, exactly once per confirmation.
pub fn action_menu<A: Clone + 'static>(
    id: impl Into<SharedString>,
    caption: impl Into<String>,
    mut actions: Vec<Choice<A>>,
    run: impl Fn(&A, &mut Window, &mut App) + 'static,
) -> Button<A> {
    for a in &mut actions {
        a.selected = false;
    }
    Button::new(id, caption, actions, run).style(Style::Commands)
}

pub struct Choice<A> {
    label: String,
    heading: bool,
    pub hint: &'static str,
    selected: bool,
    action: Option<A>,
}

impl<A> Choice<A> {
    pub fn command(label: impl Into<String>, action: A) -> Self {
        Self::new(label, false, action)
    }
    pub fn heading(label: impl Into<String>) -> Self {
        Self {
            heading: true,
            ..Self::disabled(label.into())
        }
    }
    pub fn new(label: impl Into<String>, selected: bool, action: A) -> Self {
        Self {
            label: label.into(),
            hint: "",
            heading: false,
            selected,
            action: Some(action),
        }
    }
    pub fn hint(mut self, hint: &'static str) -> Self {
        self.hint = hint;
        self
    }
    pub fn disabled(label: String) -> Self {
        Self {
            label,
            hint: "",
            heading: false,
            selected: false,
            action: None,
        }
    }
}

struct State {
    focus: FocusHandle,
    placement: Rc<PopupPlacement>,
    value_x: Rc<Cell<Pixels>>,
    visible: Rc<Cell<Bounds<Pixels>>>,
    scroll: ScrollHandle,
    opened: Option<Point<Pixels>>,
    motion: Motion,
    plan: Plan,
    pivot: usize,
    active: usize,
    confirmed: bool,
    marked: bool,
    dragged_from: Option<Point<Pixels>>,
    press: crate::motion::Slide,
    marker: crate::motion::Slide,
    highlight: crate::motion::Slide,
}

impl State {
    fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        cx.on_blur(&focus, w, |s, _, cx| s.close(cx)).detach();
        cx.observe_window_activation(w, |s, w, cx| {
            if !w.is_window_active() {
                s.close(cx);
            }
        })
        .detach();
        Self {
            focus,
            placement: Default::default(),
            value_x: Default::default(),
            visible: Default::default(),
            scroll: ScrollHandle::new(),
            opened: None,
            motion: Default::default(),
            plan: Default::default(),
            pivot: 0,
            active: 0,
            confirmed: false,
            marked: false,
            dragged_from: None,
            press: Default::default(),
            marker: Default::default(),
            highlight: Default::default(),
        }
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        if self.opened.take().is_some() {
            self.dragged_from = None;
            self.motion.toward(false);
            cx.notify();
        }
    }

    fn expand(&mut self, plan: Plan) {
        self.confirmed = false;
        self.plan = plan;
        self.scroll
            .set_offset(point(px(0.), px(-(plan.first as f32) * plan.row_height)));
        if self.active != self.pivot {
            self.scroll.scroll_to_item(self.active);
        }
        self.motion.toward(true);
    }

    fn row_at(&self, at: Point<Pixels>, count: usize, w: &Window) -> Option<usize> {
        let bounds = self.scroll.bounds();
        if !bounds.contains(&at) || !self.visible.get().contains(&at) {
            return None;
        }
        let (i, middle) = self.plan.row_at(
            f32::from(at.y - bounds.top()),
            w.pixel_snap(self.scroll.offset().y).into(),
            count,
            w.scale_factor(),
        )?;
        self.visible
            .get()
            .contains(&point(at.x, bounds.top() + px(middle)))
            .then_some(i)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Style {
    /// Align the start of the lens with the start of the button.
    #[default]
    Start,
    /// Pin the trailing edge, useful on the right of a toolbar.
    End,
    /// Show the caption alone on the button.
    Caption,
    /// Use a palette icon in the title bar.
    Appearance,
    /// A menu of actions with a stable caption and no checkmarks.
    Commands,
}
type OnOpen = Rc<dyn Fn(&mut Window, &mut App)>;
type Change<A> = Rc<dyn Fn(&A, &mut Window, &mut App)>;

#[derive(gpui::IntoElement)]
pub struct Button<A: Clone + 'static> {
    id: SharedString,
    kind: Style,
    command_icon: Option<Glyph>,
    #[cfg(feature = "capture")]
    probe: Option<SharedString>,
    caption: String,
    choices: Rc<Vec<Choice<A>>>,
    top_inset: f32,
    scroll: ScrollHandle,
    opening: Option<OnOpen>,
    change: Change<A>,
}

impl<A: Clone + 'static> Button<A> {
    /// Called before measuring a fresh menu. Useful for stopping parent inertia.
    pub fn on_open(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.opening = Some(Rc::new(f));
        self
    }
    /// Override the id used by the optional capture driver.
    pub fn probe(self, _name: impl Into<SharedString>) -> Self {
        #[cfg(feature = "capture")]
        {
            let mut this = self;
            this.probe = Some(_name.into());
            this
        }
        #[cfg(not(feature = "capture"))]
        {
            self
        }
    }
    pub fn style(mut self, style: Style) -> Self {
        self.kind = style;
        self
    }
    /// Use a 30-pixel trigger for an action menu. The caption remains the
    /// accessible name and hover tooltip. Value pickers keep their text.
    pub fn command_icon(mut self, icon: Glyph) -> Self {
        self.command_icon = Some(icon);
        self
    }
    /// Reserve space for a custom in-window title bar. The default is zero.
    /// A picker inside that bar can still grow downward from its own edge.
    pub fn top_inset(mut self, height: f32) -> Self {
        self.top_inset = if height.is_finite() {
            height.max(0.)
        } else {
            0.
        };
        self
    }
    /// Close the menu if its document scrolls.
    pub fn track_scroll(mut self, scroll: &ScrollHandle) -> Self {
        self.scroll = scroll.clone();
        self
    }
    pub fn new(
        id: impl Into<SharedString>,
        caption: impl Into<String>,
        choices: Vec<Choice<A>>,
        change: impl Fn(&A, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            kind: Style::Start,
            command_icon: None,
            opening: None,
            #[cfg(feature = "capture")]
            probe: None,
            caption: caption.into(),
            choices: Rc::new(choices),
            top_inset: 0.,
            scroll: ScrollHandle::new(),
            change: Rc::new(change),
        }
    }
}

#[derive(Clone)]
struct Menu<A> {
    state: Entity<State>,
    scroll: ScrollHandle,
    choices: Rc<Vec<Choice<A>>>,
    top_inset: f32,
    opening: Option<OnOpen>,
    change: Change<A>,
}

impl<A: Clone + 'static> Menu<A> {
    fn set_open(&self, open: bool, w: &mut Window, cx: &mut App) {
        if !open {
            return self.state.update(cx, State::close);
        }
        if self.state.read(cx).opened.is_some() {
            return;
        }
        if let Some(opening) = &self.opening {
            opening(w, cx);
        }
        let glass = Palette::get(cx).glass;
        self.state.update(cx, |s, cx| {
            s.focus.focus(w, cx);
            s.opened = Some(self.scroll.offset());
            s.pivot = self
                .choices
                .iter()
                .position(|c| c.selected)
                .or_else(|| self.choices.iter().position(|c| c.action.is_some()))
                .unwrap_or_default();
            s.active = s.pivot;
            s.marked = w.last_input_was_keyboard();
            s.marker = Default::default();
            s.highlight = Default::default();
            // A new value can put the next menu on the opposite side of
            // the button. Retain the old layout until the two shapes meet.
            if !s.confirmed || !glass {
                s.expand(Plan::fit(
                    s.placement.trigger.get(),
                    w.viewport_size().height.into(),
                    self.choices.len(),
                    s.pivot,
                    self.top_inset,
                    glass,
                    w.pixel_snap(px(ROW)).into(),
                ));
            }
            cx.notify();
        });
    }

    fn grab(&self, at: Point<Pixels>, w: &mut Window, cx: &mut App) {
        self.set_open(true, w, cx);
        self.state.update(cx, |s, cx| {
            s.press.press();
            s.dragged_from = Some(at);
            cx.notify();
        });
    }

    // A click leaves the menu open. Holding and sliding to another row
    // commits on release, even when the original button is under the menu.
    fn release(&self, at: Point<Pixels>, w: &mut Window, cx: &mut App) {
        let Some(start) = self.state.update(cx, |s, cx| {
            let start = s.dragged_from.take();
            if start.is_some() {
                cx.notify();
            }
            start
        }) else {
            return;
        };
        if (at.x - start.x).abs().max((at.y - start.y).abs()) <= px(5.) {
            return;
        }
        let s = self.state.read(cx);
        if let Some(i) = s.row_at(at, self.choices.len(), w) {
            self.choose(i, w, cx);
        } else if !s.placement.trigger.get().contains(&at) {
            self.set_open(false, w, cx);
        }
    }

    fn track_release(&self) -> impl IntoElement + use<A> {
        let menu = self.clone();
        canvas(
            |_, _, _| (),
            move |_, _, w, _| {
                let exit = menu.clone();
                w.on_mouse_event(move |e: &MouseUpEvent, phase, w, cx| {
                    if phase == DispatchPhase::Capture && e.button == MouseButton::Left {
                        menu.release(e.position, w, cx);
                    }
                });
                w.on_mouse_event(move |_: &MouseExitEvent, phase, w, cx| {
                    if phase == DispatchPhase::Capture {
                        exit.set_open(false, w, cx);
                    }
                });
            },
        )
        .absolute()
        .inset_0()
    }

    fn highlight(&self, i: usize, keyboard: bool, cx: &mut App) {
        self.state.update(cx, |s, cx| {
            if s.opened.is_some() && (s.active != i || !s.marked || keyboard) {
                if !s.marked {
                    s.marker = Default::default();
                }
                s.marked = true;
                s.active = i;
                if keyboard && !s.confirmed {
                    s.scroll.scroll_to_item(i);
                }
                cx.notify();
            }
        });
    }

    fn step(&self, forward: bool, edge: bool, cx: &mut App) {
        let s = self.state.read(cx);
        if s.opened.is_none() {
            return;
        }
        let n = self.choices.len();
        let start = match (forward, edge) {
            (true, true) => n - 1,
            (false, true) => 0,
            _ => s.active,
        };
        for step in 1..=n {
            let index = (start + if forward { step } else { n - step }) % n;
            if self.choices[index].action.is_some() {
                self.highlight(index, true, cx);
                break;
            }
        }
        cx.stop_propagation();
    }

    fn choose(&self, i: usize, w: &mut Window, cx: &mut App) {
        if self.state.read(cx).opened.is_none() {
            return;
        }
        let Some(choice) = self.choices.get(i) else {
            return;
        };
        let Some(action) = choice.action.as_ref() else {
            return;
        };
        self.state.update(cx, |s, cx| {
            if !choice.selected {
                // Drag release and Enter can arrive before the hover spring
                // reaches the chosen row. Confirm at the actual item once.
                s.confirmed = true;
                s.active = i;
                s.marked = true;
                s.marker = Default::default();
                s.highlight.press();
                s.press.press();
            }
            s.close(cx);
        });
        if !choice.selected {
            (self.change)(action, w, cx);
        }
        cx.stop_propagation();
    }

    fn list(&self, button: &Button<A>, p: Palette, shape: &Shape, layer: Layer, cx: &App) -> Div {
        let s = self.state.read(cx);
        let offset = layer.scroll_y;
        let mut list = col().size_full();
        for (i, c) in self.choices.iter().enumerate() {
            if c.heading {
                list = list.child(
                    row()
                        .w_full()
                        .px(px(11.))
                        .h(px(shape.row_height))
                        .flex_shrink_0()
                        .gap(px(9.))
                        .opacity(shape.row_alpha(offset + i as f32 * shape.row_height))
                        .child(bold(c.label.clone(), 11.5, p.muted).truncate())
                        .child(div().flex_1().h(px(1.)).bg(p.stroke()))
                        .id(("group", i))
                        .when(c.label.chars().count() > 13, |d| {
                            let hint = c.label.clone();
                            d.tooltip(move |w, cx| Tooltip::new(hint.clone()).build(w, cx))
                        }),
                );
                continue;
            }
            let disabled = c.action.is_none();
            let active = i == s.active;
            let hover = self.clone();
            let click = self.clone();
            let press = self.state.clone();
            let name = c.label.clone();
            let row_y = offset + i as f32 * shape.row_height;
            let shared = c.selected && shape.shared_shift.is_some();
            let opacity = shape.row_alpha(row_y);
            let row = row()
                .id(("choice", i))
                .w_full()
                .relative()
                .px(px(10.))
                .h(px(shape.row_height))
                .flex_shrink_0()
                .gap(px(7.))
                .opacity(opacity)
                .rounded(p.radius(5., shape.row_height / 2.))
                .role(Role::ListBoxOption)
                .aria_selected(c.selected)
                .aria_label(format!("{name} {}", c.hint))
                .when(active, |d| {
                    d.aria_active_descendant().when(!p.glass, |d| {
                        d.bg(tint(p.blue, if p.dark { 53 } else { 28 }))
                    })
                })
                .when(
                    !disabled && s.opened.is_some() && !s.confirmed && opacity > 0.2,
                    |d| {
                        d.cursor_pointer()
                            .on_mouse_move(move |_, _, cx| hover.highlight(i, false, cx))
                            .when(p.glass, |d| {
                                d.on_mouse_down(MouseButton::Left, move |_, _, cx| {
                                    press.update(cx, |s, cx| {
                                        s.press.press();
                                        s.marked = true;
                                        s.active = i;
                                        cx.notify();
                                    });
                                })
                            })
                            .on_click(move |_, w, cx| click.choose(i, w, cx))
                            .when(!p.glass, |d| d.with_feedback(p.feedback()))
                    },
                )
                .child(div().w(px(15.)).flex_shrink_0().when(c.selected, |d| {
                    d.opacity(shape.detail)
                        .child(icon(Glyph::Check, 15., p.blue))
                }))
                .child(
                    text(name.clone(), 13., if disabled { p.faint } else { p.ink })
                        .min_w_0()
                        .truncate()
                        .when(shared, |d| d.opacity(0.))
                        .when(c.selected, |d| d.font_weight(FontWeight::SEMIBOLD)),
                )
                .when(!c.hint.is_empty() && !shared, |d| {
                    d.child(gap()).child(
                        text(c.hint, 12., p.muted)
                            .pr(px(5.))
                            .whitespace_nowrap()
                            .flex_shrink_0(),
                    )
                })
                .when(
                    shape::text_width(&name, c.hint) > shape.list_width - 54.,
                    |d| {
                        let label = format!("{name}  {}", c.hint);
                        d.tooltip(move |w, cx| Tooltip::new(label.clone()).build(w, cx))
                    },
                )
                .a11y_disabled(disabled);
            list = list.child(row);
        }
        let scroll = s.scroll.clone();
        #[cfg(feature = "capture")]
        let list = {
            // GPUI stores tracked child rectangles on the scroll handle.
            let handle = scroll.clone();
            list.on_children_prepainted(move |_, _, cx| {
                crate::capture::record_scroll("sheet-options", &handle, cx);
            })
        };
        div()
            .size_full()
            .relative()
            .overflow_hidden()
            .when(p.glass && layer.intensity > 0., |d| {
                let y = offset + layer.marker_y;
                let squeeze = layer.pressure * 1.4;
                d.child(
                    div()
                        .absolute()
                        .top(px(y + squeeze))
                        .left(px(2. * squeeze))
                        .right(px(2. * squeeze))
                        .h(px(shape.row_height - 2. * squeeze))
                        .rounded(px(shape.row_height * 0.5))
                        .bg(tint(
                            p.blue,
                            (if p.dark { 57 } else { 29 }) + (layer.pressure * 22.) as u8,
                        ))
                        .opacity(layer.intensity * shape.row_alpha(y)),
                )
            })
            .child(
                list.id("list")
                    .role(Role::ListBox)
                    .aria_label(button.caption.clone())
                    .overflow_y_scroll()
                    .track_scroll(&scroll),
            )
            .when(shape.scrollbar > 0., |d| {
                d.child(
                    div()
                        .absolute()
                        .inset_0()
                        .opacity(shape.scrollbar)
                        .child(Scrollbar::vertical(&scroll)),
                )
            })
    }

    fn popup(
        &self,
        button: &Button<A>,
        p: Palette,
        w: &mut Window,
        cx: &App,
        layer: Layer,
    ) -> (Anchor, Pixels, AnyElement) {
        let s = self.state.read(cx);
        let anchor = s.placement.trigger.get();
        let plan = s.plan;
        let right = matches!(button.kind, Style::End | Style::Appearance);
        let corner = match (plan.flip, right) {
            (false, true) => Anchor::TopRight,
            (false, false) => Anchor::TopLeft,
            (true, true) => Anchor::BottomRight,
            (true, false) => Anchor::BottomLeft,
        };
        let width = menu_width(&self.choices, anchor.size.width, w.viewport_size().width);
        let mut shape = Shape::new(anchor.size, width, plan, layer.frame);
        if p.glass && s.confirmed {
            shape.confirm(width, layer.frame);
        } else if p.glass
            && button.carries_value()
            && let Some(index) = self.choices.iter().position(|c| c.selected)
        {
            shape.track_selection(plan, anchor.size.height.into(), index, layer.scroll_y);
        }
        let offset = if p.glass {
            let offset = -anchor.size.height - px(shape.source_top);
            shape.snap_source(w.pixel_snap(px(shape.source_top)).into());
            offset
        } else {
            px(GAP)
        };
        let list = self
            .list(button, p, &shape, layer, cx)
            .w(px(shape.list_width))
            .h(px(plan.height() - 2. * PAD))
            .absolute()
            .when(right, |d| d.right(px(PAD)))
            .when(!right, |d| d.left(px(PAD)))
            .top(px(shape.list_top));
        let outside = self.clone();
        let reverse = self.clone();
        let open = s.opened.is_some();
        let emerging = s.confirmed || shape.detail < 0.3;
        let frame = div()
            .id("surface")
            .relative()
            .w(px(shape.width))
            .h(px(shape.height))
            .overflow_hidden()
            .occlude()
            .when(p.glass, |d| {
                d.rounded(lens::radius(layer.frame).min(px(shape.height * 0.5)))
                    .shadow(lens::shadow(p, layer.frame))
                    .child(lens::surface(p, layer.frame, layer.pressure))
                    .when(shape.caption > 0., |d| {
                        let label = button
                            .face(p, false, shape.shared_shift.is_some())
                            .absolute()
                            .w(anchor.size.width)
                            .h(anchor.size.height)
                            .top(px(shape.source_top))
                            .when(right, |r| r.right_0())
                            .when(!right, |r| r.left_0())
                            .opacity(shape.caption);
                        #[cfg(windows)]
                        let label = label.when(shape.refocus > 0., |el| {
                            el.child(lens::label_blur(shape.refocus))
                        });
                        d.child(label)
                    })
                    .when_some(shape.shared_shift, |d, shift| {
                        d.child(button.aligned_value(p, s, &shape, width, shift))
                    })
                    .on_mouse_move(|_, w, _| w.refresh())
                    .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                        if (!open || emerging) && anchor.contains(&e.position) {
                            if !open {
                                reverse.grab(e.position, w, cx);
                            } else {
                                reverse.set_open(false, w, cx);
                            }
                            cx.stop_propagation();
                        }
                    })
                    .when(s.dragged_from.is_some(), |d| d.child(self.track_release()))
            })
            .when(!p.glass, |d| {
                d.rounded(px(9.))
                    .shadow(crate::notice::shadow(p))
                    .bg(rgb(p.sheet))
                    .border_1()
                    .border_color(p.stroke())
                    .opacity((layer.frame.height * 1.6).clamp(0., 1.))
            })
            .on_mouse_down_out(move |e, w, cx| {
                if !anchor.contains(&e.position) {
                    outside.set_open(false, w, cx);
                }
            })
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .child(list);
        let visible = s.visible.clone();
        let host = div()
            .child(frame)
            .on_children_prepainted(move |bounds, _, _cx| {
                visible.set(if emerging {
                    Bounds::default()
                } else {
                    bounds[0]
                });
                #[cfg(feature = "capture")]
                crate::capture::record("sheet-menu", &bounds, _cx)
            });
        let content = AlignedPopup {
            placement: s.placement.clone(),
            source_top: p.glass.then_some(px(shape.source_top)),
            child: host.into_any_element(),
        };
        (corner, offset, content.into_any_element())
    }
}

impl<A: Clone + 'static> Button<A> {
    fn carries_value(&self) -> bool {
        matches!(self.kind, Style::End | Style::Start)
    }

    // Keep one label until its list row is fully legible. The vertical shift
    // is zero unless a window edge requires the list to move.
    fn aligned_value(&self, p: Palette, s: &State, shape: &Shape, width: f32, shift: f32) -> Div {
        let anchor = s.placement.trigger.get();
        let right = self.kind == Style::End;
        let from_x = f32::from(s.value_x.get())
            + if right {
                shape.width - f32::from(anchor.size.width)
            } else {
                0.
            };
        let to_x = PAD
            + 10.
            + 15.
            + 7.
            + if right {
                (shape.width - width).max(0.)
            } else {
                0.
            };
        let t = shape.label;
        let left = (from_x + t * (to_x - from_x)).max(15.);
        let top =
            shape.source_top + (f32::from(anchor.size.height) - shape.row_height) * 0.5 + shift;
        let (value, hint) = self.value();
        let hint_alpha = if self.inline_hint() {
            1.
        } else {
            shape.row_alpha(top - shape.list_top)
        };
        let end_inset = PAD + 10. + 5.;
        row()
            .absolute()
            .left(px(left))
            .top(px(top))
            .h(px(shape.row_height))
            .w(px(
                (shape.width - left - (31. * (1. - t) + end_inset * t)).max(0.)
            ))
            .justify_between()
            .gap(px(5.))
            .child(
                bold(value.to_owned(), 12.5 + t * 0.5, p.ink)
                    .min_w_0()
                    .truncate(),
            )
            .when(!hint.is_empty() && hint_alpha > 0., |d| {
                d.child(
                    text(hint, 12., p.muted)
                        .whitespace_nowrap()
                        .flex_shrink_0()
                        .opacity(hint_alpha),
                )
            })
    }

    fn value(&self) -> (&str, &'static str) {
        self.choices
            .iter()
            .find(|c| c.selected)
            .map_or(("", ""), |c| (c.label.as_str(), c.hint))
    }

    // Keep space for the selected name when both columns won't fit into
    // a compact button. Don't let a long hint displace the selected name.
    fn inline_hint(&self) -> bool {
        let (name, hint) = self.value();
        !hint.is_empty() && shape::text_width(name, hint) <= 180.
    }

    fn face(&self, p: Palette, disabled: bool, hide_value: bool) -> Div {
        if let Some(glyph) = self.command_icon.filter(|_| self.kind == Style::Commands) {
            return row().size(px(30.)).justify_center().child(icon(
                glyph,
                17.,
                if disabled { p.faint } else { p.ink },
            ));
        }
        if self.kind == Style::Appearance {
            return row()
                .size(px(30.))
                .justify_center()
                .child(icon(Glyph::Palette, 16., p.ink));
        }
        let field = self.carries_value();
        let (name, hint) = self.value();
        row()
            .h(px(31.))
            .px(px(if disabled { 11. } else { 12. }))
            .gap(px(6.))
            .max_w(px(265.))
            .whitespace_nowrap()
            .child(
                text(
                    self.caption.clone(),
                    12.5,
                    if field { p.muted } else { p.ink },
                )
                .flex_shrink_0(),
            )
            .when(field, |d| {
                d.child(
                    bold(name.to_owned(), 12.5, p.ink)
                        .truncate()
                        .when(hide_value, |d| d.opacity(0.)),
                )
            })
            .when(field && self.inline_hint(), |d| {
                d.child(
                    text(hint, 12., p.muted)
                        .flex_shrink_0()
                        .when(hide_value, |h| h.opacity(0.)),
                )
            })
            .when(!disabled, |d| {
                d.child(icon(
                    if self.kind == Style::Commands {
                        Glyph::ChevronDown
                    } else {
                        Glyph::ChevronsUpDown
                    },
                    13.,
                    p.muted,
                ))
            })
    }
}

impl<A: Clone + 'static> RenderOnce for Button<A> {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::get(cx);
        let state = w.use_keyed_state(self.id.clone(), cx, State::new);
        let (open, layer) = state.update(cx, |s, cx| {
            if s.opened.is_some_and(|at| at != self.scroll.offset()) {
                // The document itself scrolled. Don't attach to a different row.
                s.close(cx);
                s.motion = Default::default();
            } else if s.opened.is_some() && !s.focus.is_focused(w) {
                s.close(cx);
            }
            let mut frame = s.motion.draw(w, cx);
            let plan = |s: &State| {
                Plan::fit(
                    s.placement.trigger.get(),
                    w.viewport_size().height.into(),
                    self.choices.len(),
                    s.pivot,
                    self.top_inset,
                    p.glass,
                    w.pixel_snap(px(ROW)).into(),
                )
            };
            if s.confirmed && s.opened.is_some() && frame.is_none_or(|f| f.height <= 0.) {
                s.expand(plan(s));
                frame = s.motion.draw(w, cx);
            }
            let layer = frame.map(|frame| {
                if !s.confirmed {
                    let plan = plan(s);
                    if plan.rows != s.plan.rows || plan.row_height != s.plan.row_height {
                        s.scroll.scroll_to_item(s.active);
                    }
                    s.plan = plan;
                }
                Layer {
                    frame,
                    pressure: s.press.level(s.dragged_from.is_some(), w, cx),
                    scroll_y: w
                        .pixel_snap(px(s
                            .plan
                            .scroll_y(s.scroll.offset().y.into(), self.choices.len())))
                        .into(),
                    marker_y: s.marker.follow(s.active as f32 * s.plan.row_height, w, cx),
                    intensity: s.highlight.level(s.marked, w, cx),
                }
            });
            (s.opened.is_some(), layer)
        });
        let s = state.read(cx);
        let focus = s.focus.clone();
        let placement = s.placement.clone();
        let value_x = s.value_x.clone();
        let (name, hint) = self.value();
        let selected = if hint.is_empty() {
            name.to_owned()
        } else {
            format!("{name}  {hint}")
        };
        let disabled = (self.kind != Style::Commands && self.choices.len() < 2)
            || !self.choices.iter().any(|c| c.action.is_some());
        let menu = Menu {
            state: state.clone(),
            scroll: self.scroll.clone(),
            choices: self.choices.clone(),
            top_inset: self.top_inset,
            change: self.change.clone(),
            opening: self.opening.clone(),
        };
        let toggle = menu.clone();
        let press = menu.clone();
        let release = menu.clone();
        let replaced = p.glass && layer.is_some();
        let focused = w.last_input_was_keyboard() && focus.is_focused(w);
        // Keep the focus target and its intrinsic layout mounted. The deferred
        // surface owns every visible pixel from the first frame to the last.
        let trigger = row()
            .id("trigger")
            .relative()
            .flex_shrink_0()
            .rounded(p.radius(5., 16.))
            .when(
                self.kind == Style::Commands && self.command_icon.is_some() && !open,
                |d| {
                    let label = self.caption.clone();
                    d.tooltip(move |w, cx| Tooltip::new(label.clone()).build(w, cx))
                },
            )
            .when(self.kind == Style::Appearance && !open, |d| {
                d.tooltip(|w, cx| Tooltip::new(Labels::get(cx).appearance).build(w, cx))
            })
            .when(!disabled && !replaced, |d| {
                d.cursor_pointer()
                    .when(p.glass, |d| {
                        d.when(self.kind == Style::Appearance, |el| {
                            el.with_feedback(p.feedback())
                        })
                        .when(self.kind != Style::Appearance, |el| {
                            el.shadow(lens::shadow(p, Frame::default()))
                                .child(lens::surface(p, Frame::default(), 0.))
                        })
                        .on_mouse_move(|_, w, _| w.refresh())
                        .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                            press.grab(e.position, w, cx);
                            cx.stop_propagation();
                        })
                        .on_mouse_up(MouseButton::Left, move |e, w, cx| {
                            release.release(e.position, w, cx)
                        })
                    })
                    .when(!p.glass, |d| {
                        d.bg(if open {
                            tint(p.blue, if p.dark { 42 } else { 24 })
                        } else {
                            p.control()
                        })
                        .with_feedback(p.feedback())
                    })
                    .when(focused || !p.glass, |d| {
                        d.child(
                            div()
                                .absolute()
                                .inset_0()
                                .rounded(p.radius(5., 16.))
                                .border_1()
                                .border_color(if open || focused {
                                    tint(p.blue, 132)
                                } else {
                                    p.stroke()
                                }),
                        )
                    })
                    .on_click(move |e, w, cx| {
                        if !p.glass || !matches!(e, ClickEvent::Mouse(_)) {
                            toggle.set_open(!open, w, cx);
                        }
                        cx.stop_propagation();
                    })
            })
            .child(
                self.face(p, disabled, false)
                    .on_children_prepainted(move |bounds, _, _| {
                        if let Some(caption) = bounds.first() {
                            value_x.set(caption.size.width + px(18.));
                        }
                    })
                    .when(replaced, |d| d.opacity(0.)),
            );
        #[cfg(feature = "capture")]
        let kind = self.probe.clone().unwrap_or_else(|| {
            match self.kind {
                Style::Start => "picker",
                Style::End => "picker-end",
                Style::Caption => "picker-caption",
                Style::Appearance => "picker-appearance",
                Style::Commands => return self.id.clone(),
            }
            .into()
        });
        let trigger = div()
            .child(trigger)
            .on_children_prepainted(move |bounds, _, _cx| {
                placement.trigger.set(bounds[0]);
                #[cfg(feature = "capture")]
                crate::capture::record(&kind, &bounds, _cx);
            });
        let mut popup = Popup::new("popup", trigger).flex_shrink_0();
        if let Some(layer) = layer {
            let (corner, offset, content) = menu.popup(&self, p, w, cx, layer);
            let placement = s.placement.clone();
            popup = popup
                .anchor(corner)
                .offset(offset)
                .on_position(move |position, _| {
                    placement.resolved.set(Some(position.bounds.origin));
                })
                .content(content);
        }
        let toggle = menu.clone();
        let confirm = menu.clone();
        let select = Select::new(self.id)
            .open(open)
            .focus_handle(&focus)
            .disabled(disabled)
            .accessibility_label(self.caption)
            .accessibility_value(selected)
            .on_open_change(move |open, w, cx| toggle.set_open(open, w, cx))
            .on_confirm(move |w, cx| confirm.choose(confirm.state.read(cx).active, w, cx))
            .child(popup);
        let prev = menu.clone();
        let next = menu.clone();
        div()
            .flex_shrink_0()
            .on_action(move |_: &SelectUp, _, cx| {
                if open {
                    prev.step(false, false, cx)
                }
            })
            .on_action(move |_: &SelectDown, _, cx| {
                if open {
                    next.step(true, false, cx)
                }
            })
            .on_key_down(move |e, w, cx| {
                if open {
                    match e.keystroke.key.as_str() {
                        "home" | "end" => menu.step(e.keystroke.key == "home", true, cx),
                        "tab" => menu.set_open(false, w, cx),
                        _ => {}
                    }
                }
            })
            .child(select)
    }
}

#[cfg(test)]
mod baseline_tests {
    use super::{baseline_adjustment, fitted_offset, point, px};

    #[test]
    fn right_edge_keeps_the_fitted_margin_in_a_scrolled_parent() {
        // A 930 × 650 window at 175% is 1628 × 1138 device pixels.
        // The rounded displacement used to leave a 13 px right inset.
        let scale = 1.75;
        let device = |v: f32| px(v / scale);
        let width = device(367.);
        let fitted = point(device(1628. - 14.) - width, device(388.));
        let observed = point(device(1248.), device(387.));
        for scroll in [0., 131., -81.] {
            let parent = point(device(75.), device(scroll));
            let offset = fitted_offset(observed - parent, observed, fitted);
            let origin = parent + offset;
            assert!((origin.y - fitted.y).abs() < px(0.001));
            assert!((device(1628.) - origin.x - width - device(14.)).abs() < px(0.001));
            assert_eq!(fitted_offset(offset, fitted, fitted), offset);
        }
    }

    #[test]
    fn correct_the_observed_origin_at_half_pixels_but_respect_window_edges() {
        let scale = 1.5;
        let trigger = px(151. / scale);
        for (frame, source) in [(145., 6.), (145., 7.), (146., 6.), (144., 6.)] {
            let frame = px(frame / scale);
            let source = px(source / scale);
            let delta = baseline_adjustment(trigger, frame, source, scale);
            assert!((trigger - (frame + source + delta)).abs() < px(0.001));
        }
        assert_eq!(baseline_adjustment(trigger, px(0.), px(6.), scale), px(0.));
    }
}
