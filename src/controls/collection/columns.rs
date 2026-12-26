//! One column per selected ancestor. Outline and column modes can share
//! the same keys, order and selection even when some branches are folded.
use super::*;
use gpui::component::scroll::Scrollbar;

const MIN: f32 = 126.;
const MAX: f32 = 420.;
fn route(nodes: &[OutlineItem], out: &mut Vec<usize>) -> bool {
    for (i, n) in nodes.iter().enumerate() {
        out.push(i);
        if n.selected || route(&n.children, out) {
            return true;
        }
        out.pop();
    }
    false
}
impl OutlineItem {
    /// Keys to expand when switching to an outline with the same selection.
    /// The selected row itself is excluded.
    pub fn selected_ancestors(mut nodes: &[Self]) -> Vec<SharedString> {
        let mut path = Vec::new();
        route(nodes, &mut path);
        path.pop();
        path.into_iter()
            .map(|i| {
                let parent = &nodes[i];
                nodes = &parent.children;
                parent.key.clone()
            })
            .collect()
    }
}

#[derive(Default)]
struct Widths {
    initial: f32,
    widths: Vec<f32>,
    drag: Option<(usize, Pixels, f32)>,
    scroll: ScrollHandle,
    selected: Option<SharedString>,
}
impl Widths {
    fn resize(&mut self, x: Pixels, cx: &mut Context<Self>) {
        if let Some((i, start, base)) = self.drag {
            self.widths[i] = (base + f32::from(x - start)).clamp(MIN, MAX);
            cx.notify()
        }
    }
    fn release(&mut self, commit: bool, cx: &mut Context<Self>) {
        if let Some((i, _, base)) = self.drag.take() {
            if !commit {
                self.widths[i] = base
            }
            cx.notify()
        }
    }
}

