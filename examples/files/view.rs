use super::*;
use gpui_liquid_glass::{
    Choice, Palette, Picker, PickerStyle, Placement, Switch, Tabs,
    appearance::{self, Mode, Motion, Surface},
    button,
    components::{bold, col, dot, gap, hairline, icon, row, rule, tap, text, tint},
    gpui::{
        assets::IconName as Icon,
        component::{scroll::Scrollbar, tooltip::Tooltip},
    },
    surfaces::{Scene, navigation, search_field, sidebar, toolbar},
    tool,
};
use model::{Order, basename, bytes, date};
use std::ops::Range;

impl Category {
    fn glyph(self) -> Icon {
        match self {
            Self::All => Icon::Layers,
            Self::Folders => Icon::Folder,
            Self::Documents => Icon::FileText,
            Self::Images => Icon::Image,
            Self::Media => Icon::Film,
            Self::Archives => Icon::Archive,
            Self::Other => Icon::File,
        }
    }

    fn color(self, p: Palette) -> u32 {
        match self {
            Self::All | Self::Folders => p.blue,
            Self::Documents => p.card[3],
            Self::Images => p.card[0],
            Self::Media => p.minus,
            Self::Archives => p.amber,
            Self::Other => p.muted,
        }
    }

    fn mark(self, size: f32, p: Palette) -> Div {
        let color = self.color(p);
        row()
            .size(px(size))
            .flex_shrink_0()
            .justify_center()
            .when(self == Self::Folders, |d| d.child(folder(size * 0.94)))
            .when(self != Self::Folders, |d| {
                d.rounded(px(size * 0.25))
                    .bg(tint(color, if p.dark { 44 } else { 24 }))
                    .child(icon(self.glyph(), size * 0.62, color))
            })
    }
}

// Three layers keep the tab, the sheet of paper and the front lip crisp at small sizes.
fn folder(width: f32) -> Div {
    let u = width / 100.;
    let layer = |x, y, w, h| {
        div()
            .absolute()
            .left(px(x * u))
            .top(px(y * u))
            .w(px(w * u))
            .h(px(h * u))
    };
    div()
        .relative()
        .w(px(width))
        .h(px(80. * u))
        .flex_shrink_0()
        .child(
            layer(2., 0., 45., 36.)
                .rounded(px(9. * u))
                .bg(rgb(0x2381ed)),
        )
        .child(
            layer(2., 10., 96., 69.)
                .rounded(px(9. * u))
                .bg(rgb(0x2484ee)),
        )
        .child(
            layer(8., 17., 84., 31.)
                .rounded(px(5. * u))
                .bg(rgb(0xe7f5ff)),
        )
        .child(
            layer(0., 24., 100., 56.)
                .rounded(px(9. * u))
                .bg(linear_gradient(
                    180.,
                    linear_color_stop(rgb(0x85dbff), 0.),
                    linear_color_stop(rgb(0x299aff), 1.),
                ))
                .border_1()
                .border_color(tint(0x1179dc, 50)),
        )
}

fn sheet(p: Palette) -> Div {
    col()
        .rounded(p.radius(12., 23.))
        .bg(p.panel())
        .shadow(p.floating_shadow(true))
        .overflow_hidden()
}

fn appearance_menu(cx: &App) -> impl IntoElement {
    #[derive(Clone, Copy)]
    enum Change {
        Theme(Mode),
        Material(Surface),
        Animation(Motion),
    }
    use Change::*;
    let d = appearance::current(cx);
    Picker::new(
        "appearance",
        "Appearance",
        vec![
            Choice::heading("Theme"),
            Choice::new("System", d.mode == Mode::System, Theme(Mode::System)),
            Choice::new("Light", d.mode == Mode::Light, Theme(Mode::Light)),
            Choice::new("Dark", d.mode == Mode::Dark, Theme(Mode::Dark)),
            Choice::heading("Material"),
            Choice::new(
                "Glass",
                d.surface == Surface::Glass,
                Material(Surface::Glass),
            ),
            Choice::new(
                "Solid",
                d.surface == Surface::Solid,
                Material(Surface::Solid),
            ),
            Choice::heading("Motion"),
            Choice::new(
                "System motion",
                d.motion == Motion::System,
                Animation(Motion::System),
            ),
            Choice::new("Full", d.motion == Motion::Full, Animation(Motion::Full)),
            Choice::new(
                "Reduced",
                d.motion == Motion::Reduced,
                Animation(Motion::Reduced),
            ),
        ],
        |change, w, cx| match *change {
            Theme(mode) => appearance::set_mode(mode, w, cx),
            Material(surface) => appearance::set_material(surface, w, cx),
            Animation(motion) => appearance::set_motion(motion, w, cx),
        },
    )
    .style(PickerStyle::Appearance)
}

