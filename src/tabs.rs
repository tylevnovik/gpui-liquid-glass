//! One measured thumb per selection group. The lens bends the track below
//! the labels so even small glyphs and chart keys stay sharp while dragging.
pub(crate) mod scrubber;
mod slider;
pub use slider::Slider;
mod grip;
use grip::Grip;

use crate::{
    components::*,
    motion::{
        Slide,
        liquid::{Liquid, Surface, Target},
    },
    surfaces::metrics::SEGMENT_INSET,
};
use gpui_kit as gpui;
use gpui_kit::base::A11yDisabledExt;
use gpui_kit::{prelude::*, *};
use std::rc::Rc;

pub type Choose = Rc<dyn Fn(&(), &mut Window, &mut App)>;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Slot {
    start: f32,
    length: f32,
}

#[derive(Default)]
struct Track {
    rail: Bounds<Pixels>,
    resting_cell: Option<Bounds<Pixels>>,
    cross: Slot,
    slots: Vec<Option<Slot>>,
    held: Option<f32>,
    grab: f32,
    hover: Option<usize>,
    last_hover: Option<Slot>,
    hover_alpha: Slide,
    motion: Liquid,
    pending: Option<usize>,
}

impl Track {
    // Leave section headings inert, but make the small space between tabs
    // forgiving. Pointer travel is continuous, independent of hit targets.
    fn index(&self, at: f32) -> Option<usize> {
        // Like GPUI's Bounds::contains, assign a shared edge to the cell
        // beginning there. Only use the nearest-cell rule in a gap.
        if let Some(i) = self
            .slots
            .iter()
            .rposition(|slot| slot.is_some_and(|s| at >= s.start && at < s.start + s.length))
        {
            return Some(i);
        }
        let (index, distance) = self
            .slots
            .iter()
            .enumerate()
            .filter_map(|(i, s)| {
                let s = (*s)?;
                let distance = (at - (s.start + s.length * 0.5)).abs() - s.length * 0.5;
                Some((i, distance))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))?;
        (distance <= 4.).then_some(index)
    }

    fn destination(&self, active: usize) -> Option<Slot> {
        let selected = self.slots.get(active).copied().flatten()?;
        let Some(at) = self.held else {
            return Some(selected);
        };
        let first = self.slots.iter().flatten().next()?;
        let last = self.slots.iter().flatten().next_back()?;
        let target = self
            .index(at)
            .and_then(|i| self.slots[i])
            .unwrap_or(selected);
        // Preserve the contact point on pointer-down. Let it slide towards
        // the centre when crossing into an adjacent, possibly narrower tab.
        let start = (at - target.length * 0.5 - self.grab).clamp(
            first.start,
            (last.start + last.length - target.length).max(first.start),
        );
        Some(Slot {
            start,
            length: target.length,
        })
    }

    fn begin(&mut self, at: f32) -> bool {
        let Some(slot) = self.index(at).and_then(|i| self.slots[i]) else {
            return false;
        };
        self.grab = at - slot.start - slot.length * 0.5;
        self.held = Some(at);
        self.hover = None;
        self.motion.press();
        true
    }

    fn follow(&mut self, position: Point<Pixels>, vertical: bool, cx: &mut Context<Self>) {
        if let Some(previous) = self.held {
            let at = axis(position - self.rail.origin, vertical);
            self.grab *= (-(at - previous).abs() / 23.).exp();
            self.held = Some(at);
            cx.notify();
        }
    }

    fn cancel(&mut self, cx: &mut Context<Self>) {
        let hovering = self.hover.take().is_some();
        if self.held.take().is_some() || hovering {
            cx.notify();
        }
    }
}

enum Item {
    Heading(AnyElement),
    Tab(Box<Stateful<Div>>),
}

#[derive(gpui::IntoElement)]
pub struct Tabs {
    disabled: bool,
    passive: bool,
    id: &'static str,
    group: Div,
    items: Vec<Item>,
    commands: Vec<Option<Choose>>,
    active: Option<usize>,
    vertical: bool,
    surface: Selection,
    reveal: Option<ScrollHandle>,
    waiting: bool,
}

#[derive(Clone, Copy)]
enum Selection {
    Segment,
    Tinted,
    Card(u32),
}

impl Tabs {
    pub fn new(id: &'static str, group: Div) -> Self {
        Self {
            id,
            disabled: false,
            passive: false,
            group: group.relative().flex_shrink_0(),
            items: vec![],
            commands: vec![],
            active: None,
            vertical: false,
            surface: Selection::Segment,
            reveal: None,
            waiting: false,
        }
    }

