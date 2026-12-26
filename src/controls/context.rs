//! Contextual commands live at the pointer or the keyboard target. Switching
//! submenus preserves the anchor, window focus and the menu's optical surface.
use super::*;
use crate::{components::menu as lens, motion::menu::Motion};
use gpui::base::FocusTrapElement;
mod bar;
pub use bar::MenuBar;

#[derive(Clone)]
enum Target<T> {
    Command(T),
    Submenu(Vec<MenuCommand<T>>),
}
#[derive(Clone)]
pub struct MenuCommand<T> {
    label: SharedString,
    icon: Option<Symbol>,
    detail: Option<SharedString>,
    checked: bool,
    danger: bool,
    separator: bool,
    disabled: bool,
    target: Target<T>,
}
impl<T> MenuCommand<T> {
    fn item(label: impl Into<SharedString>, target: Target<T>) -> Self {
        Self {
            label: label.into(),
            target,
            icon: None,
            detail: None,
            checked: false,
            danger: false,
            separator: false,
            disabled: false,
        }
    }
    pub fn new(label: impl Into<SharedString>, action: T) -> Self {
        Self::item(label, Target::Command(action))
    }
    pub fn submenu(
        label: impl Into<SharedString>,
        children: impl IntoIterator<Item = Self>,
    ) -> Self {
        Self::item(label, Target::Submenu(children.into_iter().collect()))
    }
    pub fn icon(mut self, icon: Symbol) -> Self {
        self.icon = Some(icon);
        self
    }
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }
    pub fn checked(mut self, on: bool) -> Self {
        self.checked = on;
        self
    }
    pub fn destructive(mut self) -> Self {
        self.danger = true;
        self
    }
    /// Keep the command in its familiar place when it cannot be performed.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    fn enabled(&self) -> bool {
        !self.disabled && !matches!(&self.target, Target::Submenu(items) if items.is_empty())
    }
    pub fn separated(mut self) -> Self {
        self.separator = true;
        self
    }
}
// Search at most one cycle. A menu consisting of unavailable commands
// still accepts Escape and a change of top-level menu.
fn next_enabled<T>(entries: &[MenuCommand<T>], from: usize, backwards: bool) -> Option<usize> {
    let n = entries.len();
    (0..n)
        .map(|offset| (from % n + if backwards { n - offset } else { offset }) % n)
        .find(|&i| entries[i].enabled())
}

// Opening a level, disabling a command or shortening its list can put the
// first usable item off screen. Only request a reveal when the target changes:
// a normal repaint must leave a user's wheel position alone.
fn repair_selection<T>(entries: &[MenuCommand<T>], hot: &mut usize) -> Option<usize> {
    let from = (*hot).min(entries.len().saturating_sub(1));
    let next = next_enabled(entries, from, false);
    let previous = std::mem::replace(hot, next.unwrap_or_default());
    next.filter(|&i| i != previous)
}

fn level<'a, T>(
    mut items: &'a [MenuCommand<T>],
    path: &[usize],
) -> Option<(&'a [MenuCommand<T>], Option<&'a SharedString>)> {
    let mut title = None;
    for &i in path {
        let item = items.get(i).filter(|item| item.enabled())?;
        title = Some(&item.label);
        if let Target::Submenu(children) = &item.target {
            items = children
        } else {
            return None;
        }
    }
    Some((items, title))
}

