//! Small collections and outlines. Items own their content, the host owns
//! selection. Use a virtual list or a paged data source for large datasets.
use super::*;
mod columns;
pub use columns::ColumnView;
use std::collections::BTreeSet;

struct ItemState {
    focus: FocusHandle,
    selected: Slide,
    open: Slide,
}
struct Item {
    focus: FocusHandle,
    t: f32,
    angle: f32,
}
fn item(
    id: &'static str,
    key: &SharedString,
    selected: bool,
    open: bool,
    stop: bool,
    w: &mut Window,
    cx: &mut App,
) -> Item {
    let state = w.use_keyed_state((ElementId::from(id), key.clone()), cx, |_, cx| ItemState {
        focus: cx.focus_handle(),
        selected: Slide::default(),
        open: Slide::default(),
    });
    state.update(cx, |s, cx| Item {
        focus: s.focus.clone().tab_stop(stop),
        t: s.selected.level(selected, w, cx),
        angle: s.open.level(open, w, cx),
    })
}
fn step(index: usize, key: &str, cols: usize, len: usize) -> Option<usize> {
    if len == 0 || cols == 0 {
        return None;
    }
    Some(match key {
        "left" => index.saturating_sub(1),
        "right" => (index + 1).min(len - 1),
        "up" => index.saturating_sub(cols),
        "down" => (index + cols).min(len - 1),
        "home" => 0,
        "end" => len - 1,
        _ => return None,
    })
}

pub struct CollectionItem {
    key: SharedString,
    title: SharedString,
    content: AnyElement,
    selected: bool,
}
impl CollectionItem {
    pub fn key(&self) -> &SharedString {
        &self.key
    }
    pub fn new(
        key: impl Into<SharedString>,
        title: impl Into<SharedString>,
        content: impl IntoElement,
    ) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            content: content.into_any_element(),
            selected: false,
        }
    }
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollectionEvent {
    pub key: SharedString,
    pub extend: bool,
    pub toggle: bool,
}
impl CollectionEvent {
    fn new(key: &SharedString, m: Modifiers) -> Self {
        Self {
            key: key.clone(),
            extend: m.shift,
            toggle: m.platform || m.control,
        }
    }
}
/// Optional multi-selection model. Ranges use the current visual order.
/// Keep keys independent of positions and refresh the order after sorting.
#[derive(Clone, Debug, Default)]
pub struct Selection {
    anchor: Option<SharedString>,
    keys: BTreeSet<SharedString>,
}
impl Selection {
    pub fn contains(&self, key: &str) -> bool {
        self.keys.contains(key)
    }
    pub fn keys(&self) -> impl Iterator<Item = &SharedString> {
        self.keys.iter()
    }
    pub fn clear(&mut self) {
        self.keys.clear();
        self.anchor = None
    }
    pub fn apply(&mut self, event: &CollectionEvent, order: &[impl AsRef<str>]) {
        let find = |key: &SharedString| order.iter().position(|s| s.as_ref() == key.as_str());
        let Some(i) = find(&event.key) else { return };
        if !event.toggle {
            self.keys.clear()
        }
        if event.extend
            && let Some(start) = self.anchor.as_ref().and_then(find)
        {
            for key in &order[i.min(start)..=i.max(start)] {
                self.keys.insert(key.as_ref().to_owned().into());
            }
        } else {
            self.anchor = Some(event.key.clone());
            if !event.toggle || !self.keys.remove(&event.key) {
                self.keys.insert(event.key.clone());
            }
        }
    }
}
#[derive(gpui::IntoElement)]
pub struct CollectionView {
    id: &'static str,
    title: SharedString,
    items: Vec<CollectionItem>,
    cols: usize,
    change: Handler<CollectionEvent>,
}
const SPACE: f32 = 12.;
impl CollectionView {
    pub fn new(
        id: &'static str,
        title: impl Into<SharedString>,
        items: impl IntoIterator<Item = CollectionItem>,
        change: impl Fn(&CollectionEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            title: title.into(),
            items: items.into_iter().collect(),
            cols: 3,
            change: Rc::new(change),
        }
    }
    pub fn columns(mut self, cols: usize) -> Self {
        self.cols = cols.clamp(1, 128);
        self
    }
    /// Choose a whole number of equal cells with a 12-point gutter.
    pub fn adaptive(self, width: f32, min_width: f32) -> Self {
        self.columns(((width + SPACE) / (min_width.max(1.) + SPACE)) as usize)
    }
}
impl RenderOnce for CollectionView {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            title,
            items,
            cols,
            change,
        } = self;
        let p = Palette::get(cx);
        let n = items.len();
        let stop = items.iter().position(|r| r.selected).unwrap_or(0);
        let states = items
            .iter()
            .enumerate()
            .map(|(i, cell)| item(id, &cell.key, cell.selected, false, i == stop, w, cx))
            .collect::<Vec<_>>();
        let places = Rc::new(
            items
                .iter()
                .zip(&states)
                .map(|(cell, s)| (cell.key.clone(), s.focus.clone()))
                .collect::<Vec<_>>(),
        );
        let grid = div()
            .w_full()
            .grid()
            .grid_cols(cols as u16)
            .gap(px(SPACE))
            .children(
                items
                    .into_iter()
                    .zip(states)
                    .enumerate()
                    .map(|(i, (cell, state))| {
                        let click = change.clone();
                        let keys = change.clone();
                        let destinations = places.clone();
                        let opacity = state.t;
                        let CollectionItem {
                            key,
                            title,
                            content,
                            selected,
                        } = cell;
                        col()
                            .min_w_0()
                            .relative()
                            .gap(px(8.))
                            .p(px(5.))
                            .pb(px(8.))
                            .rounded(p.radius(8., 19.))
                            .bg(tint(p.blue, (opacity * 30.) as u8))
                            .id((ElementId::from(id), key.clone()))
                            .track_focus(&state.focus)
                            .role(Role::GridCell)
                            .aria_label(title.clone())
                            .aria_selected(selected)
                            .cursor_pointer()
                            .focus_visible(move |s| s.shadow(focus_ring(p.blue)))
                            .with_feedback(p.row_feedback())
                            .child(
                                div()
                                    .relative()
                                    .w_full()
                                    .rounded(p.radius(6., 14.))
                                    .overflow_hidden()
                                    .child(content)
                                    .when(opacity > 0., |d| {
                                        d.child(
                                            row()
                                                .absolute()
                                                .right(px(7.))
                                                .top(px(7.))
                                                .justify_center()
                                                .size(px(22.))
                                                .rounded_full()
                                                .opacity(opacity)
                                                .border_2()
                                                .border_color(rgb(0xffffff))
                                                .bg(p.action_fill())
                                                .child(icon(Symbol::Check, 14., p.on_accent())),
                                        )
                                    }),
                            )
                            .child(
                                text(title, 14., if selected { p.blue } else { p.ink })
                                    .text_center()
                                    .truncate(),
                            )
                            .on_click(move |e, w, cx| {
                                click(&CollectionEvent::new(&key, e.modifiers()), w, cx)
                            })
                            .on_key_down(move |e, w, cx| {
                                if let Some(dest) = step(i, &e.keystroke.key, cols, n) {
                                    let (key, focus) = &destinations[dest];
                                    if i != dest {
                                        focus.focus(w, cx);
                                        keys(
                                            &CollectionEvent::new(key, e.keystroke.modifiers),
                                            w,
                                            cx,
                                        )
                                    }
                                    w.prevent_default();
                                    cx.stop_propagation()
                                }
                            })
                    }),
            );
        targets(id, grid).id(id).role(Role::Grid).aria_label(title)
    }
}