    /// Build a segmented control with an application-owned selection.
    /// The outer row lets the rail hug its contents even inside a column.
    pub fn labels<L: Into<SharedString>, C: 'static>(
        id: &'static str,
        p: Palette,
        items: impl IntoIterator<Item = (L, bool, C)>,
        waiting: bool,
        choose: impl Fn(&C, &mut Window, &mut App) + 'static,
    ) -> Div {
        row()
            .flex_shrink_0()
            .child(Self::segments(id, p, items, waiting, choose))
    }

    /// Text segments with optional whole-control disabling. The waiting flag
    /// keeps a selection visible while the host adopts a pending value.
    pub fn segments<L: Into<SharedString>, C: 'static>(
        id: &'static str,
        p: Palette,
        items: impl IntoIterator<Item = (L, bool, C)>,
        waiting: bool,
        choose: impl Fn(&C, &mut Window, &mut App) + 'static,
    ) -> Self {
        let mut group = Self::new(
            id,
            row()
                .p(px(SEGMENT_INSET))
                .rounded(p.radius(6. + SEGMENT_INSET, 14. + SEGMENT_INSET))
                .bg(p.shade(if p.dark { 22 } else { 16 })),
        );
        group.waiting = waiting;
        let choose = Rc::new(choose);
        for (i, (label, on, cmd)) in items.into_iter().enumerate() {
            let label = label.into();
            let apply = choose.clone();
            group.item(
                on,
                row()
                    .id(("segment", i))
                    .aria_label(label.clone())
                    .h(px(28.))
                    .min_w(px(44.))
                    .px(px(11.))
                    .flex_shrink_0()
                    .justify_center()
                    .child(
                        text(label, 12.5, if on { p.ink } else { p.muted })
                            .font_weight(FontWeight::MEDIUM)
                            .whitespace_nowrap(),
                    ),
                move |_, w, cx| apply(&cmd, w, cx),
            );
        }
        // An intrinsic grid shares the widest label's width across the row.
        // No font estimates or second measurement pass are needed.
        if let Ok(n @ 1..) = u16::try_from(group.items.len()) {
            group.group = group.group.grid().grid_cols(n);
        }
        group
    }

    /// Use the toolbar's material as the track. One surrounding rim is enough.
    pub fn in_toolbar(mut self) -> Self {
        self.group = self.group.p(px(2.)).bg(rgba(0));
        self
    }

    /// Ignore pointer, keyboard and accessibility activation. The active item
    /// still supplies the resting lens position.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// During a crossfade leave the outgoing rail visible without keeping a
    /// second pointer or keyboard target underneath its replacement.
    pub(crate) fn passive(mut self, passive: bool) -> Self {
        self.passive = passive;
        self
    }

    /// A full-width segmented control with equally sized icon and label tabs.
    /// Narrow cells truncate the visible text but retain its accessible name.
    /// Uses the same gesture, keyboard and pending-selection logic as [Self::labels].
    pub fn icon_labels<L: Into<SharedString>, C: 'static>(
        id: &'static str,
        p: Palette,
        items: impl IntoIterator<Item = (gpui::assets::IconName, L, bool, C)>,
        waiting: bool,
        choose: impl Fn(&C, &mut Window, &mut App) + 'static,
    ) -> Self {
        let mut group = Self::new(
            id,
            row()
                .w_full()
                .p(px(SEGMENT_INSET))
                .rounded(p.radius(6. + SEGMENT_INSET, 17.5 + SEGMENT_INSET))
                .bg(p.shade(if p.dark { 26 } else { 16 })),
        );
        group.waiting = waiting;
        let choose = Rc::new(choose);
        for (index, (glyph, label, selected, command)) in items.into_iter().enumerate() {
            let label = label.into();
            let apply = choose.clone();
            group.item(
                selected,
                row()
                    .id(("segment", index))
                    .aria_label(label.clone())
                    .flex_1()
                    .min_w_0()
                    .h(px(35.))
                    .px(px(6.))
                    .gap(px(7.))
                    .justify_center()
                    .child(icon(glyph, 16., if selected { p.blue } else { p.muted }))
                    .child(
                        text(label, 13.5, if selected { p.ink } else { p.muted })
                            .font_weight(FontWeight::MEDIUM)
                            .truncate(),
                    ),
                move |_, w, cx| apply(&command, w, cx),
            );
        }
        group
    }

    pub fn tinted(mut self) -> Self {
        self.surface = Selection::Tinted;
        self
    }

    pub fn cards(mut self, tint: u32) -> Self {
        self.surface = Selection::Card(tint);
        self
    }

    /// A two-line selection is still a single continuous track. The extra
    /// line never gets an independent hit target or selection indicator.
    pub fn strip(id: &'static str, p: Palette, waiting: bool) -> Self {
        let rail = row()
            .w_full()
            .p(px(SEGMENT_INSET))
            .rounded(p.radius(6. + SEGMENT_INSET, 100.))
            .bg(p.shade(if p.dark { 16 } else { 11 }));
        let mut group = Self::new(id, rail).tinted();
        group.waiting = waiting;
        group
    }

    /// Reveal offscreen entries while navigating a long sidebar by keyboard.
    /// A wheel gesture alone never forces the current selection back into view.
    pub fn reveal_in(mut self, scroll: &ScrollHandle) -> Self {
        self.reveal = Some(scroll.clone());
        self
    }

    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self.tinted()
    }

    pub fn heading(&mut self, body: Div) {
        self.items.push(Item::Heading(body.into_any_element()));
        self.commands.push(None);
    }

    pub fn item(
        &mut self,
        selected: bool,
        body: Stateful<Div>,
        choose: impl Fn(&(), &mut Window, &mut App) + 'static,
    ) {
        if selected {
            self.active = Some(self.items.len());
        }
        self.commands.push(Some(Rc::new(choose)));
        self.items.push(Item::Tab(Box::new(
            body.role(Role::Tab).aria_selected(selected),
        )));
    }
}