impl Files {
    fn rail(&self, compact: bool, p: Palette, cx: &mut Context<Self>) -> Div {
        let category = self.data.category;
        let groups = std::iter::once(Category::All).chain(Category::GROUPS);
        let choose = cx.listener(|this, &group: &Category, w, cx| {
            this.data.category = group;
            this.filter(cx);
            w.focus(&this.focus, cx);
        });
        let filters = if compact {
            let mut tabs = Tabs::new("compact-categories", col().gap(px(3.))).vertical();
            let choose = std::rc::Rc::new(choose);
            for group in groups {
                let on = group == category;
                let select = choose.clone();
                tabs.item(
                    on,
                    row()
                        .id(("group", group as usize))
                        .w_full()
                        .h(px(36.))
                        .justify_center()
                        .aria_label(group.label())
                        .tooltip(move |w, cx| Tooltip::new(group.label()).build(w, cx))
                        .child(icon(group.glyph(), 17., if on { p.blue } else { p.ink })),
                    move |_, w, cx| select(&group, w, cx),
                );
            }
            tabs
        } else {
            navigation(
                "categories",
                p,
                groups.map(|g| (g.glyph(), g.label(), category == g, g)),
                choose,
            )
        };
        let open = cx.listener(|this, _: &ClickEvent, w, cx| this.choose_root(w, cx));
        sidebar(p)
            .h_full()
            .w(px(if compact { 62. } else { 180. }))
            .gap(px(10.))
            .child(
                row()
                    .h(px(46.))
                    .flex_shrink_0()
                    .gap(px(10.))
                    .justify_center()
                    .child(folder(30.))
                    .when(!compact, |d| {
                        d.child(bold("Files", 22., p.ink)).child(gap()).pl(px(10.))
                    }),
            )
            .when(!compact, |d| {
                d.child(bold("Browse", 12., p.muted).pl(px(11.)).pt(px(4.)))
            })
            .child(filters)
            .child(gap())
            .when(compact, |d| {
                d.child(
                    col().items_center().gap(px(4.)).child(
                        tool(
                            "show-hidden",
                            Icon::Eye,
                            "Show hidden items",
                            self.data.show_hidden,
                            cx,
                        )
                        .on_click(cx.listener(|this, _, w, cx| this.toggle_hidden(w, cx))),
                    ),
                )
            })
            .when(!compact, |d| {
                d.child(row().w_full().justify_center().child(Switch::new(
                    "hidden",
                    "Show hidden",
                    self.data.show_hidden,
                    cx.listener(|this, _, w, cx| this.toggle_hidden(w, cx)),
                )))
            })
            .child(hairline(p))
            .child(
                row()
                    .w_full()
                    .justify_center()
                    .pb(px(4.))
                    .child(if compact {
                        tool(
                            "choose",
                            Icon::FolderOpen,
                            "Open folder (Ctrl+O)",
                            false,
                            cx,
                        )
                        .on_click(open)
                    } else {
                        button("choose", Icon::FolderOpen, "Open folder", false, cx)
                            .w_full()
                            .justify_center()
                            .on_click(open)
                    }),
            )
    }

    fn toggle_hidden(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.data.show_hidden = !self.data.show_hidden;
        self.filter(cx);
        w.focus(&self.focus, cx);
    }

