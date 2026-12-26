//! A bounded, editable group. Rows keep their identity across reordering.
//! A swipe reveals buttons. Only activating a button runs its command.
use super::*;
use std::collections::HashMap;

const HEIGHT: f32 = 59.;
const HANDLE: f32 = 48.;
const BUTTON: f32 = 60.;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListEdit<A> {
    Activate(SharedString),
    /// `index` is the final index after moving the row, not an insertion gap.
    Move {
        key: SharedString,
        index: usize,
    },
    Command(SharedString, A),
}
pub struct SwipeAction<A> {
    label: SharedString,
    icon: Symbol,
    action: A,
    destructive: bool,
}
impl<A> SwipeAction<A> {
    pub fn new(label: impl Into<SharedString>, icon: Symbol, action: A) -> Self {
        Self {
            label: label.into(),
            icon,
            action,
            destructive: false,
        }
    }
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }
}
pub struct EditableRow<A> {
    key: SharedString,
    label: SharedString,
    detail: Option<SharedString>,
    glyph: Option<(Symbol, u32)>,
    selected: bool,
    commands: Vec<SwipeAction<A>>,
}
impl<A> EditableRow<A> {
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            detail: None,
            glyph: None,
            selected: false,
            commands: vec![],
        }
    }
    pub fn subtitle(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }
    pub fn selected(mut self, on: bool) -> Self {
        self.selected = on;
        self
    }
    pub fn icon(mut self, icon: Symbol, color: u32) -> Self {
        self.glyph = Some((icon, color));
        self
    }
    /// With more than two actions, keep the first inline and send the rest
    /// to a More sheet. Nothing runs on swipe alone.
    pub fn action(mut self, action: SwipeAction<A>) -> Self {
        self.commands.push(action);
        self
    }
}
#[derive(gpui::IntoElement)]
pub struct EditableList<A: Clone + 'static> {
    id: &'static str,
    label: SharedString,
    rows: Vec<EditableRow<A>>,
    reorder: bool,
    more: SharedString,
    on_edit: Handler<ListEdit<A>>,
}
impl<A: Clone + 'static> EditableList<A> {
    pub fn new(
        id: &'static str,
        label: impl Into<SharedString>,
        rows: impl IntoIterator<Item = EditableRow<A>>,
        on_edit: impl Fn(&ListEdit<A>, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            label: label.into(),
            rows: rows.into_iter().collect(),
            reorder: false,
            more: "More".into(),
            on_edit: Rc::new(on_edit),
        }
    }
    pub fn more_label(mut self, label: impl Into<SharedString>) -> Self {
        self.more = label.into();
        self
    }
    pub fn reorderable(mut self, on: bool) -> Self {
        self.reorder = on;
        self
    }
}

#[derive(Default)]
struct Position {
    top: Slide,
    reveal: Slide,
    lift: Slide,
}
#[derive(Clone, Copy, Debug)]
enum Drag {
    Tap,
    Swipe(f32),
    Move(Reorder),
    Cancel,
}

#[derive(Clone, Copy, Debug)]
struct Reorder {
    // A keyboard edit may have changed the model index before the row has
    // reached its new slot. Capture the position under the pointer.
    grabbed: f32,
    pitch: f32,
    top: f32,
    destination: Option<usize>,
}
impl Reorder {
    fn new(grabbed: f32, pitch: f32) -> Self {
        Self {
            grabbed,
            pitch,
            top: grabbed,
            destination: None,
        }
    }
    fn track(mut self, dy: f32, count: usize) -> Self {
        let end = count.saturating_sub(1);
        self.top = (self.grabbed + dy).clamp(0., end as f32 * self.pitch);
        // Merely stopping the animation, or returning to the point of
        // contact, must never undo the preceding keyboard/pointer edit.
        self.destination = (dy.abs() >= 5. && count > 1)
            .then(|| ((self.top / self.pitch).round() as usize).min(end));
        self
    }
}
struct Contact {
    key: SharedString,
    index: usize,
    origin: Point<Pixels>,
    start: f32,
    limit: f32,
    kind: Drag,
}
impl Contact {
    fn track(&mut self, at: Point<Pixels>, count: usize) {
        let delta = at - self.origin;
        let dx = f32::from(delta.x);
        let dy = f32::from(delta.y);
        self.kind = match self.kind {
            Drag::Move(grip) => Drag::Move(grip.track(dy, count)),
            Drag::Cancel => Drag::Cancel,
            Drag::Tap if dx.abs().max(dy.abs()) < 5. => Drag::Tap,
            Drag::Tap if dy.abs() > dx.abs() || self.limit <= 0. => Drag::Cancel,
            _ => Drag::Swipe((self.start - dx).clamp(0., self.limit)),
        };
    }
    fn dest(&self) -> Option<usize> {
        if let Drag::Move(grip) = self.kind {
            grip.destination
        } else {
            None
        }
    }
}
fn slot(index: usize, from: usize, to: usize) -> usize {
    if index == from {
        to
    } else if from < index && index <= to {
        index - 1
    } else if to <= index && index < from {
        index + 1
    } else {
        index
    }
}