fn axis(position: Point<Pixels>, vertical: bool) -> f32 {
    if vertical { position.y } else { position.x }.into()
}

// Use the window's input coordinates in logical pixels. The optical surface
// moves under the pointer, so a fixed light at the thumb centre would slide.
fn contact(delta: Point<Pixels>, width: f32, height: f32) -> [f32; 2] {
    [
        (0.5 + f32::from(delta.x) / width.max(1.)).clamp(0., 1.),
        (0.5 + f32::from(delta.y) / height.max(1.)).clamp(0., 1.),
    ]
}

/// Keep the track and text in their original stacking order. The shader gets
/// the time-dependent surface separately from the pointer's local light.
pub fn lens(p: Palette, body: Surface, vertical: bool) -> impl IntoElement {
    moving_lens(p, body, vertical, false)
}

fn moving_lens(p: Palette, body: Surface, vertical: bool, card: bool) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, w, _cx| {
            #[cfg(feature = "capture")]
            if _cx.has_global::<crate::capture::Preview>() {
                _cx.global_mut::<crate::capture::Preview>().lens = Some((bounds, body));
            }
            let touch = contact(
                w.mouse_position() - bounds.center(),
                bounds.size.width.into(),
                bounds.size.height.into(),
            );
            let color = p.lit(Glass::Lift, touch, p.segment());
            // A five-pixel margin lets the surface bend beyond the box. The
            // neutral shape still exactly fits the measured control bounds.
            let shape = Hsla {
                h: 0.5 + 0.5 * body.wave,
                // Use two disjoint ranges to distinguish a rounded card
                // from a capsule, including on GPUI's square inner strips.
                s: (if card { 0.75 } else { 0.25 }) + 0.24 * (body.sideways / 5.).clamp(-1., 1.),
                l: (if vertical { 0.75 } else { 0.25 }) + 0.24 * body.pulse,
                a: 1.,
            };
            w.paint_quad(
                fill(bounds.dilate(px(5.)), color)
                    .corner_radii(if card {
                        px(17.)
                    } else {
                        bounds.size.width.min(bounds.size.height) * 0.5
                    })
                    .border_color(shape),
            );
        },
    )
    .absolute()
    .inset_0()
}

// Absorb large impulses at the rail ends without an abrupt clamp.
fn resist(x: f32, min: f32, max: f32, limit: f32) -> f32 {
    let edge = x.clamp(min, max.max(min));
    let extra = x - edge;
    edge + extra / (1. + extra.abs() / limit)
}

// Only the control being dragged listens across the window. Keep the real
// hitbox as the commit boundary, even when the lens is larger than the rail.
fn drag_events(
    track: impl Fn(Option<Point<Pixels>>, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |_, _, w, _| {
            let track = Rc::new(track);
            let leave = track.clone();
            w.on_mouse_event(move |e: &MouseMoveEvent, phase, w, cx| {
                if phase == DispatchPhase::Capture {
                    track(
                        (e.pressed_button == Some(MouseButton::Left)).then_some(e.position),
                        w,
                        cx,
                    );
                }
            });
            w.on_mouse_event(move |_: &MouseExitEvent, phase, w, cx| {
                if phase == DispatchPhase::Capture {
                    leave(None, w, cx);
                }
            });
        },
    )
    .absolute()
    .inset_0()
}