    fn bar(&self, compact: bool, p: Palette, cx: &mut Context<Self>) -> Div {
        let at_root = self.history.current == self.history.root;
        let enabled = |active: bool| if active { 1. } else { 0.34 };
        let root = self.history.root.clone();
        toolbar(p)
            .w_full()
            .child(
                tool("back", Icon::ChevronLeft, "Back (Alt+Left)", false, cx)
                    .opacity(enabled(!self.history.back.is_empty()))
                    .on_click(cx.listener(|this, _, w, cx| this.step(false, w, cx))),
            )
            .child(
                tool(
                    "forward",
                    Icon::ChevronRight,
                    "Forward (Alt+Right)",
                    false,
                    cx,
                )
                .opacity(enabled(!self.history.forward.is_empty()))
                .on_click(cx.listener(|this, _, w, cx| this.step(true, w, cx))),
            )
            .child(
                tool("parent", Icon::ArrowUp, "Parent folder (Alt+Up)", false, cx)
                    .opacity(enabled(!at_root))
                    .on_click(cx.listener(|this, _, w, cx| this.up(w, cx))),
            )
            .child(rule(p))
            .child(
                row()
                    .flex_1()
                    .overflow_hidden()
                    .child(
                        tap("root")
                            .gap(px(6.))
                            .px(px(8.))
                            .h(px(31.))
                            .rounded(px(15.))
                            .hover(move |s| s.bg(p.shade(12)))
                            .aria_label("Starting folder")
                            .tooltip(move |w, cx| Tooltip::new("Starting folder").build(w, cx))
                            .child(icon(Icon::HardDrive, 16., p.muted))
                            .child(text(basename(&root), 13., p.ink).truncate())
                            .on_click(
                                cx.listener(move |this, _, w, cx| this.visit(root.clone(), w, cx)),
                            ),
                    )
                    .when(!at_root, |d| {
                        d.child(icon(Icon::ChevronRight, 14., p.muted)).child(
                            bold(basename(&self.history.current), 13., p.ink)
                                .pl(px(6.))
                                .truncate(),
                        )
                    }),
            )
            .child(
                tool("refresh", Icon::RefreshCw, "Refresh (F5)", false, cx)
                    .on_click(cx.listener(|this, _, _, cx| this.reload(cx))),
            )
            .child(
                div()
                    .w(px(if compact { 176. } else { 216. }))
                    .flex_shrink_0()
                    .child(search_field(p, &self.query)),
            )
            .child(
                tool(
                    "details",
                    Icon::PanelRight,
                    "Toggle details",
                    self.inspector,
                    cx,
                )
                .on_click(cx.listener(|this, _, w, cx| {
                    this.inspector = !this.inspector;
                    this.preview(cx);
                    w.focus(&this.focus, cx);
                    cx.notify();
                })),
            )
            .child(appearance_menu(cx))
    }

    fn heading(&self, width: f32, p: Palette, cx: &mut Context<Self>) -> Div {
        let modes = Tabs::labels(
            "display",
            p,
            [("List", !self.grid, false), ("Grid", self.grid, true)],
            false,
            cx.listener(|this, &grid: &bool, w, cx| {
                this.grid = grid;
                w.focus(&this.focus, cx);
                cx.notify();
            }),
        );
        let order = Picker::new(
            "order",
            "Sort",
            Order::ALL
                .into_iter()
                .map(|(order, label)| Choice::new(label, self.data.order == order, order))
                .collect(),
            cx.listener(|this, &order: &Order, w, cx| {
                this.data.order = order;
                this.filter(cx);
                w.focus(&this.focus, cx);
            }),
        )
        .top_inset(58.)
        .style(if width < 480. {
            PickerStyle::Caption
        } else {
            PickerStyle::End
        });
        let title = if self.data.category == Category::All {
            basename(&self.history.current)
        } else {
            self.data.category.label().to_owned()
        };
        row()
            .px(px(18.))
            .gap(px(8.))
            .h(px(68.))
            .flex_shrink_0()
            .child(bold(title, 21., p.ink).flex_1().truncate())
            .child(modes)
            .child(order)
    }

