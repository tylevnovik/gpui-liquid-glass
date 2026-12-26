//! Navigation switches destinations. Toolbars dispatch commands. The same
//! tab gesture and lens implementation drives icons, labels and badges.
use super::*;
mod compact_path;
pub use compact_path::CompactPath;
mod minimized;
use crate::surfaces::metrics::{SEGMENT_INSET, TAB_INSET};
use crate::{Choice, action_menu};
pub use minimized::ScrollingTabBar;

pub struct TabItem<T> {
    icon: Symbol,
    title: SharedString,
    action: T,
    badge: Option<SharedString>,
}
impl<T> TabItem<T> {
    pub fn new(icon: Symbol, title: impl Into<SharedString>, action: T) -> Self {
        Self {
            icon,
            title: title.into(),
            action,
            badge: None,
        }
    }
    pub fn badge(mut self, value: impl Into<SharedString>) -> Self {
        self.badge = Some(value.into());
        self
    }
}

/// A floating destination switcher. Use `inline` for a wide, short strip.
pub struct TabBar<T> {
    id: &'static str,
    items: Vec<TabItem<T>>,
    active: usize,
    inline: bool,
}
impl<T: 'static> TabBar<T> {
    fn inset(&self) -> f32 {
        if self.inline {
            SEGMENT_INSET
        } else {
            TAB_INSET
        }
    }
    fn height(&self) -> f32 {
        if self.inline { 48. } else { 65. }
    }
    pub fn new(
        id: &'static str,
        items: impl IntoIterator<Item = TabItem<T>>,
        active: usize,
    ) -> Self {
        Self {
            id,
            items: items.into_iter().collect(),
            active,
            inline: false,
        }
    }
    pub fn inline(mut self, inline: bool) -> Self {
        self.inline = inline;
        self
    }
    pub fn build(self, p: Palette, choose: impl Fn(&T, &mut Window, &mut App) + 'static) -> Tabs {
        self.build_content(p, Rc::new(choose), true)
    }
    fn build_content(self, p: Palette, choose: Handler<T>, chrome: bool) -> Tabs {
        let inline = self.inline;
        let radius = p.radius(6. + self.inset(), self.height() * 0.5);
        let group = row()
            .w_full()
            .h(px(self.height()))
            .p(px(self.inset()))
            .rounded(radius)
            .when(chrome, |g| {
                g.glass_surface(p, Glass::Regular, radius, p.sheet_fill())
                    .shadow(p.floating_shadow(true))
            });
        let mut bar = Tabs::new(self.id, group).tinted();
        for (i, item) in self.items.into_iter().enumerate() {
            let on = i == self.active;
            let foreground = if on { p.blue } else { p.ink };
            let choose = choose.clone();
            let label = match &item.badge {
                Some(b) => format!("{} · {}", item.title, b),
                None => item.title.to_string(),
            };
            let sym = div()
                .relative()
                .child(
                    icon(item.icon, if inline { 19. } else { 23. }, foreground).with_spring(
                        "symbol",
                        motion::marker(if on { 1. } else { 0. }),
                        |d, t| d.relative().top(px(-12. * t * (1. - t))),
                    ),
                )
                .when_some(item.badge, |d, count| {
                    d.child(
                        row()
                            .absolute()
                            .top(px(-6.))
                            .left(px(14.))
                            .h(px(17.))
                            .min_w(px(17.))
                            .px(px(4.))
                            .rounded_full()
                            .justify_center()
                            .bg(rgb(0xe02938))
                            .child(bold(count, 10., 0xffffff).whitespace_nowrap()),
                    )
                });
            let cell = if inline { row() } else { col().items_center() };
            bar.item(
                on,
                cell.flex_1()
                    .min_w_0()
                    .h_full()
                    .gap(px(if inline { 9. } else { 2. }))
                    .justify_center()
                    .px(px(4.))
                    .id(("destination", i))
                    .aria_label(label)
                    .child(sym)
                    .child(
                        text(item.title, if inline { 13. } else { 11.5 }, foreground)
                            .font_weight(if on {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::MEDIUM
                            })
                            .truncate(),
                    ),
                move |_, w, cx| choose(&item.action, w, cx),
            );
        }
        bar
    }
}