impl RenderOnce for Tabs {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::get(cx);
        let vertical = self.vertical;
        let card = matches!(self.surface, Selection::Card(_));
        let radius = p.radius(6., if card { 17. } else { 100. });
        let state = w.use_keyed_state(self.id, cx, |w, cx: &mut Context<Track>| {
            cx.observe_window_activation(w, |t, w, cx| {
                if !w.is_window_active() {
                    t.cancel(cx);
                }
            })
            .detach();
            Track::default()
        });
        let disabled = self.disabled || self.passive;
        let (hover, frame, cross, resting) = state.update(cx, |t, cx| {
            if disabled {
                t.hover = None;
                t.cancel(cx);
            }
            if disabled || !self.waiting {
                t.pending = None;
            }
            let slot = t
                .hover
                .filter(|i| self.active != Some(*i))
                .and_then(|i| t.slots.get(i).copied().flatten());
            if slot.is_some() {
                t.last_hover = slot;
            }
            let alpha = t.hover_alpha.level(slot.is_some(), w, cx);
            let hover = t.last_hover.map(|h| (h, alpha));
            let held = t.held.is_some();
            let target = t
                .pending
                .or(self.active)
                .or_else(|| t.held.and_then(|at| t.index(at)))
                .and_then(|i| t.destination(i));
            let frame = target.map(|target| {
                let cross = axis(w.mouse_position() - t.rail.center(), !vertical);
                let end = axis(point(t.rail.size.width, t.rail.size.height), vertical);
                let pull = t.held.map_or(0., |at| at - at.clamp(0., end));
                let sideways = if held {
                    (cross * 0.24).clamp(-4., 4.)
                } else {
                    0.
                };
                let motion = t.motion.frame(
                    Target {
                        center: target.start + 0.5 * target.length + pull.clamp(-18., 18.),
                        length: target.length,
                        sideways,
                        held,
                    },
                    w,
                    cx,
                );
                (motion, t.rail)
            });
            let resting = if !held && (frame.is_none() || t.motion.resting()) {
                t.pending.or(self.active)
            } else {
                None
            };
            (hover, frame, t.cross, resting)
        });
        let mut thumb = div().absolute();
        let mut raised = div().absolute();
        let mut base = div().absolute().inset_0();
        let place = |d: Div, slot: Slot, depth: f32, shift: f32| {
            // Use the same snapped cell for hit testing, hover, fill and lens.
            // A tall bar and a compact segment need different cross margins.
            let start = px(cross.start - depth + shift);
            let span = px(cross.length + 2. * depth);
            let pos = px(slot.start);
            let size = px(slot.length);
            if vertical {
                d.top(pos).h(size).left(start).w(span)
            } else {
                d.left(pos).w(size).top(start).h(span)
            }
        };
        if let Some((slot, alpha)) = hover
            && alpha > 0.001
        {
            base = base.child(
                place(div().absolute(), slot, 0., 0.)
                    .rounded(radius)
                    .bg(p.shade(14))
                    .opacity(alpha),
            );
        }
        if resting.is_some() || frame.is_some() {
            let fill = match self.surface {
                Selection::Segment => p.segment(),
                Selection::Tinted => tint(p.blue, if p.dark { 50 } else { 27 }),
                Selection::Card(color) => tint(color, if p.dark { 39 } else { 23 }),
            };
            let mut style = StyleRefinement::default().rounded(radius).bg(fill);
            if matches!(self.surface, Selection::Segment) {
                style = style.border_1().border_color(p.stroke()).shadow(vec![
                    BoxShadow::new(px(0.), px(1.), tint(0x101020, 35).into()).blur_radius(px(3.)),
                ]);
            }
            if resting.is_some() {
                // Paint from the measured cell in this frame. Waiting for a
                // second layout leaves the first frame empty and makes the
                // selection chase the rail when its size changes.
                let track = state.clone();
                let style = gpui::Style::default().refined(style);
                thumb = thumb.inset_0().child(
                    canvas(
                        |_, _, _| (),
                        move |_, _, w, cx| {
                            if let Some(cell) = track.read(cx).resting_cell {
                                style.paint(cell, w, cx, |_, _| {});
                            }
                        },
                    )
                    .absolute()
                    .inset_0(),
                );
            } else {
                thumb.style().refine(&style);
            }
        }
        if let Some((body, rail)) = frame
            && resting.is_none()
        {
            let clear = if p.glass { body.glass } else { 0. };
            let lift = body.lift * if p.glass { 1. } else { 0.18 };
            let along = axis(point(rail.size.width, rail.size.height), vertical);
            let across = cross.length;
            let swell = if vertical { 10. } else { 14. };
            let length = body.length
                + lift * swell
                + body.strain * body.length.min(86.) * if vertical { 0.85 } else { 1. };
            let width = (across + lift * if vertical { 8. } else { 18. })
                / (1. + body.strain * if vertical { 0.21 } else { 0.79 });
            let depth = (width - across) * 0.5;
            let shift = body.sideways * if vertical { 0.55 } else { 1. };
            let center = resist(
                body.center,
                body.length * 0.5,
                along - body.length * 0.5,
                7.,
            );
            let slot = Slot {
                start: center - length * 0.5,
                length,
            };
            // Keep fill and lens together during the transition.
            thumb = place(thumb, slot, depth, shift)
                .opacity(1. - if p.glass { clear } else { body.glass * 0.24 });
            if clear > 0.001 {
                if !vertical {
                    base = base.rounded(if card { px(21.) } else { px(100.) }).bg(tint(
                        p.blue,
                        if p.dark { 20 } else { 10 },
                    )
                    .opacity(clear));
                }
                raised = place(raised, slot, depth, shift)
                    .rounded(radius)
                    .shadow(vec![
                        BoxShadow::new(
                            px(if vertical { 0. } else { -body.wave * 2. }),
                            px(2. + 3. * lift),
                            tint(0x09142e, if p.dark { 50 } else { 23 }).into(),
                        )
                        .blur_radius(px(6. + 3. * lift)),
                    ])
                    .child(moving_lens(p, body, vertical, card))
                    .opacity(clear);
            }
        }
        let commands = Rc::new(self.commands);
        let faces = commands.clone();
        let items = self
            .items
            .into_iter()
            .zip(faces.iter())
            .map(|(item, command)| match item {
                Item::Heading(body) => body,
                Item::Tab(body) => {
                    let choose = command.clone().expect("Tab has an action");
                    (*body)
                        .when(!disabled, |d| {
                            d.cursor_pointer().on_click(move |ev, w, cx| {
                                // Mouse selection commits once on release, even across slots.
                                if !matches!(ev, ClickEvent::Mouse(_)) {
                                    choose(&(), w, cx)
                                }
                            })
                        })
                        .a11y_disabled(disabled)
                        .into_any_element()
                }
            });
        let keys = commands.clone();
        let active = self.active;
        let key_state = state.clone();
        let enabled: Vec<_> = commands.iter().map(Option::is_some).collect();
        let geometry = state.clone();
        let release = state.clone();
        let captured = state.read(cx).held.is_some();
        self.group
            .on_children_prepainted(move |bounds, w, cx| {
                // Use actual laid out cells. Badge widths, fractional DPI and
                // optional headings must never change the release target.
                let origin = axis(bounds[0].origin, vertical);
                let cells = &bounds[3..3 + enabled.len()];
                let cell = resting.and_then(|i| cells.get(i).copied());
                #[cfg(feature = "capture")]
                {
                    crate::capture::record(self.id, cells, cx);
                    let planes = [bounds[0], cell.unwrap_or(bounds[1]), bounds[2]];
                    crate::capture::record(&format!("{}-planes", self.id), &planes, cx);
                }
                geometry.update(cx, |t, cx| {
                    t.rail = bounds[0];
                    t.resting_cell = cell;
                    let cross = cells
                        .iter()
                        .zip(&enabled)
                        .find(|(_, active)| **active)
                        .map(|(b, _)| Slot {
                            start: axis(b.origin - t.rail.origin, !vertical),
                            length: axis(point(b.size.width, b.size.height), !vertical),
                        })
                        .unwrap_or_default();
                    let slots = cells
                        .iter()
                        .zip(&enabled)
                        .map(|(b, &enabled)| {
                            enabled.then_some(Slot {
                                start: axis(b.origin, vertical) - origin,
                                length: if vertical {
                                    b.size.height
                                } else {
                                    b.size.width
                                }
                                .into(),
                            })
                        })
                        .collect::<Vec<_>>();
                    if slots != t.slots || cross != t.cross {
                        t.cross = cross;
                        t.slots = slots;
                        if let Some(slot) = resting.and_then(|i| t.slots.get(i).copied().flatten())
                        {
                            // Seed the next gesture at the measured position,
                            // even when a press follows the very first frame.
                            t.motion = Liquid::default();
                            t.motion.frame(
                                Target {
                                    center: slot.start + slot.length * 0.5,
                                    length: slot.length,
                                    sideways: 0.,
                                    held: false,
                                },
                                w,
                                cx,
                            );
                        } else {
                            w.request_animation_frame();
                        }
                    }
                });
            })
            .id(self.id)
            .role(Role::TabList)
            .when(self.disabled, |d| d.opacity(0.48))
            .when(!disabled, |d| {
                d.focusable()
                    .tab_stop(true)
                    .focus_visible(|s| s.shadow(focus_ring(p.blue)))
                    .on_key_down(move |e, w, cx| {
                        if key_state.read(cx).held.is_some() {
                            if e.keystroke.key == "escape" {
                                key_state.update(cx, |t, cx| t.cancel(cx));
                                cx.stop_propagation();
                            }
                            return;
                        }
                        let key = e.keystroke.key.as_str();
                        let mut items = keys
                            .iter()
                            .enumerate()
                            .filter_map(|(i, c)| c.as_ref().map(|choose| (i, choose)));
                        let next = match key {
                            "home" => items.next(),
                            "end" => items.next_back(),
                            "left" if !vertical => {
                                items.rfind(|(i, _)| active.is_none_or(|a| *i < a))
                            }
                            "up" if vertical => items.rfind(|(i, _)| active.is_none_or(|a| *i < a)),
                            "right" if !vertical => {
                                items.find(|(i, _)| active.is_none_or(|a| *i > a))
                            }
                            "down" if vertical => {
                                items.find(|(i, _)| active.is_none_or(|a| *i > a))
                            }
                            "enter" | "space" if active.is_none() => items.next(),
                            _ => return,
                        };
                        w.prevent_default();
                        cx.stop_propagation();
                        if let Some((i, choose)) = next
                            && active != Some(i)
                        {
                            key_state.update(cx, |t, cx| {
                                if let (Some(scroll), Some(Some(slot))) =
                                    (&self.reveal, t.slots.get(i))
                                {
                                    let viewport = scroll.bounds();
                                    let start = if vertical {
                                        t.rail.top()
                                    } else {
                                        t.rail.left()
                                    } + px(slot.start);
                                    let end = start + px(slot.length);
                                    let (a, b) = if vertical {
                                        (viewport.top(), viewport.bottom())
                                    } else {
                                        (viewport.left(), viewport.right())
                                    };
                                    let shift = (a - start).max(px(0.)) + (b - end).min(px(0.));
                                    let mut offset = scroll.offset();
                                    if vertical {
                                        offset.y += shift
                                    } else {
                                        offset.x += shift
                                    }
                                    scroll.set_offset(offset);
                                }
                                t.pending = Some(i);
                                t.motion.press();
                                cx.notify();
                            });
                            choose(&(), w, cx);
                        }
                    })
                    .on_hover(w.listener_for(&state, |t, over: &bool, _, cx| {
                        if !over && t.hover.take().is_some() {
                            cx.notify();
                        }
                    }))
                    .on_mouse_down(
                        MouseButton::Left,
                        w.listener_for(&state, move |t, e: &MouseDownEvent, _, cx| {
                            let at = axis(e.position - t.rail.origin, vertical);
                            if t.begin(at) {
                                cx.notify();
                            }
                        }),
                    )
                    .on_mouse_move(w.listener_for(&state, move |t, e: &MouseMoveEvent, _, cx| {
                        let at = axis(e.position - t.rail.origin, vertical);
                        if t.held.is_none() {
                            let next = t.index(at);
                            if t.hover != next {
                                t.hover = next;
                                cx.notify();
                            }
                        } else if !captured && e.pressed_button == Some(MouseButton::Left) {
                            // A move may arrive before the first repaint after down.
                            t.follow(e.position, vertical, cx);
                        }
                    }))
                    .on_mouse_up(MouseButton::Left, move |ev, w, cx| {
                        let ix = release.update(cx, |t, cx| {
                            t.held?;
                            t.follow(ev.position, vertical, cx);
                            let at = axis(ev.position - t.rail.origin, vertical);
                            t.pending = t.index(at);
                            if let Some(slot) = t.pending.and_then(|i| t.destination(i)) {
                                t.motion.release(slot.start + slot.length * 0.5);
                            }
                            t.cancel(cx);
                            t.pending
                        });
                        if let Some(i) = ix
                            && let Some(Some(choose)) = commands.get(i)
                        {
                            cx.stop_propagation();
                            choose(&(), w, cx);
                        }
                    })
                    .on_mouse_up_out(
                        MouseButton::Left,
                        w.listener_for(&state, |t, _, _, cx| t.cancel(cx)),
                    )
                    .on_mouse_exit(w.listener_for(&state, |t, _, _, cx| t.cancel(cx)))
            })
            .child(base)
            .child(thumb)
            .child(raised)
            .children(items)
            .when(captured, |d| {
                d.child(drag_events(move |at, _, cx| {
                    state.update(cx, |t, cx| match at {
                        Some(at) => t.follow(at, vertical, cx),
                        None => t.cancel(cx),
                    });
                }))
            })
            .a11y_disabled(disabled)
    }
}

