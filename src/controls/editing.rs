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
    Move(f32),
    Cancel,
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
            Drag::Move(_) => Drag::Move(
                (self.index as f32 * HEIGHT + dy)
                    .clamp(0., count.saturating_sub(1) as f32 * HEIGHT),
            ),
            Drag::Cancel => Drag::Cancel,
            Drag::Tap if dx.abs().max(dy.abs()) < 5. => Drag::Tap,
            Drag::Tap if dy.abs() > dx.abs() || self.limit <= 0. => Drag::Cancel,
            _ => Drag::Swipe((self.start - dx).clamp(0., self.limit)),
        };
    }
    fn dest(&self) -> Option<usize> {
        if let Drag::Move(y) = self.kind {
            Some((y / HEIGHT).round() as usize)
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
        reorder: bool,
        cx: &mut Context<Self>,
    ) {
        let limit = buttons as f32 * BUTTON;
        let start = if self.open.as_ref() == Some(&key) {
            limit
        } else {
            0.
        };
        let moving = reorder && start == 0. && self.bounds.right() - at.x < px(HANDLE);
        if moving || start == 0. {
            self.open = None;
        }
        self.contact = Some(Contact {
            key,
            index,
            origin: at,
            start,
            limit,
            kind: if moving {
                Drag::Move(index as f32 * HEIGHT)
            } else {
                Drag::Tap
            },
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
            .h(px(n as f32 * HEIGHT))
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
            s.positions.retain(|k, _| rows.iter().any(|r| &r.key == k));
            if s.open
                .as_ref()
                .is_some_and(|k| !rows.iter().any(|r| &r.key == k && !r.commands.is_empty()))
            {
                s.open = None
            }
            if s.contact.as_ref().is_some_and(|c| {
                rows.get(c.index).is_none_or(|r| r.key != c.key) || (!reorder && c.dest().is_some())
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
                let bottom = n.saturating_sub(1) as f32 * HEIGHT;
                let y = if let Some(Drag::Move(y)) = drag {
                    pos.top.snap(y);
                    y
                } else {
                    pos.top.width(next as f32 * HEIGHT, w, cx)
                }
                .clamp(0., bottom);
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
                    .h(px(HEIGHT))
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
                            s.start(drag_key.clone(), i, e.position, count, enabled, cx);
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
        let active = state.read(cx).contact.is_some();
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
                if e.keystroke.key == "escape" && (active || s.open.is_some()) {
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
    use super::slot;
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