pub struct BarAction<T> {
    pub(super) key: &'static str,
    pub(super) title: &'static str,
    pub(super) icon: Symbol,
    pub(super) action: T,
    pub(super) selected: bool,
    pub(super) disabled: bool,
    priority: i16,
}
impl<T> BarAction<T> {
    pub fn new(key: &'static str, icon: Symbol, title: &'static str, action: T) -> Self {
        Self {
            key,
            title,
            icon,
            action,
            selected: false,
            disabled: false,
            priority: 0,
        }
    }
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    /// Higher values stay visible longer in a toolbar. Equal priorities
    /// preserve declaration order. The default is zero.
    pub fn priority(mut self, priority: i16) -> Self {
        self.priority = priority;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Actions stay in source order. Extra commands stay keyboard accessible in
/// the trailing menu. Use the actual available width of this group.
pub struct Toolbar<T> {
    id: &'static str,
    items: Vec<BarAction<T>>,
    more: &'static str,
    scroll: Option<ScrollHandle>,
}
impl<T: Clone + 'static> Toolbar<T> {
    pub fn new(id: &'static str, items: impl IntoIterator<Item = BarAction<T>>) -> Self {
        Self {
            id,
            items: items.into_iter().collect(),
            more: "More",
            scroll: None,
        }
    }
    pub fn more_label(mut self, title: &'static str) -> Self {
        self.more = title;
        self
    }
    pub fn track_scroll(mut self, scroll: &ScrollHandle) -> Self {
        self.scroll = Some(scroll.clone());
        self
    }
    pub fn build(
        self,
        p: Palette,
        width: f32,
        run: impl Fn(&T, &mut Window, &mut App) + 'static,
    ) -> Div {
        let run = Rc::new(run);
        let mask = self.visible_mask(width);
        let (visible, extra): (Vec<_>, Vec<_>) = self
            .items
            .into_iter()
            .enumerate()
            .partition(|(i, _)| mask[*i]);
        let mut controls = crate::surfaces::toolbar(p);
        for (_, item) in visible {
            let click = run.clone();
            let cell = if item.disabled {
                row().id(item.key).role(Role::Button).opacity(0.38)
            } else {
                tap(item.key)
                    .relative()
                    .on_click(move |_, w, cx| click(&item.action, w, cx))
            };
            controls = controls.child(
                cell.aria_label(item.title)
                    .size(px(34.))
                    .rounded_full()
                    .when(!item.disabled, |d| d.with_feedback(p.feedback()))
                    .justify_center()
                    .when(item.selected, |d| {
                        d.bg(tint(p.blue, 28)).aria_selected(true)
                    })
                    .child(icon(
                        item.icon,
                        18.,
                        if item.selected { p.blue } else { p.ink },
                    ))
                    .tooltip(move |w, cx| {
                        gpui::component::tooltip::Tooltip::new(item.title).build(w, cx)
                    })
                    .a11y_disabled(item.disabled),
            );
        }
        if !extra.is_empty() {
            let choices = extra
                .into_iter()
                .map(|(_, item)| {
                    if item.disabled {
                        Choice::disabled(item.title.into())
                    } else {
                        Choice::new(item.title, item.selected, item.action)
                    }
                })
                .collect();
            let mut menu = action_menu(
                format!("{}-more", self.id),
                self.more,
                choices,
                move |a, w, cx| run(a, w, cx),
            )
            .top_inset(56.);
            if let Some(scroll) = self.scroll {
                menu = menu.track_scroll(&scroll);
            }
            controls = controls.child(menu);
        }
        targets(self.id, controls)
    }
    fn visible_mask(&self, width: f32) -> Vec<bool> {
        let n = self.visible(width);
        let mut mask = vec![n == self.items.len(); self.items.len()];
        if n < self.items.len() && n > 0 {
            let mut order = (0..self.items.len()).collect::<Vec<_>>();
            order.sort_by_key(|&i| std::cmp::Reverse(self.items[i].priority));
            for i in order.into_iter().take(n) {
                mask[i] = true;
            }
        }
        mask
    }
    fn visible(&self, width: f32) -> usize {
        let capacity = ((width - 10.) / 37.).floor() as usize;
        if self.items.len() <= capacity {
            return self.items.len();
        }
        let menu_width = 48. + self.more.chars().count() as f32 * 9.;
        (((width - menu_width - 10.) / 37.).floor() as usize).min(self.items.len())
    }
}

/// Pin above scrolling content. `collapse` is 0 for a large title, 1 for a
/// compact one. Equal outer columns keep the small title optically centered.
pub struct NavigationBar {
    title: SharedString,
    collapse: f32,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
}
impl NavigationBar {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            collapse: 1.,
            leading: None,
            trailing: None,
        }
    }
    pub fn collapse(mut self, progress: f32) -> Self {
        self.collapse = fraction(progress);
        self
    }
    pub fn leading(mut self, element: impl IntoElement) -> Self {
        self.leading = Some(element.into_any_element());
        self
    }
    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }
    pub fn build(self, p: Palette) -> Div {
        let compact = ((self.collapse - 0.45) / 0.55).clamp(0., 1.);
        let expanded = 1. - self.collapse;
        col()
            .w_full()
            .flex_shrink_0()
            .child(
                row()
                    .h(px(48.))
                    .gap(px(9.))
                    .child(row().flex_1().children(self.leading))
                    .child(
                        bold(self.title.clone(), 16., p.ink)
                            .max_w(relative(0.45))
                            .truncate()
                            .opacity(compact),
                    )
                    .child(row().flex_1().justify_end().children(self.trailing)),
            )
            .when(expanded > 0., |d| {
                d.child(
                    col()
                        .h(px(48. * expanded))
                        .justify_end()
                        .overflow_hidden()
                        .child(
                            bold(self.title, 29., p.ink)
                                .line_height(px(40.))
                                .pl(px(5.))
                                .truncate()
                                .opacity(1. - compact),
                        ),
                )
            })
    }
}