// A slider and switch use the same optical stack and shadow, centred
// on the moving surface. The rail underneath stays completely stationary.
fn knob(
    p: Palette,
    body: Surface,
    clear: f32,
    lift: f32,
    center: Point<Pixels>,
    dimensions: Size<Pixels>,
) -> Div {
    div()
        .absolute()
        .left(center.x - dimensions.width * 0.5)
        .top(center.y + px(body.sideways) - dimensions.height * 0.5)
        .w(dimensions.width)
        .h(dimensions.height)
        .child(
            div()
                .absolute()
                .inset_0()
                .rounded_full()
                .bg(rgb(0xffffff))
                .opacity(1. - clear)
                .shadow(vec![
                    BoxShadow::new(px(0.), px(1.), tint(0x051326, 51).into()).blur_radius(px(3.)),
                ]),
        )
        .when(clear > 0.001, |el| {
            el.child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded_full()
                    .child(lens(p, body, false))
                    .shadow(vec![
                        BoxShadow::new(
                            px(-body.wave),
                            px(1. + 3. * lift),
                            tint(0x071626, 44).into(),
                        )
                        .blur_radius(px(6.)),
                    ])
                    .opacity(clear),
            )
        })
}

/// On switches the rail changes colour below the pressed thumb. A click on
/// the label is equivalent to tapping the thumb. A drag chooses a definite
/// side, so reversing a gesture never toggles by accident.
#[derive(Default)]
struct SwitchState {
    rail: Bounds<Pixels>,
    origin: Option<Pixels>,
    drag: Option<f32>,
    motion: Liquid,
    pending: Option<bool>,
    hover: Slide,
    over: bool,
}