#[derive(Default)]
struct Editing {
    bounds: Bounds<Pixels>,
    positions: HashMap<SharedString, Position>,
    open: Option<SharedString>,
    contact: Option<Contact>,
    sheet: Option<SharedString>,
    showing: bool,
}
impl Editing {
    fn start(
        &mut self,
        key: SharedString,
        index: usize,
        at: Point<Pixels>,
        buttons: usize,
        handle: Option<Reorder>,
        cx: &mut Context<Self>,
    ) {
        // During a reversal two animated rows can overlap. The first
        // (frontmost) pointer listener owns the press until release.
        if self.contact.is_some() {
            return;
        }
        let limit = buttons as f32 * BUTTON;
        let start = if self.open.as_ref() == Some(&key) {
            limit
        } else {
            0.
        };
        let moving = handle.filter(|_| start == 0. && self.bounds.right() - at.x <= px(HANDLE));
        if start == 0. {
            self.open = None;
        }
        self.contact = Some(Contact {
            key,
            index,
            origin: at,
            start,
            limit,
            kind: moving.map_or(Drag::Tap, Drag::Move),
        });
        cx.notify()
    }
    fn track(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        if let Some(drag) = &mut self.contact {
            drag.track(at, self.positions.len());
            cx.notify();
        }
    }
    fn finish<A>(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) -> Option<ListEdit<A>> {
        let mut drag = self.contact.take()?;
        drag.track(at, self.positions.len());
        cx.notify();
        match drag.kind {
            Drag::Move(_) => drag
                .dest()
                .filter(|&i| i != drag.index)
                .map(|index| ListEdit::Move {
                    key: drag.key,
                    index,
                }),
            Drag::Tap if self.open.take().is_none() => Some(ListEdit::Activate(drag.key)),
            Drag::Swipe(x) => {
                self.open = (x >= drag.limit * 0.42).then_some(drag.key);
                None
            }
            _ => None,
        }
    }
    fn stop(&mut self, close: bool, cx: &mut Context<Self>) {
        let active = self.contact.take().is_some();
        let closed = close && self.open.take().is_some();
        if active || closed {
            cx.notify()
        }
    }
}