    fn cell(&self, i: usize, show_date: bool, p: Palette, cx: &mut Context<Self>) -> Stateful<Div> {
        let item = self.data.item(i);
        let selected = self.data.selected == Some(i);
        let name = item.name.clone();
        let label = if self.grid {
            text(name.clone(), 13., p.ink).w_full().text_center()
        } else {
            text(name.clone(), 13.5, p.ink).flex_1()
        };
        row()
            .id(SharedString::from(item.path.to_string_lossy().into_owned()))
            .role(Role::Button)
            .aria_label(name.clone())
            .aria_selected(selected)
            .cursor_pointer()
            .flex_1()
            .relative()
            .tooltip(move |w, cx| Tooltip::new(name.clone()).build(w, cx))
            .rounded(p.radius(6., 10.))
            .overflow_hidden()
            .when(selected, |d| {
                d.bg(rgb(p.selected))
                    .border_1()
                    .border_color(tint(p.blue, 88))
            })
            .when(!selected, |d| {
                d.border_1()
                    .border_color(rgba(0))
                    .hover(move |s| s.bg(rgb(p.hover)))
            })
            .when(self.grid, |d| {
                d.h(px(108.))
                    .flex_col()
                    .justify_center()
                    .gap(px(10.))
                    .px(px(6.))
            })
            .when(!self.grid, |d| d.h(px(42.)).gap(px(10.)).px(px(10.)))
            .child(item.group.mark(if self.grid { 48. } else { 26. }, p))
            .child(
                label
                    .truncate()
                    .when(selected, |d| d.font_weight(FontWeight::SEMIBOLD)),
            )
            .when(!self.grid && show_date, |d| {
                d.child(
                    text(
                        item.modified.map(date).unwrap_or_else(|| "—".into()),
                        12.5,
                        p.muted,
                    )
                    .w(px(98.))
                    .flex_shrink_0()
                    .truncate(),
                )
            })
            .when(!self.grid, |d| {
                d.child(
                    text(
                        item.size.map(bytes).unwrap_or_else(|| "—".into()),
                        12.5,
                        p.muted,
                    )
                    .w(px(72.))
                    .flex_shrink_0()
                    .text_right()
                    .truncate(),
                )
            })
            .on_click(cx.listener(move |this, event: &ClickEvent, w, cx| {
                this.select(Some(i), w, cx);
                if event.click_count() == 2 {
                    this.activate(w, cx);
                }
            }))
    }