struct State {
    focus: FocusHandle,
    button: FocusHandle,
    bounds: Bounds<Pixels>,
    origin: Point<Pixels>,
    open: bool,
    path: Vec<usize>,
    hot: usize,
    spring: Motion,
    scroll: ScrollHandle,
    restore: Option<FocusHandle>,
    headings: Vec<Bounds<Pixels>>,
    root: usize,
}
impl State {
    fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        cx.observe_window_activation(w, |s, w, cx| {
            if !w.is_window_active() {
                s.close(w, cx)
            }
        })
        .detach();
        Self {
            focus,
            button: cx.focus_handle().tab_stop(true),
            bounds: Bounds::default(),
            origin: Point::default(),
            open: false,
            path: vec![],
            hot: 0,
            spring: Default::default(),
            scroll: ScrollHandle::new(),
            restore: None,
            headings: vec![],
            root: 0,
        }
    }
    fn show(
        &mut self,
        at: Option<Point<Pixels>>,
        editor: Option<&Entity<InputState>>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.open {
            return;
        }
        self.open = true;
        self.origin = at.unwrap_or(self.bounds.center());
        self.restore = Some(if let Some(editor) = editor {
            editor.update(cx, |field, cx| {
                field.set_selection_focus(Some(self.focus.clone()), cx)
            });
            editor.focus_handle(cx)
        } else {
            self.button.clone()
        });
        self.path.clear();
        self.hot = 0;
        self.scroll.set_offset(Default::default());
        self.spring.toward(true);
        w.focus(&self.focus, cx);
        cx.notify();
    }
    fn close(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.open) {
            self.spring.toward(false);
            if let Some(prev) = self.restore.take() {
                w.focus(&prev, cx);
            }
            cx.notify();
        }
    }
    fn back(&mut self, cx: &mut Context<Self>) {
        if let Some(i) = self.path.pop() {
            self.hot = i;
            self.scroll.scroll_to_item(i);
            cx.notify();
        }
    }
    fn apply<T>(
        &mut self,
        index: usize,
        choice: &MenuCommand<T>,
        run: &Handler<T>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.open || !choice.enabled() {
            return;
        }
        match &choice.target {
            Target::Command(t) => {
                self.close(w, cx);
                run(t, w, cx);
            }
            Target::Submenu(children) if !children.is_empty() => {
                self.path.push(index);
                self.hot = 0;
                self.scroll.set_offset(Default::default());
                cx.notify()
            }
            _ => {}
        }
    }
    fn key<T>(
        &mut self,
        e: &KeyDownEvent,
        entries: &[MenuCommand<T>],
        compact: bool,
        run: &Handler<T>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.open || entries.is_empty() {
            return;
        }
        let key = e.keystroke.key.as_str();
        let n = entries.len();
        let before = self.hot;
        let prev = || next_enabled(entries, (before + n - 1) % n, true).unwrap_or(before);
        let next = || next_enabled(entries, before + 1, false).unwrap_or(before);
        match key {
            "up" => self.hot = prev(),
            "down" => self.hot = next(),
            "left" if compact => self.hot = prev(),
            "right" if compact => self.hot = next(),
            "home" => self.hot = next_enabled(entries, 0, false).unwrap_or(before),
            "end" => self.hot = next_enabled(entries, n - 1, true).unwrap_or(before),
            "left" | "escape" if !self.path.is_empty() => self.back(cx),
            "escape" => self.close(w, cx),
            "right"
                if entries[self.hot].enabled()
                    && matches!(entries[self.hot].target, Target::Submenu(_)) =>
            {
                self.apply(self.hot, &entries[self.hot], run, w, cx)
            }
            "left" | "right" if self.path.is_empty() && !self.headings.is_empty() => {
                let count = self.headings.len();
                self.switch(
                    (self.root + if key == "right" { 1 } else { count - 1 }) % count,
                    cx,
                );
                w.prevent_default();
                cx.stop_propagation();
                return;
            }
            "enter" | "space" if !e.is_held => self.apply(self.hot, &entries[self.hot], run, w, cx),
            _ => {}
        }
        if before != self.hot {
            self.scroll.scroll_to_item(self.hot);
            cx.notify();
        }
        w.prevent_default();
        cx.stop_propagation()
    }
}

