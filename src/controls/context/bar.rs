//! In-window commands for applications that don't install a system menu.
//! The shared overlay keeps submenus and arrow-key navigation consistent.
use super::*;

impl State {
    pub(super) fn heading_at(&self, at: Point<Pixels>) -> Option<usize> {
        self.headings.iter().position(|r| r.contains(&at))
    }
    pub(super) fn switch(&mut self, root: usize, cx: &mut Context<Self>) {
        let Some(b) = self.headings.get(root) else {
            return;
        };
        self.root = root;
        self.origin = point(b.left(), b.bottom());
        self.hot = 0;
        self.path.clear();
        self.scroll.set_offset(Default::default());
        cx.notify();
    }
    fn open_heading(&mut self, root: usize, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(b) = self.headings.get(root) {
            self.show(Some(point(b.left(), b.bottom())), None, w, cx);
            self.switch(root, cx)
        }
    }
    fn bar_key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let n = self.headings.len();
        if n == 0 || self.open {
            return;
        }
        match e.keystroke.key.as_str() {
            "left" => self.root = (self.root + n - 1) % n,
            "right" => self.root = (self.root + 1) % n,
            "home" => self.root = 0,
            "end" => self.root = n - 1,
            "enter" | "space" | "down" if !e.is_held => self.open_heading(self.root, w, cx),
            _ => return,
        }
        w.prevent_default();
        cx.stop_propagation();
        cx.notify()
    }
}

#[derive(gpui::IntoElement)]
pub struct MenuBar<T: Clone + 'static> {
    id: &'static str,
    label: SharedString,
    groups: Vec<(SharedString, Vec<MenuCommand<T>>)>,
    run: Handler<T>,
}
impl<T: Clone + 'static> MenuBar<T> {
    /// Give the group one tab stop. Use arrow keys to switch headings. The
    /// application owns command handling, shortcuts and the state of each item.
    pub fn new(
        id: &'static str,
        label: impl Into<SharedString>,
        run: impl Fn(&T, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            label: label.into(),
            groups: Vec::new(),
            run: Rc::new(run),
        }
    }
    /// Keep titles short and stable. Empty menus are omitted.
    pub fn menu(
        mut self,
        title: impl Into<SharedString>,
        items: impl IntoIterator<Item = MenuCommand<T>>,
    ) -> Self {
        let items = items.into_iter().collect::<Vec<_>>();
        if !items.is_empty() {
            self.groups.push((title.into(), items))
        }
        self
    }
}
impl<T: Clone + 'static> RenderOnce for MenuBar<T> {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            label,
            mut groups,
            run,
        } = self;
        let p = Palette::get(cx);
        let state = w.use_keyed_state((ElementId::from(id), "menu-bar"), cx, State::new);
        if groups.is_empty() {
            if state.read(cx).open {
                state.update(cx, |s, cx| s.close(w, cx));
            }
            return div();
        }
        if state.read(cx).root >= groups.len() {
            state.update(cx, |s, cx| {
                s.close(w, cx);
                s.root = 0;
                s.path.clear();
            });
        }
        let s = state.read(cx);
        let root = s.root;
        let selected = s.open || (s.button.is_focused(w) && w.last_input_was_keyboard());
        let mut strip = row().gap(px(2.)).flex_wrap();
        for (i, (heading, _)) in groups.iter().enumerate() {
            let current = i == root && selected;
            let expanded = i == root && s.open;
            strip = strip.child(
                row()
                    .relative()
                    .rounded(px(11.))
                    .h(px(32.))
                    .px(px(11.))
                    .when(current, |d| d.bg(p.shade(if p.dark { 34 } else { 19 })))
                    .child(text(heading.clone(), 14., p.ink).font_weight(FontWeight::MEDIUM))
                    .id((id, i))
                    .role(Role::MenuItem)
                    .aria_label(heading.clone())
                    .aria_expanded(expanded)
                    .cursor_pointer()
                    .hover(move |d| d.bg(p.shade(if p.dark { 34 } else { 19 })))
                    .on_mouse_down(
                        MouseButton::Left,
                        w.listener_for(&state, move |s, _, w, cx| {
                            s.open_heading(i, w, cx);
                            w.prevent_default();
                            cx.stop_propagation()
                        }),
                    )
                    .on_click(w.listener_for(&state, move |s, e: &ClickEvent, w, cx| {
                        if !matches!(e, ClickEvent::Mouse(_)) {
                            s.open_heading(i, w, cx);
                            cx.stop_propagation()
                        }
                    })),
            )
        }
        let positions = state.clone();
        let bar = strip
            .on_children_prepainted(move |b, _, cx| {
                #[cfg(feature = "capture")]
                crate::capture::record(id, &b, cx);
                positions.update(cx, |s, _| {
                    if s.headings.as_slice() != &b[..] {
                        s.headings = b.to_vec();
                    }
                })
            })
            .p(px(3.))
            .rounded(px(16.))
            .id(id)
            .role(Role::MenuBar)
            .aria_label(label)
            .track_focus(&s.button)
            .focus_visible(move |d| d.shadow(focus_ring(p.blue)))
            .on_key_down(w.listener_for(&state, State::bar_key));
        let (label, commands) = groups.swap_remove(root);
        PopupMenu {
            id,
            label,
            commands,
            run,
            compact: false,
        }
        .render(div().relative().child(bar), &state, w, cx)
    }
}