    fn entries(&self, width: f32, p: Palette, cx: &mut Context<Self>) -> Div {
        let show_date = width >= 500.;
        let count = self.data.visible.len().div_ceil(self.columns);
        let list = uniform_list(
            "entries",
            count,
            cx.processor(move |this, range: Range<usize>, _, cx| {
                range
                    .map(|index| {
                        let first = index * this.columns;
                        let mut line = row().w_full().px(px(10.)).py(px(1.)).gap(px(4.));
                        for i in first..first + this.columns {
                            line = if i < this.data.visible.len() {
                                line.child(this.cell(i, show_date, p, cx))
                            } else {
                                line.child(gap())
                            };
                        }
                        line
                    })
                    .collect()
            }),
        )
        .track_scroll(&self.scroll)
        .size_full();
        col()
            .flex_1()
            .when(!self.grid, |d| {
                d.child(
                    row()
                        .flex_shrink_0()
                        .h(px(32.))
                        .mx(px(10.))
                        .rounded(p.radius(5., 9.))
                        .bg(rgb(p.soft))
                        .px(px(11.))
                        .gap(px(10.))
                        .child(bold("Name", 12., p.muted).flex_1())
                        .when(show_date, |d| {
                            d.child(bold("Modified", 12., p.muted).w(px(98.)))
                        })
                        .child(bold("Size", 12., p.muted).w(px(72.)).text_right()),
                )
            })
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .relative()
                    .mt(px(5.))
                    .child(list)
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .child(Scrollbar::vertical(&self.scroll)),
                    ),
            )
    }

    fn empty(&self, p: Palette, cx: &mut Context<Self>) -> Div {
        let filtered = !self.data.query.trim().is_empty() || self.data.category != Category::All;
        let failed = self.error.is_some();
        let (glyph, title, detail) = if self.load.is_some() {
            (Icon::Folder, "Reading folder…", "")
        } else if let Some(error) = &self.error {
            (Icon::Info, "Can’t read this folder", error.as_str())
        } else if filtered {
            (
                Icon::Search,
                "No matching items",
                "Try another name or clear the filters.",
            )
        } else {
            (
                Icon::FolderOpen,
                "No visible items",
                "Open another folder or show hidden items.",
            )
        };
        col()
            .flex_1()
            .gap(px(10.))
            .justify_center()
            .items_center()
            .px(px(24.))
            .child(icon(glyph, 36., p.muted))
            .child(bold(title, 17., p.ink))
            .child(text(detail.to_owned(), 13., p.muted).text_center())
            .when(failed || filtered, |d| {
                d.child(
                    button(
                        "reset",
                        Icon::RefreshCw,
                        if failed { "Retry" } else { "Clear filters" },
                        false,
                        cx,
                    )
                    .on_click(cx.listener(move |this, _, w, cx| {
                        if failed {
                            this.reload(cx);
                        } else {
                            this.reset_query(w, cx);
                            this.filter(cx);
                        }
                    })),
                )
            })
    }

    fn document(&self, width: f32, p: Palette, cx: &mut Context<Self>) -> Div {
        let n = self.data.visible.len();
        let count = if self.error.is_some() {
            "Read failed".to_owned()
        } else if self.load.is_some() {
            "Reading…".to_owned()
        } else {
            format!("{n} {}", if n == 1 { "item" } else { "items" })
        };
        let skipped = self.data.listing.skipped;
        sheet(p)
            .flex_1()
            .h_full()
            .child(self.heading(width, p, cx))
            .child(if n > 0 && self.load.is_none() {
                self.entries(width, p, cx)
            } else {
                self.empty(p, cx)
            })
            .child(hairline(p))
            .child(
                row()
                    .h(px(40.))
                    .px(px(18.))
                    .gap(px(8.))
                    .flex_shrink_0()
                    .child(text(count, 12., p.muted))
                    .when(skipped > 0, |d| {
                        d.child(text(format!("{skipped} skipped"), 12., p.amber))
                    })
                    .child(gap())
                    .child(icon(Icon::Lock, 13., p.muted))
                    .child(text("Read only", 12., p.muted)),
            )
    }

    fn breakdown(&self, p: Palette) -> Div {
        let n = self.data.visible.len();
        let mut bar = row()
            .w_full()
            .h(px(8.))
            .rounded_full()
            .overflow_hidden()
            .gap(px(2.));
        let mut table = col().gap(px(11.)).w_full();
        for (group, count) in Category::GROUPS.into_iter().zip(self.data.counts) {
            if count == 0 {
                continue;
            }
            let color = group.color(p);
            bar = bar.child(
                div()
                    .flex_1()
                    .flex_grow(count as f32 / n as f32)
                    .h_full()
                    .bg(rgb(color)),
            );
            table = table.child(
                row()
                    .gap(px(8.))
                    .child(dot(color))
                    .child(text(group.label(), 13., p.muted))
                    .child(gap())
                    .child(bold(count.to_string(), 13., p.ink)),
            );
        }
        col()
            .gap(px(16.))
            .w_full()
            .child(
                col()
                    .gap(px(2.))
                    .child(bold(bytes(self.data.total_bytes), 23., p.ink))
                    .child(text("Visible files only", 12., p.muted)),
            )
            .when(n > 0, |d| d.child(bar).child(table))
    }

    fn details(&self, p: Palette, cx: &mut Context<Self>) -> Div {
        let item = self.data.selection();
        let is_folder = item.is_some_and(|v| v.group == Category::Folders);
        let field = |name: &'static str, value: String| {
            row()
                .gap(px(6.))
                .w_full()
                .child(text(name, 12.5, p.muted).flex_shrink_0())
                .child(gap())
                .child(bold(value, 12.5, p.ink).truncate())
        };
        let mut body = col().gap(px(16.)).items_center().w_full().py(px(8.));
        if let Some(item) = item {
            body = body
                .child(item.group.mark(76., p))
                .child(
                    bold(item.name.clone(), 15., p.ink)
                        .text_center()
                        .w_full()
                        .truncate(),
                )
                .child(hairline(p))
                .child(field("Kind", item.kind.clone()))
                .when_some(item.size, |d, value| d.child(field("Size", bytes(value))))
                .when_some(item.modified, |d, time| {
                    d.child(field("Modified", date(time)))
                })
                .when_some(self.excerpt.as_ref(), |d, excerpt| {
                    d.child(
                        col()
                            .w_full()
                            .gap(px(8.))
                            .child(bold("Preview", 13., p.ink))
                            .child(
                                text(excerpt.clone(), 12.5, p.ink)
                                    .line_height(px(19.))
                                    .p(px(10.))
                                    .bg(rgb(p.soft))
                                    .rounded(px(8.))
                                    .overflow_hidden(),
                            ),
                    )
                });
        } else {
            body = body
                .child(folder(98.))
                .child(
                    bold(basename(&self.history.current), 16., p.ink)
                        .w_full()
                        .text_center()
                        .truncate(),
                )
                .child(hairline(p))
                .when(self.error.is_none() && self.load.is_none(), |d| {
                    d.child(self.breakdown(p))
                })
                .when(self.error.is_some(), |d| {
                    d.child(text("Details unavailable", 13., p.muted))
                });
        }
        sheet(p)
            .w(px(222.))
            .flex_shrink_0()
            .h_full()
            .child(
                row()
                    .h(px(58.))
                    .px(px(18.))
                    .flex_shrink_0()
                    .child(bold(
                        if item.is_some() {
                            "Details"
                        } else {
                            "Overview"
                        },
                        15.,
                        p.ink,
                    ))
                    .child(gap())
                    .when(item.is_some(), |d| {
                        d.child(
                            tool("clear", Icon::X, "Clear selection (Esc)", false, cx)
                                .on_click(cx.listener(|this, _, w, cx| this.select(None, w, cx))),
                        )
                    }),
            )
            .child(
                div()
                    .relative()
                    .min_h_0()
                    .flex_1()
                    .child(
                        div()
                            .id("details-scroll")
                            .size_full()
                            .px(px(18.))
                            .track_scroll(&self.details_scroll)
                            .overflow_y_scroll()
                            .child(body),
                    )
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .child(Scrollbar::vertical(&self.details_scroll)),
                    ),
            )
            .child(
                col()
                    .p(px(16.))
                    .gap(px(8.))
                    .flex_shrink_0()
                    .when(is_folder, |d| {
                        d.child(
                            button("open", Icon::FolderOpen, "Open folder", true, cx)
                                .justify_center()
                                .on_click(cx.listener(|this, _, w, cx| this.activate(w, cx))),
                        )
                    })
                    .child(
                        button("copy", Icon::Copy, "Copy path", false, cx)
                            .justify_center()
                            .on_click(cx.listener(|this, _, _, cx| this.copy_path(cx))),
                    ),
            )
    }
}

