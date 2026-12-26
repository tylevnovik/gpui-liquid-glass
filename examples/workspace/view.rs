//! One retained input, one virtual list, one reading pane. Only the layout
//! changes at COMPACT. The command handlers and model stay the same.
use super::*;
use gpui_liquid_glass::{
    ActionButton, ActivityIndicator, ButtonStyle, ControlStyle, Palette, Tabs, appearance,
    components::{bold, col, focus_ring, gap, icon, row, text},
    empty_state,
    gpui::{assets::IconName as Icon, component::tooltip::Tooltip},
    motion,
    surfaces::{metrics, search_field, sidebar, toolbar},
};

// Record actual child geometry for a replay. The release build records nothing.
fn target(_id: impl AsRef<str> + 'static, element: impl IntoElement) -> Div {
    let d = div().flex_shrink_0().child(element);
    #[cfg(feature = "capture")]
    let d = d.on_children_prepainted(move |bounds, _, cx| {
        gpui_liquid_glass::capture::record(_id.as_ref(), &bounds, cx);
    });
    d
}

impl Reader {
    fn entry(&self, index: usize, p: Palette, w: &Window, cx: &Context<Self>) -> Div {
        let note = self.data.notes[self.data.visible[index]].clone();
        let active = self.data.position() == Some(index);
        let saved = self.data.saved.contains(&note.id);
        let item = row()
            .id((ElementId::from("note"), note.id.clone()))
            .relative()
            .w_full()
            .h(px(62.))
            .px(px(10.))
            .gap(px(11.))
            .role(Role::ListBoxOption)
            .aria_label(note.title.clone())
            .aria_selected(active)
            .rounded(p.radius(7., 14.))
            .cursor_pointer()
            .when(active, |d| d.bg(rgb(p.selected)))
            .when(
                active && self.focus.is_focused(w) && w.last_input_was_keyboard(),
                |d| d.shadow(focus_ring(p.blue)),
            )
            .with_feedback(p.row_feedback())
            .child(
                div()
                    .w(px(37.))
                    .h(px(42.))
                    .flex_shrink_0()
                    .bg(note.cover.background(p))
                    .rounded(px(8.)),
            )
            .child(
                col()
                    .flex_1()
                    .gap(px(3.))
                    .child(
                        bold(note.title.clone(), 14., if active { p.blue } else { p.ink })
                            .truncate(),
                    )
                    .child(text(note.place, 12.5, p.muted).truncate()),
            )
            .when(saved, |d| d.child(icon(Icon::BookmarkCheck, 16., p.blue)))
            .tooltip(move |w, cx| Tooltip::new(note.title.clone()).build(w, cx))
            .on_click(cx.listener(move |this, _, w, cx| this.select(index, true, w, cx)));
        #[cfg(feature = "capture")]
        let item = target(format!("row/{}", note.id), item);
        div().w_full().h(px(65.)).child(item)
    }

    fn directory(&self, compact: bool, p: Palette, cx: &Context<Self>) -> Div {
        let saved = self.data.saved_only;
        let tabs = Tabs::icon_labels(
            "filters",
            p,
            [
                (Icon::BookOpen, words::ALL, !saved, false),
                (Icon::Bookmark, words::SAVED, saved, true),
            ],
            false,
            cx.listener(|this, &value: &bool, w, cx| {
                this.data.saved_only = value;
                this.apply_filter(cx);
                w.focus(&this.focus, cx);
            }),
        );
        let count = self.data.visible.len();
        let list = uniform_list(
            "notes",
            count,
            cx.processor(move |this, rows: std::ops::Range<usize>, w, cx| {
                rows.map(|i| this.entry(i, p, w, cx)).collect()
            }),
        )
        .size_full()
        .track_scroll(&self.list);
        sidebar(p)
            .when_else(compact, |d| d.flex_1(), |d| d.w(px(290.)))
            .child(
                row()
                    .px(px(6.))
                    .gap(px(9.))
                    .h(px(38.))
                    .flex_shrink_0()
                    .child(icon(Icon::Feather, 23., p.blue))
                    .child(bold(content::TITLE, 21., p.ink).truncate())
                    .child(gap())
                    .child(
                        ActionButton::new("theme", words::APPEARANCE, |_, w, cx| {
                            appearance::flip(w, cx)
                        })
                        .symbol_only(if p.dark { Icon::Sun } else { Icon::Moon })
                        .small()
                        .style(ButtonStyle::Plain),
                    ),
            )
            .child(search_field(p, &self.query))
            .child(tabs)
            .child(
                col()
                    .flex_1()
                    .id("directory")
                    .role(Role::ListBox)
                    .aria_label(words::LIST)
                    .when_else(
                        count > 0,
                        |d| d.child(target("list", list).size_full()),
                        |d| {
                            d.child(
                                empty_state(
                                    Icon::Search,
                                    if self.data.query.is_empty() {
                                        words::EMPTY
                                    } else {
                                        words::NO_MATCH
                                    },
                                    if saved {
                                        words::HINT_ALL
                                    } else {
                                        words::HINT_QUERY
                                    },
                                    p,
                                )
                                .child(target(
                                    "reset",
                                    ActionButton::new(
                                        "reset-filter",
                                        words::RESET,
                                        cx.listener(|this, _, w, cx| this.reset(w, cx)),
                                    ),
                                )),
                            )
                        },
                    ),
            )
            .child(
                row()
                    .px(px(8.))
                    .h(px(26.))
                    .flex_shrink_0()
                    .child(
                        text(words::count(count, self.data.saved.len()), 12.5, p.muted).truncate(),
                    )
                    .child(gap())
                    .child(text("Ctrl+F", 12., p.muted)),
            )
    }