/// Browse a hierarchy one level at a time. Mark one `OutlineItem` selected,
/// even if it's under a collapsed branch. Keys must be unique in the tree.
/// Each column scrolls independently. Drag the divider, double-click to reset,
/// or focus it and use Left, Right or Home. Escape abandons a live resize.
#[derive(gpui::IntoElement)]
pub struct ColumnView {
    id: &'static str,
    title: SharedString,
    items: Vec<OutlineItem>,
    width: f32,
    preview: Option<AnyElement>,
    choose: Handler<SharedString>,
}
impl ColumnView {
    pub fn new(
        id: &'static str,
        title: impl Into<SharedString>,
        items: impl IntoIterator<Item = OutlineItem>,
        choose: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            title: title.into(),
            items: items.into_iter().collect(),
            width: 194.,
            preview: None,
            choose: Rc::new(choose),
        }
    }
    pub fn column_width(mut self, pts: f32) -> Self {
        if pts.is_finite() {
            self.width = pts.clamp(MIN, MAX)
        }
        self
    }
    /// A custom final column shown for a selected leaf.
    pub fn preview(mut self, content: impl IntoElement) -> Self {
        self.preview = Some(content.into_any_element());
        self
    }
}
fn divider(
    id: &'static str,
    title: SharedString,
    index: usize,
    state: &Entity<Widths>,
    p: Palette,
    w: &Window,
    cx: &App,
) -> impl IntoElement {
    let width = state.read(cx).widths[index];
    let line = div().h_full().w(px(1.)).bg(rgb(p.divider));
    let handle = row()
        .w(px(10.))
        .h_full()
        .flex_shrink_0()
        .justify_center()
        .id((ElementId::from((id, index)), "divider"))
        .role(Role::Slider)
        .aria_label(title)
        .aria_min_numeric_value(MIN.into())
        .aria_max_numeric_value(MAX.into())
        .aria_numeric_value(width.into())
        .focusable()
        .tab_stop(true)
        .focus_visible(move |d| d.bg(tint(p.blue, 52)))
        .cursor_col_resize()
        .hover(move |d| d.bg(tint(p.blue, 24)))
        .child(line)
        .on_mouse_down(
            MouseButton::Left,
            w.listener_for(state, move |s, e: &MouseDownEvent, _, cx| {
                if e.click_count >= 2 {
                    s.widths[index] = s.initial;
                    s.drag = None;
                } else {
                    s.drag = Some((index, e.position.x, s.widths[index]))
                }
                cx.notify()
            }),
        )
        .on_key_down(w.listener_for(state, move |s, e: &KeyDownEvent, w, cx| {
            let current = s.widths[index];
            let next = match e.keystroke.key.as_str() {
                "escape" if s.drag.is_some() => {
                    s.release(false, cx);
                    current
                }
                "left" => current - 12.,
                "right" => current + 12.,
                "home" => s.initial,
                _ => return,
            };
            if e.keystroke.key != "escape" {
                s.widths[index] = next.clamp(MIN, MAX)
            }
            w.prevent_default();
            cx.stop_propagation();
            cx.notify()
        }));
    let wrapper = div().h_full().flex_shrink_0().child(handle);
    #[cfg(feature = "capture")]
    let wrapper = wrapper.on_children_prepainted(move |bounds, _, cx| {
        crate::capture::record(&format!("{id}-grip-{index}"), &bounds, cx)
    });
    wrapper
}
impl RenderOnce for ColumnView {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            title,
            items,
            choose,
            width,
            preview,
        } = self;
        let p = Palette::get(cx);
        let mut path = vec![];
        route(&items, &mut path);
        let mut levels = vec![items.as_slice()];
        let mut current = None;
        for &i in &path {
            let node = &levels.last().unwrap()[i];
            current = Some(node);
            if !node.children.is_empty() {
                levels.push(&node.children)
            }
        }
        let state = w.use_keyed_state(
            (ElementId::from(id), "widths"),
            cx,
            |w, cx: &mut Context<Widths>| {
                cx.observe_window_activation(w, |s, w, cx| {
                    if !w.is_window_active() {
                        s.release(false, cx)
                    }
                })
                .detach();
                Widths::default()
            },
        );
        let selected = current.map(|n| n.key.clone());
        let (pan, moved) = state.update(cx, |s, _| {
            let moved = s.selected != selected;
            s.selected = selected;
            if s.initial != width {
                s.initial = width;
                s.widths.clear();
                s.drag = None;
            }
            if s.widths.len() < levels.len() {
                s.widths.resize(levels.len(), width)
            }
            if moved {
                s.scroll.scroll_to_item(levels.len() - 1);
            }
            (s.scroll.clone(), moved)
        });
        let mut entries = Vec::new();
        for (depth, nodes) in levels.iter().enumerate() {
            let mut col = Vec::new();
            for (i, node) in nodes.iter().enumerate() {
                let on = path.get(depth) == Some(&i);
                let stop = node.selected || path.is_empty() && i == 0;
                col.push(item(id, &node.key, on, false, stop, w, cx))
            }
            entries.push(col)
        }
        let lookup = Rc::new(
            levels
                .iter()
                .zip(&entries)
                .map(|(nodes, col)| {
                    nodes
                        .iter()
                        .zip(col)
                        .map(|(n, it)| (n.key.clone(), it.focus.clone()))
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>(),
        );
        let mut browser = row().size_full();
        for (depth, (nodes, col)) in levels.iter().zip(entries).enumerate() {
            let scroll = w
                .use_keyed_state((ElementId::from((id, depth)), "vertical"), cx, |_, _| {
                    ScrollHandle::new()
                })
                .read(cx)
                .clone();
            if moved {
                scroll.scroll_to_item(path.get(depth).copied().unwrap_or(0));
            }
            let mut list = super::col().size_full().p(px(6.)).pb(px(12.));
            for (i, (node, signal)) in nodes.iter().zip(col).enumerate() {
                let branch = !node.children.is_empty();
                let selected = path.get(depth) == Some(&i);
                let parent = depth
                    .checked_sub(1)
                    .and_then(|d| path.get(d).map(|&i| (d, i)));
                let child = if selected && branch {
                    Some((depth + 1, path.get(depth + 1).copied().unwrap_or(0)))
                } else {
                    None
                };
                let count = nodes.len();
                let map = lookup.clone();
                let key = node.key.clone();
                let click = choose.clone();
                let keys = choose.clone();
                let entry = row()
                    .relative()
                    .h(px(36.))
                    .px(px(9.))
                    .gap(px(7.))
                    .flex_shrink_0()
                    .rounded(p.radius(4., 13.))
                    .bg(tint(p.blue, (signal.t * 38.) as u8))
                    .id((ElementId::from(id), key.clone()))
                    .track_focus(&signal.focus)
                    .role(Role::TreeItem)
                    .focus_visible(move |d| d.shadow(focus_ring(p.blue)))
                    .aria_label(node.title.clone())
                    .aria_selected(selected)
                    .when(branch, |e| e.aria_expanded(selected))
                    .cursor_pointer()
                    .with_feedback(p.row_feedback())
                    .child(icon(node.glyph, 16., if branch { p.blue } else { p.muted }))
                    .child(
                        text(
                            node.title.clone(),
                            14.,
                            if selected { p.blue } else { p.ink },
                        )
                        .flex_1()
                        .min_w_0()
                        .truncate(),
                    )
                    .when(branch, |e| {
                        e.child(icon(Symbol::ChevronRight, 14., p.muted))
                    })
                    .on_click(move |_, w, cx| click(&key, w, cx))
                    .on_key_down(move |e, w, cx| {
                        let dest = match e.keystroke.key.as_str() {
                            "left" => parent,
                            "right" if !selected && branch => Some((depth, i)),
                            "right" => child,
                            k @ ("down" | "up" | "home" | "end") => {
                                step(i, k, 1, count).map(|i| (depth, i))
                            }
                            _ => return,
                        };
                        if let Some((d, index)) = dest
                            && let Some((key, focus)) =
                                map.get(d).and_then(|items| items.get(index))
                        {
                            focus.focus(w, cx);
                            keys(key, w, cx);
                        }
                        w.prevent_default();
                        cx.stop_propagation()
                    });
                list = list.child(entry);
            }
            #[cfg(feature = "capture")]
            let list = {
                let v = scroll.clone();
                list.on_children_prepainted(move |_, _, cx| {
                    crate::capture::record_scroll(&format!("{id}-column-{depth}"), &v, cx)
                })
            };
            let list = list
                .id((id, depth))
                .track_scroll(&scroll)
                .overflow_y_scroll();
            let col = div()
                .relative()
                .flex_shrink_0()
                .w(px(state.read(cx).widths[depth]))
                .h_full()
                .child(list)
                .child(Scrollbar::vertical(&scroll));
            let label = if depth == 0 {
                title.clone()
            } else {
                levels[depth - 1][path[depth - 1]].title.clone()
            };
            browser = browser.child(
                row()
                    .h_full()
                    .flex_shrink_0()
                    .child(col)
                    .child(divider(id, label, depth, &state, p, w, cx)),
            );
        }
        if let Some(leaf) = current.filter(|node| node.children.is_empty()) {
            let summary = preview.unwrap_or_else(|| {
                col()
                    .size_full()
                    .justify_center()
                    .items_center()
                    .gap(px(10.))
                    .child(icon(leaf.glyph, 42., p.blue))
                    .child(bold(leaf.title.clone(), 15., p.ink).max_w_full().truncate())
                    .when_some(leaf.detail.clone(), |d, t| d.child(text(t, 13., p.muted)))
                    .into_any_element()
            });
            browser = browser.child(
                div()
                    .flex_1()
                    .min_w(px(168.))
                    .h_full()
                    .p(px(8.))
                    .child(summary),
            );
        }
        let scroll = browser
            .id(id)
            .role(Role::Tree)
            .aria_label(title)
            .track_scroll(&pan)
            .overflow_x_scroll();
        let mut host = div()
            .size_full()
            .relative()
            .bg(p.panel())
            .rounded(p.radius(10., 19.))
            .overflow_hidden()
            .child(scroll)
            .child(Scrollbar::horizontal(&pan));
        if state.read(cx).drag.is_some() {
            let layer = div()
                .size_full()
                .occlude()
                .cursor_col_resize()
                .on_mouse_move(w.listener_for(&state, |s, e: &MouseMoveEvent, _, cx| {
                    if e.pressed_button == Some(MouseButton::Left) {
                        s.resize(e.position.x, cx)
                    } else {
                        s.release(false, cx)
                    }
                }))
                .on_mouse_up(
                    MouseButton::Left,
                    w.listener_for(&state, |s, e: &MouseUpEvent, _, cx| {
                        s.resize(e.position.x, cx);
                        s.release(true, cx)
                    }),
                )
                .on_mouse_exit(w.listener_for(&state, |s, _, _, cx| s.release(false, cx)));
            host = host.child(window_layer(layer, w))
        }
        host
    }
}

#[cfg(test)]
mod tests {
    use super::{OutlineItem, Symbol, route};
    #[test]
    fn follows_an_invisible_selection_even_in_a_closed_outline() {
        let child = OutlineItem::new("story", "Story", Symbol::File).selected(true);
        let root = OutlineItem::new("dir", "Folder", Symbol::Folder).children(false, [child]);
        let peer = OutlineItem::new("cover", "Cover", Symbol::Image);
        let mut path = vec![];
        let entries = [peer, root];
        assert!(route(&entries, &mut path));
        assert_eq!(OutlineItem::selected_ancestors(&entries), ["dir"]);
        assert_eq!(path, [1, 0]);
    }
}