impl Render for Files {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::get(cx);
        let width = f32::from(w.viewport_size().width);
        let compact = width < 964. || w.viewport_size().height < px(546.);
        let document = width
            - 32.
            - 14.
            - if compact { 62. } else { 180. }
            - if self.inspector { 236. } else { 0. };
        let columns = if self.grid {
            ((document - 20.) / 118.).floor().max(1.) as usize
        } else {
            1
        };
        if self.columns != columns {
            self.columns = columns;
            self.reveal();
        }
        let notice = self
            .notice
            .layer(Placement::Bottom, w, cx, |this| &mut this.notice);
        row()
            .relative()
            .size_full()
            .bg(p.base())
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .when(p.glass, |d| {
                d.child(
                    div()
                        .absolute()
                        .inset_0()
                        .bg(Scene::Alpine.background(p))
                        .child(
                            div()
                                .size_full()
                                .bg(tint(p.canvas, if p.dark { 84 } else { 66 })),
                        ),
                )
            })
            .child(
                row()
                    .size_full()
                    .p(px(16.))
                    .gap(px(14.))
                    .child(self.rail(compact, p, cx))
                    .child(
                        col()
                            .flex_1()
                            .h_full()
                            .gap(px(14.))
                            .child(self.bar(compact, p, cx))
                            .child(
                                row()
                                    .flex_1()
                                    .min_h_0()
                                    .gap(px(14.))
                                    .child(self.document(document, p, cx))
                                    .when(self.inspector, |d| d.child(self.details(p, cx))),
                            ),
                    ),
            )
            .children(notice)
    }
}