    fn document(&self, note: model::Note, compact: bool, p: Palette, cx: &Context<Self>) -> Div {
        let saved = self.data.saved.contains(&note.id);
        let size = self.size;
        let zoom = |id, label, glyph, step: f32| {
            ActionButton::new(
                id,
                label,
                cx.listener(move |this, _, _, cx| {
                    this.size = (this.size + step).clamp(14., 22.);
                    cx.notify();
                }),
            )
            .symbol_only(glyph)
            .small()
            .style(ButtonStyle::Plain)
            .disabled(!(14.0..=22.0).contains(&(size + step)))
        };
        let cover = row()
            .w_full()
            .flex_shrink_0()
            .items_start()
            .p(px(14.))
            .h(px(if compact { 76. } else { 192. }))
            .rounded_t(p.radius(12., metrics::PANE_RADIUS))
            .bg(note.cover.background(p))
            .when(compact, |d| {
                d.child(target(
                    "back",
                    ActionButton::new(
                        "return",
                        words::BACK,
                        cx.listener(|this, _, w, cx| this.back(w, cx)),
                    )
                    .symbol_only(Icon::ArrowLeft)
                    .style(ButtonStyle::Glass),
                ))
            })
            .child(gap())
            .child(
                toolbar(p)
                    .child(zoom("smaller", words::SMALLER, Icon::Minus, -1.))
                    .child(icon(Icon::Type, 17., p.ink))
                    .child(zoom("larger", words::LARGER, Icon::Plus, 1.)),
            )
            .child(div().w(px(10.)))
            .child(target(
                "bookmark",
                ActionButton::new(
                    "mark",
                    if saved { words::SAVED } else { words::SAVE },
                    cx.listener(Self::bookmark),
                )
                .icon(if saved {
                    Icon::BookmarkCheck
                } else {
                    Icon::Bookmark
                })
                .style(if saved {
                    ButtonStyle::Prominent
                } else {
                    ButtonStyle::Glass
                }),
            ));
        let article = col()
            .mx_auto()
            .w_full()
            .max_w(px(740.))
            .p(px(if compact { metrics::GUTTER } else { 34. }))
            .gap(px(18.))
            .child(
                row()
                    .gap(px(7.))
                    .flex_shrink_0()
                    .child(icon(Icon::MapPin, 15., p.blue))
                    .child(bold(note.place, 13.5, p.blue).truncate())
                    .child(gap())
                    .child(text(note.date, 13., p.muted).flex_shrink_0()),
            )
            .child(
                bold(note.title, if compact { 25. } else { 30. }, p.ink)
                    .whitespace_normal()
                    .line_height(px(36.))
                    .flex_shrink_0(),
            )
            .children(note.body.lines().map(|s| {
                text(s.to_owned(), size, p.ink)
                    .whitespace_normal()
                    .line_height(px(size * 1.62))
                    .flex_shrink_0()
            }));
        // Keep Back within reach even at the end of a long compact article.
        let (fixed, scrolling) = if compact {
            (Some(cover), None)
        } else {
            (None, Some(cover))
        };
        let body = col()
            .w_full()
            .flex_shrink_0()
            .children(scrolling)
            .child(article);
        let pane = self.article.wrap("article", body, cx, |v| &mut v.article);
        col()
            .flex_1()
            .rounded(p.radius(12., metrics::PANE_RADIUS))
            .overflow_hidden()
            .bg(p.panel())
            .children(fixed)
            .child(motion::enter(
                (ElementId::from("reading"), note.id),
                col().flex_1().child(pane),
            ))
    }
}

impl Render for Reader {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::get(cx);
        let compact = w.viewport_size().width < px(COMPACT);
        if self.viewport != Some(w.viewport_size()) {
            self.viewport = Some(w.viewport_size());
            self.reveal();
        }
        let current = self.data.current();
        let reading = self.reading && current.is_some();
        let mut root = row()
            .id("reader")
            .size_full()
            .relative()
            .items_stretch()
            .p(px(if compact { 10. } else { metrics::GUTTER }))
            .gap(px(18.))
            .bg(p.base())
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key));
        if self.loading.is_some() {
            root = root.child(
                row()
                    .flex_1()
                    .justify_center()
                    .gap(px(10.))
                    .child(ActivityIndicator::new())
                    .child(text(words::LOADING, 15., p.ink)),
            );
        } else if let Some(message) = self
            .error
            .or_else(|| self.data.notes.is_empty().then_some(words::NO_DATA))
        {
            root = root.child(
                empty_state(Icon::BookOpen, words::UNAVAILABLE, message, p).child(target(
                    "retry",
                    ActionButton::new(
                        "reload",
                        words::RETRY,
                        cx.listener(|this, _, w, cx| {
                            w.focus(&this.focus, cx);
                            this.load(cx);
                        }),
                    )
                    .icon(Icon::RefreshCw),
                )),
            );
        } else {
            if !compact || !reading {
                root = root.child(self.directory(compact, p, cx));
            }
            if !compact || reading {
                self.article.tick(w, cx);
                root = root.child(match current {
                    Some(note) => self.document(note, compact, p, cx),
                    None => col()
                        .flex_1()
                        .items_center()
                        .justify_center()
                        .gap(px(10.))
                        .rounded(p.radius(12., metrics::PANE_RADIUS))
                        .bg(p.panel())
                        .child(icon(Icon::BookOpen, 32., p.muted))
                        .child(text(words::PROMPT, 15., p.muted)),
                });
            }
        }
        root.children(
            self.notice
                .layer(gpui_liquid_glass::Placement::Bottom, w, cx, |v| {
                    &mut v.notice
                }),
        )
    }
}