#[derive(gpui::IntoElement)]
pub struct ContextMenu<T: Clone + 'static> {
    id: &'static str,
    label: SharedString,
    target: AnyElement,
    commands: Vec<MenuCommand<T>>,
    run: Handler<T>,
    primary: bool,
    editor: Option<Entity<InputState>>,
    compact: bool,
}
impl<T: Clone + 'static> ContextMenu<T> {
    /// Right-click or press Shift+F10. Keep common commands available from the main UI too.
    pub fn new(
        id: &'static str,
        label: impl Into<SharedString>,
        target: impl IntoElement,
        commands: impl IntoIterator<Item = MenuCommand<T>>,
        run: impl Fn(&T, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            label: label.into(),
            target: target.into_any_element(),
            commands: commands.into_iter().collect(),
            primary: false,
            editor: None,
            run: Rc::new(run),
            compact: false,
        }
    }
    /// Also use ordinary activation, e.g. for a dedicated More button.
    pub fn primary(mut self) -> Self {
        self.primary = true;
        self
    }
}
fn origin(
    pointer: Point<Pixels>,
    screen: Size<Pixels>,
    width: Pixels,
    h: Pixels,
    compact: bool,
) -> Point<Pixels> {
    let padding = px(10.);
    let max_x = (screen.width - width - padding).max(padding);
    let max_y = (screen.height - h - padding).max(padding);
    let above = pointer.y - h - px(12.);
    let x = if compact {
        pointer.x - width * 0.5
    } else if pointer.x > max_x {
        pointer.x - width
    } else {
        pointer.x
    };
    let y = if (compact || pointer.y > max_y) && above >= padding {
        above
    } else {
        pointer.y + px(6.)
    };
    point(x.clamp(padding, max_x), y.clamp(padding, max_y))
}

impl<T: Clone + 'static> RenderOnce for ContextMenu<T> {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            label,
            target,
            commands,
            primary,
            editor,
            run,
            compact,
        } = self;
        let p = Palette::get(cx);
        let state = w.use_keyed_state((ElementId::from(id), "context"), cx, State::new);
        if commands.is_empty() {
            if state.read(cx).open {
                state.update(cx, |s, cx| s.close(w, cx))
            }
            return div().child(target);
        }
        let s = state.read(cx);
        let bounds = state.clone();
        let keyboard = editor.clone();
        let attached = editor.is_some();
        let button = div()
            .relative()
            .child(target)
            .on_children_prepainted(move |b, _, cx| {
                if let Some(r) = b.first() {
                    bounds.update(cx, |s, _| s.bounds = *r)
                }
                #[cfg(feature = "capture")]
                crate::capture::record(id, &b, cx);
            })
            .id(id)
            .aria_label(label.clone())
            .aria_expanded(s.open)
            .when(!attached, |d| {
                d.track_focus(&s.button)
                    .role(Role::Button)
                    .rounded(px(12.))
                    .focus_visible(move |s| s.shadow(focus_ring(p.blue)))
                    .when(primary, |d| d.cursor_pointer())
                    .on_click(w.listener_for(&state, move |s, e: &ClickEvent, w, cx| {
                        if primary || !matches!(e, ClickEvent::Mouse(_)) {
                            s.show(e.mouse_position(), None, w, cx);
                            cx.stop_propagation()
                        }
                    }))
            })
            .capture_any_mouse_down(w.listener_for(&state, move |s, e: &MouseDownEvent, w, cx| {
                if e.button == MouseButton::Right {
                    s.show(Some(e.position), editor.as_ref(), w, cx);
                    w.prevent_default();
                    cx.stop_propagation()
                }
            }))
            .capture_key_down(w.listener_for(&state, move |s, e: &KeyDownEvent, w, cx| {
                let key = &e.keystroke;
                if (key.key == "f10" && key.modifiers.shift) || key.key == "contextmenu" {
                    s.show(None, keyboard.as_ref(), w, cx);
                    w.prevent_default();
                    cx.stop_propagation();
                }
            }));
        let host = div().relative().child(button);
        PopupMenu {
            id,
            label,
            commands,
            run,
            compact,
        }
        .render(host, &state, w, cx)
    }
}

