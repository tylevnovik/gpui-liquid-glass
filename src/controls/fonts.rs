//! Text remains editable through the same input system as the rest of the
//! application. Only visible samples need to shape text in a different family.
use super::*;
use gpui::component::input::InputState;
use std::sync::Arc;

struct Family {
    name: SharedString,
    folded: String,
}

/// A cheap-to-clone, searchable family list. Supply a curated set or use
/// `installed` to enumerate the host's typefaces off the UI thread.
#[derive(Clone, Default)]
pub struct FontFamilies(Arc<[Family]>);
impl FontFamilies {
    pub fn new(names: impl IntoIterator<Item = impl AsRef<str>>) -> Self {
        let mut entries = names
            .into_iter()
            .filter_map(|name| {
                let name = name.as_ref().trim();
                (!name.is_empty() && !name.starts_with('@')).then(|| Family {
                    name: name.to_owned().into(),
                    folded: name.to_lowercase(),
                })
            })
            .collect::<Vec<_>>();
        entries.sort_by(|a, b| a.folded.cmp(&b.folded));
        entries.dedup_by(|a, b| a.folded == b.folded);
        Self(entries.into())
    }
    pub fn installed(cx: &App) -> Task<Self> {
        let text = cx.text_system().clone();
        cx.background_executor()
            .spawn(async move { Self::new(text.all_font_names()) })
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    fn matches(&self, q: &str) -> Vec<SharedString> {
        let lower = q.trim().to_lowercase();
        self.0
            .iter()
            .filter(|e| e.folded.contains(&lower))
            .map(|e| e.name.clone())
            .collect()
    }
}
#[derive(Default)]
struct Filter {
    visible: bool,
    focus_next: bool,
    hot: usize,
    scroll: UniformListScrollHandle,
    query: SharedString,
    matches: Rc<Vec<SharedString>>,
    base: FontFamilies,
}
impl Filter {
    fn update(&mut self, query: SharedString, choices: FontFamilies, current: &str) {
        if !self.focus_next && self.query == query && Arc::ptr_eq(&self.base.0, &choices.0) {
            return;
        }
        self.matches = Rc::new(choices.matches(&query));
        self.hot = self
            .matches
            .iter()
            .position(|x| x.as_ref() == current)
            .unwrap_or_default();
        if !self.matches.is_empty() {
            self.scroll
                .scroll_to_item(self.hot, ScrollStrategy::Nearest);
        }
        self.query = query;
        self.base = choices;
    }
}

/// Local font family picker with typeahead, arrows, Enter and Escape. Keep
/// the search field alive and use its placeholder for the localized prompt.
#[derive(gpui::IntoElement)]
pub struct FontPicker {
    id: &'static str,
    selected: SharedString,
    choices: FontFamilies,
    query: Entity<InputState>,
    empty: SharedString,
    change: Handler<SharedString>,
    inset: f32,
    scroll: Option<ScrollHandle>,
}
impl FontPicker {
    pub fn new(
        id: &'static str,
        selected: impl Into<SharedString>,
        choices: &FontFamilies,
        query: &Entity<InputState>,
        change: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            selected: selected.into(),
            choices: choices.clone(),
            query: query.clone(),
            empty: "No matching fonts".into(),
            change: Rc::new(change),
            inset: 0.,
            scroll: None,
        }
    }
    pub fn empty_label(mut self, text: impl Into<SharedString>) -> Self {
        self.empty = text.into();
        self
    }
    pub fn top_inset(mut self, pixels: f32) -> Self {
        self.inset = pixels.max(0.);
        self
    }
    pub fn track_scroll(mut self, scroll: &ScrollHandle) -> Self {
        self.scroll = Some(scroll.clone());
        self
    }
}
impl RenderOnce for FontPicker {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            selected,
            choices,
            query,
            empty,
            change,
            inset,
            scroll,
        } = self;
        let p = Palette::get(cx);
        let state = w.use_keyed_state(
            (id, query.entity_id().as_u64() as usize),
            cx,
            |_, cx: &mut Context<Filter>| {
                cx.observe(&query, |_, _, cx| cx.notify()).detach();
                Filter::default()
            },
        );
        let show = state.read(cx).visible;
        if show {
            state.update(cx, |s, cx| {
                s.update(query.read(cx).value(), choices, &selected);
                if std::mem::take(&mut s.focus_next) {
                    query.update(cx, |f, cx| f.select_all(w, cx));
                }
            });
        }
        let s = state.read(cx);
        let hot = s.hot;
        let names = s.matches.clone();
        let n = names.len();
        let current = selected.clone();
        let key = change.clone();
        let commit = state.clone();
        let list = uniform_list((ElementId::from(id), "families"), n, move |range, _, _| {
            range
                .map(|i| {
                    let name = names[i].clone();
                    let run = change.clone();
                    let state = commit.clone();
                    let active = name == current;
                    let item = tap(("face", i))
                        .tab_stop(false)
                        .aria_label(name.clone())
                        .aria_selected(active)
                        .relative()
                        .w_full()
                        .h(px(42.))
                        .px(px(11.))
                        .gap(px(11.))
                        .rounded(px(12.))
                        .when(i == hot, |r| r.bg(tint(p.blue, 30)))
                        .with_feedback(p.row_feedback())
                        .child(
                            text("Ag", 20., p.ink)
                                .w(px(43.))
                                .font_family(name.clone())
                                .truncate(),
                        )
                        .child(text(name.clone(), 15., p.ink).flex_1().min_w_0().truncate())
                        .when(active, |d| d.child(icon(Symbol::Check, 17., p.blue)))
                        .on_click(move |_, w, cx| {
                            state.update(cx, |s, cx| {
                                if s.visible {
                                    s.visible = false;
                                    run(&name, w, cx);
                                    cx.notify()
                                }
                            })
                        });
                    div().child(item)
                })
                .collect()
        })
        .track_scroll(&s.scroll)
        .w_full()
        .h(px(42. * n.min(6) as f32));
        let composing = query.read(cx).is_composing();
        let content = col()
            .gap(px(8.))
            .child(text_field(&query, false))
            .when_else(
                n > 0,
                |d| d.child(list),
                |d| d.child(text(empty, 14., p.muted).py(px(17.))),
            )
            .id((ElementId::from(id), "filter"))
            .capture_key_down(w.listener_for(&state, move |s, e: &KeyDownEvent, w, cx| {
                if composing
                    || !s.visible
                    || s.matches.is_empty()
                    || e.keystroke.modifiers.modified()
                {
                    return;
                }
                match e.keystroke.key.as_str() {
                    "down" | "up" => {
                        s.hot = if e.keystroke.key == "up" {
                            s.hot.saturating_sub(1)
                        } else {
                            (s.hot + 1).min(s.matches.len() - 1)
                        };
                        s.scroll.scroll_to_item(s.hot, ScrollStrategy::Nearest);
                    }
                    "enter" => {
                        s.visible = false;
                        key(&s.matches[s.hot], w, cx)
                    }
                    _ => return,
                }
                cx.notify();
                w.prevent_default();
                cx.stop_propagation()
            }));
        let trigger = row()
            .h(px(36.))
            .max_w(px(245.))
            .px(px(14.))
            .rounded_full()
            .bg(p.shade(16))
            .gap(px(10.))
            .child(text(selected.clone(), 15., p.blue).truncate())
            .child(icon(Symbol::ChevronsUpDown, 14., p.blue));
        let mut picker = Popover::new(
            id,
            selected,
            show,
            content,
            w.listener_for(&state, |s, &v: &bool, _, cx| {
                s.visible = v;
                s.focus_next = v;
                cx.notify()
            }),
        )
        .trigger(trigger)
        .initial_focus(&query.focus_handle(cx))
        .width(336.)
        .top_inset(inset);
        if let Some(scroll) = scroll {
            picker = picker.track_scroll(&scroll)
        }
        picker
    }
}
#[cfg(test)]
mod tests {
    use super::FontFamilies;
    #[test]
    fn family_lookup_trims_folds_and_ignores_vertical_aliases() {
        let c = FontFamilies::new(["Arial", "  ", "@Song", "微软雅黑", "New York", "arial"]);
        assert_eq!(c.len(), 3);
        assert_eq!(c.matches("yoRK ")[0].as_ref(), "New York");
        assert_eq!(c.matches("软")[0].as_ref(), "微软雅黑");
        assert!(c.matches("mono").is_empty());
    }
}