/// Application-defined breadcrumb destinations. The current item is text.
pub fn path_control<T: 'static>(
    id: &'static str,
    p: Palette,
    parts: impl IntoIterator<Item = (SharedString, T)>,
    open: impl Fn(&T, &mut Window, &mut App) + 'static,
) -> Div {
    let parts = parts.into_iter().collect::<Vec<_>>();
    let n = parts.len();
    let open = Rc::new(open);
    let mut path = row().flex_wrap().gap(px(3.));
    for (i, (name, value)) in parts.into_iter().enumerate() {
        if i + 1 == n {
            path = path.child(bold(name, 13.5, p.ink).truncate().pl(px(6.)));
        } else {
            let open = open.clone();
            path = path
                .child(
                    tap((id, i))
                        .relative()
                        .aria_label(name.clone())
                        .px(px(7.))
                        .h(px(30.))
                        .rounded_full()
                        .with_feedback(p.feedback())
                        .child(text(name, 13.5, p.blue).truncate())
                        .on_click(move |_, w, cx| open(&value, w, cx)),
                )
                .child(icon(Symbol::ChevronRight, 13., p.muted));
        }
    }
    targets(id, path)
}

#[cfg(test)]
mod tests {
    use super::{BarAction, Symbol, Toolbar};
    #[test]
    fn priority_only_changes_which_items_overflow() {
        let t = Toolbar::new(
            "tools",
            [0, 0, -3, 8, 2].into_iter().map(|priority| {
                BarAction::new("example", Symbol::Plus, "Add", ()).priority(priority)
            }),
        );
        assert_eq!(t.visible_mask(180.), [false, false, false, true, true]);
        assert_eq!(t.visible_mask(140.), [false, false, false, true, false]);
        assert_eq!(t.visible_mask(201.), [true; 5]);
        assert_eq!(t.visible_mask(5.), [false; 5]);
    }
    #[test]
    fn toolbar_reserves_the_overflow_slot() {
        let t = Toolbar::new(
            "tools",
            (0..5).map(|i| BarAction::new("example", Symbol::Plus, "Add", i)),
        );
        assert_eq!(t.visible(500.), 5);
        assert_eq!(t.visible(40.), 0);
        assert!(t.visible(180.) <= 2);
    }
}