impl SwitchState {
    const PAD: f32 = 15.;
    const TRAVEL: f32 = 16.;

    fn center(value: f32) -> f32 {
        Self::PAD + Self::TRAVEL * value
    }

    fn update_drag(&mut self, x: Pixels) {
        let Some(origin) = self.origin else {
            return;
        };
        // Pressing the text is a click, even with a little pointer drift.
        if origin < self.rail.left() || origin > self.rail.right() {
            return;
        }
        if self.drag.is_some() || (x - origin).abs() > px(3.) {
            self.drag =
                Some((0.5 + f32::from(x - self.rail.center().x) / Self::TRAVEL).clamp(-0.48, 1.48));
        }
    }

    fn cancel(&mut self, cx: &mut Context<Self>) {
        if self.origin.take().is_some() {
            self.drag = None;
            cx.notify();
        }
    }
}

#[derive(gpui::IntoElement)]
pub struct Switch {
    pub id: &'static str,
    pub label: &'static str,
    pub on: bool,
    pub waiting: bool,
    pub change: Choose,
}

#[derive(gpui::IntoElement)]
struct SwitchAccessory(Switch);
impl RenderOnce for SwitchAccessory {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        self.0.build(false, w, cx)
    }
}
impl RenderOnce for Switch {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        self.build(true, w, cx)
    }
}
impl Switch {
    /// Display only the rail next to a separate, visible row title. The
    /// switch still exposes its original label to assistive technology.
    pub fn accessory(self) -> impl IntoElement {
        SwitchAccessory(self)
    }
    fn build(self, show_label: bool, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::get(cx);
        let on = self.on;
        let state = w.use_keyed_state(self.id, cx, |w, cx: &mut Context<SwitchState>| {
            cx.observe_window_activation(w, |s, w, cx| {
                if !w.is_window_active() {
                    s.cancel(cx);
                }
            })
            .detach();
            SwitchState::default()
        });
        let (body, hover) = state.update(cx, |s, cx| {
            if !self.waiting {
                s.pending = None;
            }
            let selected = s.pending.unwrap_or(on);
            let value = s.drag.unwrap_or(if selected { 1. } else { 0. });
            let held = s.origin.is_some();
            let dy = f32::from(w.mouse_position().y - s.rail.center().y);
            let motion = s.motion.frame(
                Target {
                    center: SwitchState::center(value),
                    length: 26.,
                    sideways: if held { (dy * 0.21).clamp(-2., 2.) } else { 0. },
                    held,
                },
                w,
                cx,
            );
            (motion, s.hover.level(s.over, w, cx))
        });
        let clear = if p.glass { body.glass } else { 0. };
        let lift = body.lift * if p.glass { 1. } else { 0.24 };
        let centre = resist(
            body.center,
            SwitchState::center(0.),
            SwitchState::center(1.),
            4.,
        );
        let value = ((centre - SwitchState::PAD) / SwitchState::TRAVEL).clamp(0., 1.);
        // The resting thumb is a short lozenge inset by two pixels on each side.
        let width = (body.length + hover * (1. - clear) + lift * 13.) * (1. + body.strain);
        let height = (16. + hover * (1. - clear) + lift * 11.) / (1. + 0.70 * body.strain);
        let rail = div()
            .relative()
            .w(px(2. * SwitchState::PAD + SwitchState::TRAVEL))
            .h(px(24.))
            .flex_shrink_0()
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(px(2. + 2. * clear))
                    .bottom(px(2. + 2. * clear))
                    .rounded_full()
                    .bg(p.shade(if p.dark { 61 } else { 45 }))
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .rounded_full()
                            .bg(p.action_fill())
                            .opacity(value),
                    ),
            )
            .child(knob(
                p,
                body,
                clear,
                lift,
                point(px(centre), px(12.)),
                size(px(width), px(height)),
            ));
        #[cfg(feature = "capture")]
        let rail = rail.on_children_prepainted(move |b, _, cx| {
            crate::capture::record(&format!("{}-planes", self.id), &b, cx)
        });
        let measured = state.clone();
        let release = state.clone();
        let change = self.change.clone();
        let captured = state.read(cx).origin.is_some();
        row()
            .relative()
            .h(px(32.))
            .gap(px(if show_label { 8. } else { 0. }))
            .cursor_pointer()
            .flex_shrink_0()
            .on_children_prepainted(move |bounds, _, cx| {
                #[cfg(feature = "capture")]
                crate::capture::record(self.id, &bounds[..2], cx);
                measured.update(cx, |s, _| s.rail = bounds[1]);
            })
            .id(self.id)
            .role(Role::Switch)
            .focusable()
            .tab_stop(true)
            .focus_visible(|s| s.rounded(px(16.)).shadow(focus_ring(p.blue)))
            .on_key_down(w.listener_for(&state, |s, e: &KeyDownEvent, _, cx| {
                if s.origin.is_some() && e.keystroke.key == "escape" {
                    s.cancel(cx);
                    cx.stop_propagation();
                }
            }))
            .aria_label(self.label)
            .aria_toggled(if on { Toggled::True } else { Toggled::False })
            .on_hover(w.listener_for(&state, |s, over: &bool, _, cx| {
                s.over = *over;
                cx.notify();
            }))
            .on_mouse_down(
                MouseButton::Left,
                w.listener_for(&state, |s, e: &MouseDownEvent, _, cx| {
                    s.origin = Some(e.position.x);
                    s.drag = None;
                    s.motion.press();
                    cx.notify();
                }),
            )
            .on_mouse_move(w.listener_for(&state, move |s, e: &MouseMoveEvent, _, cx| {
                if !captured && s.origin.is_some() {
                    if e.pressed_button == Some(MouseButton::Left) {
                        s.update_drag(e.position.x);
                        cx.notify();
                    } else {
                        s.cancel(cx);
                    }
                }
            }))
            .on_mouse_up(MouseButton::Left, move |e, w, cx| {
                let commit = release.update(cx, |s, cx| {
                    if s.origin.is_none() {
                        return false;
                    }
                    s.update_drag(e.position.x);
                    if let Some(value) = s.drag {
                        s.motion.release(SwitchState::center(value));
                    }
                    let changed = s.drag.is_none_or(|v| (v >= 0.5) != on);
                    if changed {
                        s.pending = Some(!on);
                    }
                    s.cancel(cx);
                    changed
                });
                if commit {
                    cx.stop_propagation();
                    change(&(), w, cx);
                }
            })
            .on_mouse_up_out(
                MouseButton::Left,
                w.listener_for(&state, |s, _, _, cx| s.cancel(cx)),
            )
            .on_mouse_exit(w.listener_for(&state, |s, _, _, cx| s.cancel(cx)))
            .on_click(move |e, w, cx| {
                if !matches!(e, ClickEvent::Mouse(_)) {
                    (self.change)(&(), w, cx);
                }
            })
            .when_else(
                show_label,
                |d| d.child(text(self.label, 12.5, p.ink).whitespace_nowrap()),
                |d| d.child(div().size_0()),
            )
            .child(rail)
            .when(captured, |d| {
                d.child(drag_events(move |at, _, cx| {
                    state.update(cx, |s, cx| match at {
                        Some(at) if s.origin.is_some() => {
                            s.update_drag(at.x);
                            cx.notify();
                        }
                        _ => s.cancel(cx),
                    });
                }))
            })
    }
}