impl<A: Clone + 'static> RenderOnce for EditableList<A> {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            label,
            rows,
            reorder,
            more,
            on_edit,
        } = self;
        let p = Palette::get(cx);
        let n = rows.len();
        // Use the same device-snapped pitch for the list, cells, spring
        // targets and hit testing. At 150%, 59 logical px occupy 88 device pixels.
        let pitch = f32::from(w.pixel_snap(px(HEIGHT)));
        let state = w.use_keyed_state(id, cx, |w, cx: &mut Context<Editing>| {
            cx.observe_window_activation(w, |s, w, cx| {
                if !w.is_window_active() {
                    s.stop(true, cx)
                }
            })
            .detach();
            Editing::default()
        });
        let radius = p.radius(9., crate::surfaces::metrics::LIST_RADIUS);
        let mut body = col()
            .w_full()
            .h(px(n as f32 * pitch))
            .relative()
            .rounded(radius)
            .overflow_hidden()
            .bg(p.panel());
        let target = state.read(cx).sheet.clone();
        let options = target
            .as_ref()
            .and_then(|k| rows.iter().find(|r| &r.key == k && r.commands.len() > 2));
        let title = options.map(|r| r.label.clone()).unwrap_or_default();
        let choices = options
            .into_iter()
            .flat_map(|r| r.commands.iter().skip(1))
            .enumerate()
            .map(|(i, item)| {
                let choice = SheetAction::new(
                    i.to_string(),
                    item.label.clone(),
                    item.icon,
                    item.action.clone(),
                );
                if item.destructive {
                    choice.destructive()
                } else {
                    choice
                }
            })
            .collect::<Vec<_>>();
        let shown = state.update(cx, |s, _| {
            s.showing &= !choices.is_empty();
            s.showing
        });
        let select = on_edit.clone();
        let sheet = ActionSheet::new(
            "row-overflow",
            title,
            shown,
            choices,
            w.listener_for(&state, move |s, cmd: &Option<A>, w, cx| {
                if !std::mem::take(&mut s.showing) {
                    return;
                }
                if let (Some(k), Some(cmd)) = (&target, cmd) {
                    s.stop(true, cx);
                    select(&ListEdit::Command(k.clone(), cmd.clone()), w, cx)
                }
                cx.notify()
            }),
        );
        let mut floating = None;
        let mut buttons = Vec::with_capacity(n);
        state.update(cx, |s, cx| {
            let count_changed = s.positions.len() != n;
            s.positions.retain(|k, _| rows.iter().any(|r| &r.key == k));
            if s.open
                .as_ref()
                .is_some_and(|k| !rows.iter().any(|r| &r.key == k && !r.commands.is_empty()))
            {
                s.open = None
            }
            if s.contact.as_ref().is_some_and(|c| {
                rows.get(c.index).is_none_or(|r| r.key != c.key)
                    || matches!(c.kind, Drag::Move(g) if !reorder || count_changed || g.pitch != pitch)
            }) {
                s.contact = None;
            }
            let current = s.contact.as_ref();
            for (i, r) in rows.into_iter().enumerate() {
                let EditableRow {
                    key,
                    label,
                    detail,
                    glyph,
                    selected,
                    commands,
                } = r;
                let enabled = reorder && n > 1;
                let open = s.open.as_ref() == Some(&key);
                let count = commands.len().min(2);
                let drag = current.filter(|d| d.key == key).map(|d| d.kind);
                let moving = matches!(drag, Some(Drag::Move(_)));
                let pos = s.positions.entry(key.clone()).or_default();
                let next = current
                    .and_then(|c| c.dest().map(|to| slot(i, c.index, to)))
                    .unwrap_or(i);
                let bottom = n.saturating_sub(1) as f32 * pitch;
                let y = if let Some(Drag::Move(grip)) = drag {
                    pos.top.snap(grip.top);
                    grip.top
                } else {
                    pos.top.width(next as f32 * pitch, w, cx)
                }
                .clamp(0., bottom);
                let handle = enabled.then(|| Reorder::new(w.pixel_snap(px(y)).into(), pitch));
                let shift = if let Some(Drag::Swipe(x)) = drag {
                    pos.reveal.snap(x);
                    x
                } else {
                    pos.reveal
                        .width(if open { BUTTON * count as f32 } else { 0. }, w, cx)
                }
                .max(0.);
                let lift = pos.lift.pressure(moving, w, cx);
                // Use the painted position. A row can reach either end before
                // the model commits the move. Interior edges meet squarely.
                let top = (radius - px(y)).max(px(0.));
                let end = (radius - px(bottom - y)).max(px(0.));
                let reveal = px((shift / 6.).min(16.));
                let trailing = |r: Pixels| (r - px(shift)).max(reveal);
                let mut row_wrap = row()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(px(y))
                    .h(px(pitch))
                    .when(y > 0.5 && !moving, |d| {
                        d.child(
                            div()
                                .absolute()
                                .left(px(if glyph.is_some() { 58. } else { 15. }))
                                .right(px(15.))
                                .top_0()
                                .h(px(1.))
                                .bg(p.shade(24)),
                        )
                    });
                if shift > 0.01 {
                    let mut actions = row()
                        .absolute()
                        .right_0()
                        .w(px(shift))
                        .h_full()
                        .items_center()
                        .justify_end()
                        .overflow_hidden()
                        .opacity((shift / 50.).min(1.));
                    let has_more = commands.len() > 2;
                    let direct = if has_more { 1 } else { count };
                    for (j, item) in commands.into_iter().take(direct).enumerate() {
                        let k = key.clone();
                        let submit = on_edit.clone();
                        let tint = if item.destructive { p.minus } else { p.blue };
                        let button = tap((ElementId::from((id, j)), key.clone()))
                            .relative()
                            .w(px(BUTTON))
                            .h_full()
                            .flex_shrink_0()
                            .justify_center()
                            .aria_label(item.label.clone())
                            .tab_stop(open)
                            .rounded(radius)
                            .with_feedback(p.row_feedback().confined())
                            .child(
                                col()
                                    .items_center()
                                    .gap(px(1.))
                                    .child(
                                        row()
                                            .size(px(33.))
                                            .justify_center()
                                            .rounded_full()
                                            .bg(crate::components::tint(tint, 30))
                                            .child(icon(item.icon, 17., tint)),
                                    )
                                    .child(
                                        text(item.label, 11., tint)
                                            .truncate()
                                            .max_w(px(BUTTON - 2.)),
                                    ),
                            )
                            .on_click(w.listener_for(&state, move |s, _, w, cx| {
                                if s.open.as_ref() == Some(&k) {
                                    s.stop(true, cx);
                                    submit(
                                        &ListEdit::Command(k.clone(), item.action.clone()),
                                        w,
                                        cx,
                                    )
                                }
                            }));
                        actions = actions.child(button);
                    }
                    if has_more {
                        let row_key = key.clone();
                        let button = tap((ElementId::from((id, 1usize)), row_key.clone()))
                            .relative()
                            .w(px(BUTTON))
                            .h_full()
                            .flex_shrink_0()
                            .justify_center()
                            .aria_label(more.clone())
                            .tab_stop(open)
                            .rounded(radius)
                            .with_feedback(p.row_feedback().confined())
                            .child(
                                col()
                                    .items_center()
                                    .gap(px(1.))
                                    .child(
                                        row()
                                            .size(px(33.))
                                            .justify_center()
                                            .rounded_full()
                                            .bg(p.shade(20))
                                            .child(icon(Symbol::Ellipsis, 17., p.ink)),
                                    )
                                    .child(
                                        text(more.clone(), 11., p.ink)
                                            .truncate()
                                            .max_w(px(BUTTON - 2.)),
                                    ),
                            )
                            .on_click(w.listener_for(&state, move |s, _, _, cx| {
                                if s.open.as_ref() == Some(&row_key) {
                                    s.sheet = Some(row_key.clone());
                                    s.showing = true;
                                    cx.notify();
                                }
                            }));
                        actions = actions.child(button);
                    }
                    #[cfg(feature = "capture")]
                    let actions = actions.on_children_prepainted(move |b, _, cx| {
                        crate::capture::record(&format!("{id}-actions"), &b, cx)
                    });
                    row_wrap = row_wrap.child(actions);
                }
                let click = on_edit.clone();
                let keys = on_edit.clone();
                let drag_key = key.clone();
                let key_id = key.clone();
                let face = tap((ElementId::from(id), key.clone()))
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .gap(px(11.))
                    .pl(px(15.))
                    .mr(px(shift))
                    .rounded_tl(top)
                    .rounded_tr(trailing(top))
                    .rounded_bl(end)
                    .rounded_br(trailing(end))
                    .aria_label(label.clone())
                    .role(Role::ListItem)
                    .aria_selected(selected)
                    .when(enabled, |d| {
                        d.aria_keyshortcuts("Control+ArrowUp Control+ArrowDown")
                    })
                    .when(count > 0, |d| d.aria_expanded(open))
                    .when(selected, |d| d.bg(tint(p.blue, 25)))
                    .when(lift > 0.01, |d| {
                        let edge = top.max(end).max(radius * lift.clamp(0., 1.));
                        // GPUI's overflow mask is rectangular. Fade the lifted
                        // shadow where it would cross either rounded end.
                        let distance = y.min(bottom - y);
                        let opacity = ((distance - f32::from(radius)) / 12.).clamp(0., 1.)
                            * lift.clamp(0., 1.);
                        d.glass_surface(p, Glass::Regular, edge, p.sheet_fill())
                            .when(opacity > 0., |d| {
                                let mut shadows = p.floating_shadow(false);
                                for shadow in &mut shadows {
                                    shadow.color.a *= opacity;
                                }
                                d.shadow(shadows)
                            })
                    })
                    .with_feedback(p.row_feedback().confined())
                    .when_some(glyph, |d, (g, c)| {
                        d.child(
                            row()
                                .justify_center()
                                .size(px(32.))
                                .rounded(px(9.))
                                .bg(tint(c, 30))
                                .child(icon(g, 18., c)),
                        )
                    })
                    .child(
                        col()
                            .flex_1()
                            .min_w_0()
                            .gap(px(2.))
                            .child(bold(label, 14., p.ink).truncate())
                            .when_some(detail, |d, v| d.child(text(v, 12.5, p.muted).truncate())),
                    )
                    .when(selected, |d| {
                        d.child(icon(Symbol::Check, 17., p.blue).mr(px(7.)))
                    })
                    .when(enabled, |d| {
                        d.child(
                            row()
                                .h_full()
                                .w(px(HANDLE))
                                .justify_center()
                                .cursor_move()
                                .child(icon(Symbol::Menu, 18., p.muted)),
                        )
                    })
                    .on_mouse_down(
                        MouseButton::Left,
                        w.listener_for(&state, move |s, e: &MouseDownEvent, _, cx| {
                            s.start(drag_key.clone(), i, e.position, count, handle, cx);
                        }),
                    )
                    .on_click(move |e, w, cx| {
                        if !matches!(e, ClickEvent::Mouse(_)) {
                            click(&ListEdit::Activate(key_id.clone()), w, cx)
                        }
                    })
                    .on_key_down(w.listener_for(&state, move |s, e: &KeyDownEvent, w, cx| {
                        let k = &e.keystroke;
                        match k.key.as_str() {
                            "up" | "down" if k.modifiers.control && enabled => {
                                let next = if k.key == "up" {
                                    i.saturating_sub(1)
                                } else {
                                    (i + 1).min(n - 1)
                                };
                                if i != next {
                                    s.stop(true, cx);
                                    keys(
                                        &ListEdit::Move {
                                            key: key.clone(),
                                            index: next,
                                        },
                                        w,
                                        cx,
                                    )
                                }
                            }
                            "left" if count > 0 => {
                                s.open = Some(key.clone());
                                cx.notify();
                            }
                            "right" if open => s.stop(true, cx),
                            _ => return,
                        }
                        w.prevent_default();
                        cx.stop_propagation()
                    }));
                row_wrap = row_wrap.child(face);
                if moving {
                    floating = Some(row_wrap);
                } else {
                    buttons.push(row_wrap)
                }
            }
        });
        let measure = state.clone();
        let commit = on_edit;
        body = body.children(buttons).children(floating);
        let list = body
            .on_children_prepainted(move |b, _, cx| {
                if let Some(first) = b.first() {
                    measure.update(cx, |s, _| s.bounds = *first);
                }
                #[cfg(feature = "capture")]
                crate::capture::record(id, &b, cx);
            })
            .id(id)
            .role(Role::List)
            .aria_label(label)
            .on_mouse_down_out(w.listener_for(&state, |s, _, _, cx| {
                if !s.showing {
                    s.stop(true, cx)
                }
            }))
            .on_mouse_move(w.listener_for(&state, |s, e: &MouseMoveEvent, _, cx| {
                if e.pressed_button == Some(MouseButton::Left) {
                    s.track(e.position, cx)
                } else {
                    s.stop(false, cx)
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                w.listener_for(&state, move |s, e: &MouseUpEvent, w, cx| {
                    if let Some(event) = s.finish(e.position, cx) {
                        commit(&event, w, cx);
                    }
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                w.listener_for(&state, |s, _, _, cx| s.stop(false, cx)),
            )
            .on_mouse_exit(w.listener_for(&state, |s, _, _, cx| s.stop(false, cx)))
            .on_key_down(w.listener_for(&state, move |s, e: &KeyDownEvent, w, cx| {
                if e.keystroke.key == "escape" && (s.contact.is_some() || s.open.is_some()) {
                    s.stop(true, cx);
                    w.prevent_default();
                    cx.stop_propagation()
                }
            }));
        div()
            .relative()
            .w_full()
            .flex_shrink_0()
            .id((ElementId::from(id), "actions"))
            .child(list)
            .child(sheet)
    }
}

#[cfg(test)]
mod tests {
    use super::{Contact, Drag, HEIGHT, Reorder, slot};
    use gpui_kit::{point, px};

    #[test]
    fn pressing_a_moving_row_never_commits_its_previous_slot() {
        // The model has moved row 2 up to slot 1. Its center is still
        // visually much closer to slot 2 at the time of contact.
        let top = HEIGHT * 1.9;
        let grip = Reorder::new(top, HEIGHT);
        assert_eq!(grip.top, top);
        assert_eq!(grip.destination, None);
        for dy in [0., -1., 1., 4.9] {
            let held = grip.track(dy, 4);
            assert_eq!(held.top, top + dy);
            assert_eq!(held.destination, None);
        }
        let moved = grip.track(HEIGHT, 4);
        assert_eq!(moved.destination, Some(3));
        assert_eq!(moved.track(0., 4).destination, None);
        assert_eq!(moved.track(-HEIGHT, 4).destination, Some(1));
    }

    #[test]
    fn reorder_uses_the_same_fractional_pitch_for_preview_and_drop() {
        let pitch = 88. / 1.5;
        let mut drag = Contact {
            key: "moving".into(),
            index: 1,
            origin: point(px(12.), px(314.)),
            start: 0.,
            limit: 120.,
            kind: Drag::Move(Reorder::new(1.9 * pitch, pitch)),
        };
        for (delta, expected) in [
            (0., None),
            (pitch, Some(3)),
            (-2. * pitch, Some(0)),
            (0., None),
        ] {
            drag.track(point(px(12.), px(314. + delta)), 4);
            assert_eq!(drag.dest(), expected);
        }
        // A tall list must not drift back toward the nominal 59 px pitch.
        let far = Reorder::new(0., pitch).track(240. * pitch, 300);
        assert_eq!(far.destination, Some(240));
        assert_eq!(far.track(240. * pitch, 2).destination, Some(1));
        assert_eq!(far.track(240. * pitch, 1).destination, None);
    }

    #[test]
    fn vertical_motion_outside_the_handle_does_not_swipe_or_move() {
        let mut c = Contact {
            key: "normal".into(),
            index: 1,
            origin: point(px(110.), px(40.)),
            start: 0.,
            limit: 120.,
            kind: Drag::Tap,
        };
        c.track(point(px(108.), px(72.)), 4);
        c.track(point(px(30.), px(72.)), 4);
        assert!(matches!(c.kind, Drag::Cancel));
        assert_eq!(c.dest(), None);
        c.kind = Drag::Tap;
        c.track(point(px(30.), px(42.)), 4);
        assert!(matches!(c.kind, Drag::Swipe(x) if x == 80.));
        assert_eq!(c.dest(), None);
    }

    #[test]
    fn reorder_preserves_all_rows() {
        for n in 1..9 {
            for i in 0..n {
                for j in 0..n {
                    let mut order = (0..n).collect::<Vec<_>>();
                    order.remove(i);
                    order.insert(j, i);
                    for (index, &old) in order.iter().enumerate() {
                        assert_eq!(slot(old, i, j), index);
                    }
                }
            }
        }
    }
}