/// An outline row. A nonempty child list makes it a branch. The view keeps
/// expanded and selected keys and supplies them again on the next render.
pub struct OutlineItem {
    key: SharedString,
    title: SharedString,
    glyph: Symbol,
    children: Vec<OutlineItem>,
    expanded: bool,
    selected: bool,
    detail: Option<SharedString>,
}
impl OutlineItem {
    pub fn new(
        key: impl Into<SharedString>,
        title: impl Into<SharedString>,
        glyph: Symbol,
    ) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            glyph,
            children: vec![],
            expanded: false,
            selected: false,
            detail: None,
        }
    }
    pub fn children(mut self, open: bool, items: impl IntoIterator<Item = Self>) -> Self {
        self.children = items.into_iter().collect();
        self.expanded = open;
        self
    }
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutlineEvent {
    Select(SharedString),
    Expand(SharedString, bool),
}
#[derive(gpui::IntoElement)]
pub struct OutlineView {
    id: &'static str,
    title: SharedString,
    roots: Vec<OutlineItem>,
    change: Handler<OutlineEvent>,
}
impl OutlineView {
    pub fn new(
        id: &'static str,
        title: impl Into<SharedString>,
        items: impl IntoIterator<Item = OutlineItem>,
        change: impl Fn(&OutlineEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            title: title.into(),
            roots: items.into_iter().collect(),
            change: Rc::new(change),
        }
    }
}
struct Entry<'a> {
    item: &'a OutlineItem,
    parent: Option<usize>,
    depth: usize,
}
fn flatten<'a>(
    roots: &'a [OutlineItem],
    parent: Option<usize>,
    depth: usize,
    out: &mut Vec<Entry<'a>>,
) {
    for item in roots {
        let pos = out.len();
        out.push(Entry {
            item,
            parent,
            depth,
        });
        if item.expanded {
            flatten(&item.children, Some(pos), depth + 1, out)
        }
    }
}