// One overlay, one focus owner and one material for context, edit and
// menu-bar commands. The host (document target or headings) stays in layout.
struct PopupMenu<T> {
    id: &'static str,
    label: SharedString,
    commands: Vec<MenuCommand<T>>,
    run: Handler<T>,
    compact: bool,
}

impl<T: Clone + 'static> PopupMenu<T> {
    fn render(self, host: Div, state: &Entity<State>, w: &mut Window, cx: &mut App) -> Div {
        let Self {
            id,
            label,
            commands,
            run,
            compact,
        } = self;
        let p = Palette::get(cx);
        let frame = state.update(cx, |s, cx| {
            if level(&commands, &s.path).is_none_or(|(r, _)| r.is_empty()) {
                s.path.clear();
                s.hot = 0;
                s.scroll.set_offset(Default::default());
            }
            let entries = level(&commands, &s.path).expect("valid path").0;
            if let Some(i) = repair_selection(entries, &mut s.hot)
                && s.open
            {
                s.scroll.scroll_to_item(i);
            }
            s.spring.draw(w, cx)
        });
        let s = state.read(cx);
        let Some(frame) = frame else { return host };
        let (entries, back) = level(&commands, &s.path).expect("sanitized menu path");
        let n = entries.len();
        let active = s.hot.min(n - 1);
        let screen = w.viewport_size();
        let width = px(if compact { n as f32 * 90. + 12. } else { 252. })
            .min((screen.width - px(24.)).max(px(1.)));
        let metrics = Metrics::new(|v| w.pixel_snap(v));
        let height = metrics
            .height(entries, compact, back.is_some())
            .min((screen.height - px(26.)).max(px(1.)));
        let origin = origin(s.origin, screen, width, height, compact);
        let progress = frame.height.clamp(0., 1.);
        // Both axes start at the target and settle independently. Child text
        // stays at reading size behind the expanding mask.
        let dwidth = width * (0.21 + 0.79 * frame.width);
        let dh = height * (0.26 + 0.74 * frame.height);
        let x = origin.x + (width - dwidth) * ((s.origin.x - origin.x) / width).clamp(0., 1.);
        let y = origin.y + (height - dh) * ((s.origin.y - origin.y) / height).clamp(0., 1.);
        let mut list = if compact { row() } else { col() };
        for (i, entry) in entries.iter().enumerate() {
            let item = entry.clone();
            let click = run.clone();
            let disabled = !item.enabled();
            let danger = item.danger;
            let color = if danger { p.minus } else { p.ink };
            let separator = !compact && i > 0 && item.separator;
            let submenu = matches!(item.target, Target::Submenu(_));
            let line = row()
                .relative()
                .w_full()
                .h(metrics.row(entry, compact))
                .px(px(10.))
                .gap(px(9.))
                .rounded(px(13.))
                .when(!disabled && i == active, |d| {
                    d.bg(p.shade(if p.dark { 34 } else { 19 }))
                })
                .when_some(entry.icon.filter(|_| !compact), |d, g| {
                    d.child(icon(g, 17., color))
                })
                .child(
                    col()
                        .flex_1()
                        .min_w_0()
                        .gap(px(1.))
                        .child(
                            text(entry.label.clone(), 14., color)
                                .when(compact, |d| d.text_center())
                                .truncate(),
                        )
                        .when_some(entry.detail.clone(), |d, t| {
                            d.child(text(t, 12., p.muted).truncate())
                        }),
                )
                .when(entry.checked, |d| d.child(icon(Symbol::Check, 16., p.blue)))
                .when(submenu, |d| {
                    d.child(icon(Symbol::ChevronRight, 15., p.muted))
                })
                .id(("command", i))
                .role(Role::MenuItem)
                .aria_label(entry.label.clone())
                .aria_selected(!disabled && i == active)
                .when(disabled, |d| d.opacity(0.42))
                .when(!disabled, |d| {
                    d.cursor_pointer()
                        .on_mouse_move(w.listener_for(state, move |s, _, _, cx| {
                            if s.hot != i {
                                s.hot = i;
                                cx.notify()
                            }
                        }))
                        .on_mouse_down(MouseButton::Left, |_, w, cx| {
                            w.prevent_default();
                            cx.stop_propagation()
                        })
                        .on_click(w.listener_for(state, move |s, _, w, cx| {
                            s.apply(i, &item, &click, w, cx);
                            cx.stop_propagation()
                        }))
                })
                .a11y_disabled(disabled);
            list = list.child(
                col()
                    .flex_shrink_0()
                    .when_else(compact, |d| d.flex_1().min_w_0(), |d| d.w_full())
                    .when(separator, |d| {
                        d.child(
                            div()
                                .mx(px(10.))
                                .my(metrics.gap)
                                .h(metrics.rule)
                                .bg(p.shade(32)),
                        )
                    })
                    .child(line),
            );
        }
        #[cfg(feature = "capture")]
        let list = {
            let handle = s.scroll.clone();
            list.on_children_prepainted(move |_, _, cx| {
                crate::capture::record_scroll(&format!("{id}-items"), &handle, cx)
            })
        };
        let keys = entries.to_vec();
        let rows = list
            .id((ElementId::from(id), "rows"))
            .w_full()
            .min_h_0()
            .flex_1()
            .overflow_y_scroll()
            .track_scroll(&s.scroll);
        let body = col()
            .w(width)
            .h(height)
            .flex_shrink_0()
            .p(metrics.pad)
            .when_some(back, |d, title| {
                d.child(
                    row()
                        .gap(px(6.))
                        .px(px(8.))
                        .h(metrics.plain)
                        .flex_shrink_0()
                        .child(icon(Symbol::ChevronLeft, 17., p.blue))
                        .child(bold(title.clone(), 14., p.ink).truncate())
                        .id((id, 1usize))
                        .cursor_pointer()
                        .role(Role::MenuItem)
                        .aria_label(title.clone())
                        .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
                        .on_click(w.listener_for(state, |s, _, _, cx| s.back(cx))),
                )
            })
            .child(rows)
            .opacity((progress * 2. - 0.68).clamp(0., 1.));
        let panel = col()
            .absolute()
            .left(x)
            .top(y)
            .w(dwidth)
            .h(dh)
            .occlude()
            .rounded(if p.glass {
                lens::radius(frame)
            } else {
                px(10.)
            })
            .shadow(lens::shadow(p, frame))
            .overflow_hidden()
            .when_else(
                p.glass,
                |d| d.child(lens::surface(p, frame, 0.)),
                |d| d.bg(rgb(p.sheet)).border_1().border_color(p.stroke()),
            )
            .child(body)
            .opacity((progress * 2.).clamp(0., 1.))
            .on_mouse_move(|_, w, _| w.refresh());
        let veil = div()
            .absolute()
            .inset_0()
            .id((id, 2usize))
            .when(!s.headings.is_empty(), |d| {
                d.on_mouse_move(w.listener_for(state, |s, e: &MouseMoveEvent, _, cx| {
                    if s.open
                        && let Some(i) = s.heading_at(e.position)
                        && i != s.root
                    {
                        s.switch(i, cx)
                    }
                }))
            })
            .on_mouse_down(
                MouseButton::Left,
                w.listener_for(state, |s, e: &MouseDownEvent, w, cx| {
                    if e.button == MouseButton::Left
                        && let Some(i) = s.heading_at(e.position)
                        && i != s.root
                    {
                        s.switch(i, cx)
                    } else {
                        s.close(w, cx);
                    }
                    w.prevent_default();
                    cx.stop_propagation()
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                w.listener_for(state, |s, _, w, cx| {
                    s.close(w, cx);
                    w.prevent_default();
                    cx.stop_propagation()
                }),
            );
        let overlay = div()
            .absolute()
            .inset_0()
            .occlude()
            .id((id, 3usize))
            .role(Role::Menu)
            .aria_label(label)
            .track_focus(&s.focus)
            .child(veil)
            .child(panel)
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .on_key_down(w.listener_for(state, move |s, e, w, cx| {
                s.hot = s.hot.min(keys.len() - 1);
                s.key(e, &keys, compact, &run, w, cx)
            }))
            .focus_trap((ElementId::from(id), "overlay"), &s.focus);
        host.child(super::presentation::window_layer(overlay, w))
    }
}

// GPUI snaps each box independently. Snapping the sum instead creates a
// spurious scroll range even when the window can fit all of the commands.
struct Metrics {
    plain: Pixels,
    detail: Pixels,
    pad: Pixels,
    gap: Pixels,
    rule: Pixels,
}

impl Metrics {
    fn new(snap: impl Fn(Pixels) -> Pixels) -> Self {
        Self {
            plain: snap(px(39.)),
            detail: snap(px(52.)),
            pad: snap(px(6.)),
            gap: snap(px(4.)),
            rule: snap(px(1.)),
        }
    }

    fn row<T>(&self, item: &MenuCommand<T>, compact: bool) -> Pixels {
        if !compact && item.detail.is_some() {
            self.detail
        } else {
            self.plain
        }
    }

    fn height<T>(&self, items: &[MenuCommand<T>], compact: bool, back: bool) -> Pixels {
        let mut height = self.pad * 2.;
        if back {
            height += self.plain;
        }
        if compact {
            return height + self.plain;
        }
        for (index, item) in items.iter().enumerate() {
            height += self.row(item, false);
            if index > 0 && item.separator {
                height += self.gap * 2. + self.rule;
            }
        }
        height
    }
}

use gpui::component::input::InputState;
#[derive(Clone, Copy)]
enum Edit {
    Cut,
    Copy,
    Paste,
    All,
}
/// A compact editing menu for a single-line native text field. Create its
/// InputState with `.context_menu(false)` to avoid two menus on right-click.
/// Copy and Cut are absent when the field is masked.
#[derive(gpui::IntoElement)]
pub struct EditMenu {
    id: &'static str,
    label: SharedString,
    field: Entity<InputState>,
    target: AnyElement,
    titles: [SharedString; 4],
}
impl EditMenu {
    pub fn new(
        id: &'static str,
        label: impl Into<SharedString>,
        field: &Entity<InputState>,
        target: impl IntoElement,
    ) -> Self {
        Self {
            id,
            label: label.into(),
            field: field.clone(),
            target: target.into_any_element(),
            titles: [
                "Cut".into(),
                "Copy".into(),
                "Paste".into(),
                "Select All".into(),
            ],
        }
    }
    pub fn labels(mut self, titles: [SharedString; 4]) -> Self {
        self.titles = titles;
        self
    }
}
impl RenderOnce for EditMenu {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        use gpui::base::input;
        let field = self.field;
        let s = field.read(cx);
        let editor = field.clone();
        let mut commands = vec![];
        let [cut, copy, paste, all] = self.titles;
        let caps = s.presentation();
        if !caps.is_disabled() {
            if !s.selected_range().is_empty() && !caps.is_masked() {
                if s.is_editable() {
                    commands.push(MenuCommand::new(cut, Edit::Cut));
                }
                commands.push(MenuCommand::new(copy, Edit::Copy));
            }
            if s.is_editable() {
                commands.push(MenuCommand::new(paste, Edit::Paste));
            }
            if !s.value().is_empty() {
                commands.push(MenuCommand::new(all, Edit::All));
            }
        }
        let mut menu = ContextMenu::new(
            self.id,
            self.label,
            self.target,
            commands,
            move |action, w, cx| {
                let focus = field.focus_handle(cx);
                match action {
                    Edit::Cut => focus.dispatch_action(&input::Cut, w, cx),
                    Edit::Copy => focus.dispatch_action(&input::Copy, w, cx),
                    Edit::Paste => focus.dispatch_action(&input::Paste, w, cx),
                    Edit::All => focus.dispatch_action(&input::SelectAll, w, cx),
                }
            },
        );
        menu.editor = Some(editor);
        menu.compact = true;
        menu
    }
}
#[cfg(test)]
mod tests {
    use super::{
        MenuCommand, Metrics, level, next_enabled, origin, point, px, repair_selection, size,
    };