impl Switch {
    /// Dispatch once on release. The application supplies the next checked state.
    pub fn new(
        id: &'static str,
        label: &'static str,
        on: bool,
        change: impl Fn(&(), &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            label,
            on,
            waiting: false,
            change: Rc::new(change),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Slot, Track};

    #[test]
    fn the_first_pixel_of_a_joined_cell_belongs_to_that_cell() {
        let track = Track {
            slots: vec![
                Some(Slot {
                    start: 4.,
                    length: 72.,
                }),
                Some(Slot {
                    start: 76.,
                    length: 72.,
                }),
            ],
            ..Default::default()
        };
        assert_eq!(track.index(75.5), Some(0));
        assert_eq!(track.index(76.), Some(1));
    }

    #[test]
    fn dragging_crosses_gaps_keeps_labels_fixed_and_stops_at_the_ends() {
        let mut t = Track {
            slots: vec![
                Some(Slot {
                    start: 3.,
                    length: 72.,
                }),
                Some(Slot {
                    start: 79.,
                    length: 104.,
                }),
                None,
                Some(Slot {
                    start: 218.,
                    length: 70.,
                }),
            ],
            ..Default::default()
        };
        assert_eq!(t.index(3.), Some(0));
        assert_eq!(t.index(78.), Some(1));
        assert_eq!(t.index(201.), None);
        assert_eq!(t.index(289.), Some(3));
        assert_eq!(t.index(310.), None);
        t.held = Some(115.);
        assert_eq!(
            t.destination(0),
            Some(Slot {
                start: 63.,
                length: 104.
            })
        );
        t.held = Some(1.);
        assert_eq!(t.destination(1).unwrap().start, 3.);
        t.held = Some(500.);
        assert_eq!(t.destination(3).unwrap().start, 218.);
        t.held = None;
        assert_eq!(t.destination(1), t.slots[1]);
        assert!(t.begin(85.));
        assert_eq!(t.destination(1), t.slots[1]);
        assert!(!t.begin(201.));
    }
}