impl RenderOnce for OutlineView {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            title,
            roots,
            change,
        } = self;
        let p = Palette::get(cx);
        let mut rows = vec![];
        flatten(&roots, None, 0, &mut rows);
        let n = rows.len();
        let stop = rows.iter().position(|r| r.item.selected).unwrap_or(0);
        let states = rows
            .iter()
            .enumerate()
            .map(|(i, r)| {
                item(
                    id,
                    &r.item.key,
                    r.item.selected,
                    r.item.expanded,
                    i == stop,
                    w,
                    cx,
                )
            })
            .collect::<Vec<_>>();
        let map = Rc::new(
            rows.iter()
                .zip(&states)
                .map(|(r, s)| (r.item.key.clone(), s.focus.clone()))
                .collect::<Vec<_>>(),
        );
        let mut list = col().w_full().gap(px(2.));
        for (i, (r, state)) in rows.into_iter().zip(states).enumerate() {
            let node = r.item;
            let branch = !node.children.is_empty();
            let open = node.expanded && branch;
            let selected = node.selected;
            let key = node.key.clone();
            let parent = r.parent;
            let choose = change.clone();
            let expand = change.clone();
            let toggle = OutlineEvent::Expand(key.clone(), !open);
            let alt = toggle.clone();
            let keyboard = change.clone();
            let destinations = map.clone();
            let button = div().w(px(27.)).h_full().flex_shrink_0();
            let indicator = if branch {
                button
                    .flex()
                    .items_center()
                    .justify_center()
                    .id((ElementId::from(key.clone()), "chevron"))
                    .role(Role::Button)
                    .aria_label(node.title.clone())
                    .aria_expanded(open)
                    .child(list::triangle(p, state.angle))
                    .on_click(move |_, w, cx| {
                        expand(&toggle, w, cx);
                        cx.stop_propagation()
                    })
                    .into_any_element()
            } else {
                button.into_any_element()
            };
            let row = row()
                .w_full()
                .relative()
                .h(px(37.))
                .rounded(p.radius(7., 11.))
                .pl(px(4. + r.depth as f32 * 22.))
                .pr(px(12.))
                .bg(tint(p.blue, (state.t * 36.) as u8))
                .id((ElementId::from(id), key.clone()))
                .track_focus(&state.focus)
                .role(Role::TreeItem)
                .aria_label(node.title.clone())
                .aria_selected(selected)
                .when(branch, |d| d.aria_expanded(open))
                .focus_visible(move |s| s.shadow(focus_ring(p.blue)))
                .cursor_pointer()
                .with_feedback(p.row_feedback())
                .child(indicator)
                .child(
                    icon(
                        node.glyph,
                        17.,
                        if branch || selected { p.blue } else { p.muted },
                    )
                    .mr(px(10.)),
                )
                .child(
                    text(
                        node.title.clone(),
                        14.,
                        if selected { p.blue } else { p.ink },
                    )
                    .flex_1()
                    .truncate(),
                )
                .when_some(node.detail.clone(), |d, v| {
                    d.child(text(v, 12., p.muted).ml(px(8.)).truncate())
                })
                .on_click(move |_, w, cx| choose(&OutlineEvent::Select(key.clone()), w, cx))
                .on_key_down(move |e, w, cx| {
                    let k = e.keystroke.key.as_str();
                    let dest = match k {
                        "right" if branch && !open => {
                            keyboard(&alt, w, cx);
                            None
                        }
                        "right" if open => Some(i + 1),
                        "left" if open => {
                            keyboard(&alt, w, cx);
                            None
                        }
                        "left" => parent,
                        "up" | "down" | "home" | "end" => step(i, k, 1, n),
                        _ => return,
                    };
                    if let Some(index) = dest
                        && index != i
                        && let Some((key, focus)) = destinations.get(index)
                    {
                        focus.focus(w, cx);
                        keyboard(&OutlineEvent::Select(key.clone()), w, cx)
                    }
                    w.prevent_default();
                    cx.stop_propagation()
                });
            list = list.child(row)
        }
        targets(id, list).id(id).role(Role::Tree).aria_label(title)
    }
}
#[cfg(test)]
mod tests {
    use super::{CollectionEvent, OutlineItem, Selection, Symbol, flatten, step};
    #[test]
    fn selection_uses_current_order_and_stable_anchor() {
        let mut s = Selection::default();
        let e = |v: &'static str, extend, toggle| CollectionEvent {
            key: v.into(),
            extend,
            toggle,
        };
        s.apply(&e("b", false, false), &["a", "b", "c"]);
        s.apply(&e("c", true, false), &["b", "a", "c"]);
        assert_eq!(s.keys().count(), 3);
        s.apply(&e("b", false, true), &["b", "a", "c"]);
        s.apply(&e("z", false, false), &["b", "a", "c"]);
        assert!(s.contains("a") && s.contains("c") && !s.contains("b"));
    }
    #[test]
    fn handles_partial_row_and_collapsed_parent() {
        assert_eq!(step(3, "down", 4, 6), Some(5));
        assert_eq!(step(0, "up", 4, 6), Some(0));
        let item = |id: &'static str| OutlineItem::new(id, id, Symbol::Folder);
        let roots = [
            item("A").children(true, [item("A1").children(false, [item("A1a")])]),
            item("B"),
        ];
        let mut rows = vec![];
        flatten(&roots, None, 0, &mut rows);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[1].parent, Some(0));
        assert_eq!(rows[2].depth, 0);
    }
}