    #[test]
    fn reveal_a_distant_enabled_command_once_and_leave_disabled_levels_alone() {
        let mut items = (0..11)
            .map(|i| MenuCommand::new("Command", i).disabled(i < 10))
            .collect::<Vec<_>>();
        let mut hot = 0;
        assert_eq!(repair_selection(&items, &mut hot), Some(10));
        assert_eq!(hot, 10);
        assert_eq!(repair_selection(&items, &mut hot), None);
        items[10] = MenuCommand::submenu("Empty", []);
        assert_eq!(repair_selection(&items, &mut hot), None);
        assert_eq!(hot, 0);
        assert!(!items[hot].enabled());
        items[7] = MenuCommand::new("Available", 7);
        assert_eq!(repair_selection(&items, &mut hot), Some(7));
        items[1] = MenuCommand::new("First", 1);
        assert_eq!(repair_selection(&items[..4], &mut hot), Some(1));
        assert_eq!(repair_selection(&items[..0], &mut hot), None);
    }

    #[test]
    fn popup_height_counts_snapped_rows_insets_separators_and_back_button() {
        let rows = vec![MenuCommand::new("Command", ()); 10];
        let nested = [
            MenuCommand::new("First", ()).separated(),
            MenuCommand::new("Second", ()).detail("Detail").separated(),
        ];
        for (scale, plain, submenu, compact) in [
            (1.0_f32, 402., 151., 51.),
            (1.25, 504., 188., 63.),
            (1.5, 598., 225., 76.),
            (1.75, 700., 263., 88.),
            (2., 804., 302., 102.),
        ] {
            // GPUI rounds exact half pixels toward zero.
            let metrics = Metrics::new(|v| px((f32::from(v) * scale - 0.5).ceil() / scale));
            for (height, expected) in [
                (metrics.height(&rows, false, false), plain),
                (metrics.height(&nested, false, true), submenu),
                (metrics.height(&rows, true, false), compact),
            ] {
                assert!((f32::from(height) * scale - expected).abs() < 0.001);
            }
        }
    }
    #[test]
    fn unavailable_commands_do_not_capture_keyboard_selection() {
        let items = [
            MenuCommand::new("Undo", 0).disabled(true),
            MenuCommand::new("Redo", 1),
            MenuCommand::submenu("More", []),
            MenuCommand::new("Cut", 2),
        ];
        assert_eq!(next_enabled(&items, 0, false), Some(1));
        assert_eq!(next_enabled(&items, 0, true), Some(3));
        assert_eq!(next_enabled(&items, 2, false), Some(3));
        assert_eq!(next_enabled(&items[0..1], 0, true), None);
        assert_eq!(next_enabled(&items[0..0], 0, true), None);
        assert!(level(&items, &[2]).is_none());
    }
    #[test]
    fn edge_placement_and_invalidated_path() {
        let screen = size(px(760.), px(560.));
        let q = origin(point(px(758.), px(558.)), screen, px(250.), px(218.), false);
        assert!(q.x <= px(500.) && q.y <= px(332.));
        let items = [MenuCommand::submenu("More", [MenuCommand::new("One", 1)])];
        assert!(level(&items, &[0]).is_some());
        assert!(level(&items, &[0, 0]).is_none());
        assert!(level(&items, &[8]).is_none());
    }
}
