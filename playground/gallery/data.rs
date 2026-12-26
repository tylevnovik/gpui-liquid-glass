use super::*;

pub(super) const PLACES: [&str; 14] = [
    "Estuary",
    "Beacon",
    "Harbor",
    "Forest",
    "Market",
    "Cliff",
    "Garden",
    "Boardwalk",
    "Bridge",
    "Station",
    "Lakeside",
    "Grove",
    "Summit",
    "Waterfall",
];
const HEADERS: [&str; 7] = [
    "Route", "Distance", "Stops", "Climb", "Time", "Walkers", "Rating",
];
const ROUTES: [[u16; 6]; 4] = [
    [7, 5, 83, 90, 127, 92],
    [3, 3, 122, 45, 52, 98],
    [12, 7, 35, 140, 113, 86],
    [9, 4, 168, 115, 71, 91],
];
const COLLECTIONS: [(&str, [&str; 3]); 3] = [
    (
        "Field notes",
        ["Coastal survey", "Forest paths", "Guide draft"],
    ),
    ("Maps", ["Waterfront", "Rail stations", "Parks"]),
    ("Photos", ["Blue hour", "Autumn light", "Old pier"]),
];

impl Gallery {
    pub(super) fn table(&self, p: Palette, cx: &Context<Self>) -> Div {
        let data = &self.data;
        let form = Form::new(p);
        let table = DataTable::new(p);
        let indices = [0, 1, 2, 3, 4, 5, 6];
        let groups = column_groups(&indices, 4, 0, [1, 4, 6], "Overview", |items| {
            if *items[0] == 1 {
                "Terrain".into()
            } else {
                "Activity".into()
            }
        });
        let current = active_group(&groups, data.group, 4);
        let tabs = Tabs::labels(
            "table-tabs",
            p,
            groups
                .iter()
                .enumerate()
                .map(|(i, g)| (g.name.clone(), i == current, g.start)),
            false,
            cx.listener(|s, &start, _, cx| {
                s.data.group = start;
                cx.notify();
            }),
        );
        let fields = &groups[current].columns;
        let header = table.header_row();
        #[cfg(feature = "capture")]
        let header =
            header.on_children_prepainted(|b, _, cx| glass::capture::record("sort", &b, cx));
        let mut header = header;
        for &&column in fields {
            let name = HEADERS[column];
            let direction = if column == data.sort {
                data.direction
            } else {
                Direction::Unsorted
            };
            let spec = Header {
                name: name.into(),
                subtitle: None,
                description: format!("Sort by {name}"),
                direction,
            };
            let button = tap(("sort-column", column))
                .aria_label(format!("Sort by {name}"))
                .on_click(cx.listener(move |s, _, _, cx| {
                    s.data.sort = column;
                    s.data.direction = direction.toggle();
                    cx.notify();
                }));
            header = header.child(table.header(button, spec));
        }
        let mut order = [0, 1, 2, 3];
        if data.direction != Direction::Unsorted {
            order.sort_by(|&a, &b| {
                let ord = if data.sort == 0 {
                    PLACES[a].cmp(PLACES[b])
                } else {
                    ROUTES[a][data.sort - 1].cmp(&ROUTES[b][data.sort - 1])
                };
                if data.direction == Direction::Descending {
                    ord.reverse()
                } else {
                    ord
                }
            });
        }
        let mut body = table.table().child(header);
        for i in order {
            let open = data.expanded == Some(i);
            let values = ROUTES[i];
            let mut line = table.tr();
            for &&column in fields {
                if column == 0 {
                    let control = tap(("route", i))
                        .aria_label(PLACES[i])
                        .aria_expanded(open)
                        .w_full()
                        .h(px(27.))
                        .gap(px(5.))
                        .rounded(px(8.))
                        .relative()
                        .with_feedback(p.row_feedback().confined())
                        .child(icon(
                            if open {
                                Icon::ChevronDown
                            } else {
                                Icon::ChevronRight
                            },
                            13.,
                            p.blue,
                        ))
                        .child(text(PLACES[i], 12.5, if open { p.blue } else { p.ink }))
                        .on_click(cx.listener(move |s, _, _, cx| {
                            s.data.expanded = (!open).then_some(i);
                            cx.notify();
                        }));
                    line = line.child(
                        probe(["route-0", "route-1", "route-2", "route-3"][i], control)
                            .flex_1()
                            .min_w_0(),
                    );
                } else {
                    let suffix = ["", " km", "", " m", " min", "", "%"][column];
                    line = line.child(table.cell(format!("{}{suffix}", values[column - 1])));
                }
            }
            body = table.append(body, line, open, || {
                let labels = ["km", "stops", "m of climbing", "min", "walkers", "% rating"];
                let summary = (1..=values.len())
                    .filter(|column| !fields.contains(&column))
                    .map(|column| {
                        let unit = labels[column - 1];
                        let gap = if unit.starts_with('%') { "" } else { " " };
                        format!("{}{gap}{unit}", values[column - 1])
                    })
                    .collect::<Vec<_>>()
                    .join("  ·  ");
                probe("route-detail", table.detail(summary, 13. + 5.))
            });
        }
        form.card().gap(px(16.)).child(tabs).child(body)
    }

    pub(super) fn open_place(&mut self, i: usize, w: &mut Window, cx: &mut Context<Self>) {
        self.data.current = i;
        self.split.reveal(i);
        w.focus(&self.focus, cx);
        cx.notify();
    }

    pub(super) fn split_view(&self, width: f32, p: Palette, cx: &Context<Self>) -> Div {
        let form = Form::new(p);
        let data = &self.data;
        let height = if data.compact { 31. } else { 42. };
        let list = col().gap(px(3.));
        #[cfg(feature = "capture")]
        let list = {
            let scroll = self.split.list.scroll.clone();
            list.on_children_prepainted(move |_, _, cx| {
                glass::capture::record_scroll("places", &scroll, cx)
            })
        };
        let mut list = list.id("places");
        for (i, name) in PLACES.into_iter().enumerate() {
            let active = i == data.current;
            list = list.child(
                tap(("place", i))
                    .h(px(height))
                    .px(px(10.))
                    .gap(px(8.))
                    .flex_shrink_0()
                    .mr(px(10.))
                    .aria_label(name)
                    .aria_selected(active)
                    .rounded(p.radius(6., 13.))
                    .relative()
                    .when(active, |d| d.bg(tint(p.blue, 25)))
                    .with_feedback(p.row_feedback())
                    .child(icon(
                        Icon::Folder,
                        16.,
                        if active { p.blue } else { p.muted },
                    ))
                    .child(text(name, 13., p.ink))
                    .on_scroll(cx.listener(|s, e, _, cx| s.split.list.wheel(e, cx)))
                    .on_click(cx.listener(move |s, _, w, cx| s.open_place(i, w, cx))),
            );
        }
        let title = PLACES[data.current];
        let mut detail = col()
            .gap(px(7.))
            .pr(px(14.))
            .child(bold(title, 18., p.ink))
            .child(form.hint("Route notes · 12 entries"));
        for i in 0..12 {
            let j = (data.current + i + 1) % PLACES.len();
            let body = row()
                .h(px(35.))
                .px(px(10.))
                .flex_shrink_0()
                .gap(px(9.))
                .rounded(p.radius(6., 9.))
                .bg(p.shade(8))
                .child(icon(Icon::Route, 14., graph::color(p, i)))
                .child(text(format!("To {}", PLACES[j]), 13., p.ink))
                .child(gap())
                .child(form.hint(format!("{} min", 7 + (j + i) * 3)));
            detail = detail.child(body);
        }
        let l = col()
            .w(px((width * 0.31).clamp(155., 245.)))
            .child(self.split.list.body(list));
        let r = self
            .split
            .detail
            .wrap("place-detail", detail, cx, |v| &mut v.split.detail);
        let compact = Switch::new(
            "split-compact",
            "Compact rows",
            data.compact,
            cx.listener(|s, _, _, cx| {
                s.data.compact = !s.data.compact;
                s.split.list.reveal(s.data.current);
                cx.notify();
            }),
        );
        form.card()
            .gap(px(14.))
            .child(
                row()
                    .child(form.section("Walking routes"))
                    .child(gap())
                    .child(compact),
            )
            .child(SplitView::panes(l, r).flex_none().h(px(242.)))
    }

    pub(super) fn empty(&self, p: Palette, cx: &Context<Self>) -> Div {
        let form = Form::new(p);
        let index = self.data.empty;
        let modes = Tabs::labels(
            "empty-modes",
            p,
            ["Collection", "Search", "Offline"]
                .into_iter()
                .enumerate()
                .map(|(i, s)| (s, i == index, i)),
            false,
            cx.listener(|s, &i, _, cx| {
                s.data.empty = i;
                s.data.restored = false;
                cx.notify();
            }),
        );
        let (glyph, title, detail, action) = [
            (
                Icon::Archive,
                "No saved walks",
                "Save your first walking route to find it here.",
                "Add example",
            ),
            (
                Icon::Search,
                "No matches",
                "There are no walks with the current filters.",
                "Clear filters",
            ),
            (
                Icon::Laptop,
                "You’re offline",
                "Three previously opened walks are available on this device.",
                "Show local walks",
            ),
        ][index];
        let view = if self.data.restored {
            let mut list = form.stack().child(form.section("Saved walks"));
            for name in PLACES.iter().take(if index == 0 { 1 } else { 3 }) {
                list = list.child(
                    row()
                        .gap(px(10.))
                        .child(icon(Icon::Route, 17., p.blue))
                        .child(text(*name, 13.5, p.ink)),
                );
            }
            list.child(row().child(
                button("again", Icon::RotateCcw, "Show empty state", false, cx).on_click(
                    cx.listener(|s, _, _, cx| {
                        s.data.restored = false;
                        cx.notify();
                    }),
                ),
            ))
        } else {
            let recover = button("recover", Icon::RefreshCw, action, true, cx).on_click(
                cx.listener(|s, _, _, cx| {
                    s.data.restored = true;
                    cx.notify();
                }),
            );
            empty_state(glyph, title, detail, p).child(probe("empty-action", recover))
        };
        form.card()
            .child(modes)
            .child(col().h(px(222.)).child(view))
    }

    pub(super) fn shell(&self, width: f32, p: Palette, cx: &Context<Self>) -> Div {
        let form = Form::new(p);
        let collapse = tool(
            "shell-collapse",
            if self.collapsed {
                Icon::PanelLeftOpen
            } else {
                Icon::PanelLeftClose
            },
            "Toggle component sidebar",
            false,
            cx,
        )
        .on_click(cx.listener(|s, _, w, cx| s.collapse(w, cx)));
        let mut path = toolbar(p)
            .child(probe("shell-toggle", collapse))
            .child(rule(p));
        let home = form
            .link("shell-home", "Collections")
            .h(px(31.))
            .px(px(9.))
            .on_click(cx.listener(|s, _, _, cx| {
                s.data.folder = 0;
                cx.notify();
            }));
        path = path.child(probe("shell-home", home));
        if self.data.folder > 0 {
            path = path
                .child(WindowShell::breadcrumb(p, COLLECTIONS[self.data.folder - 1].0).pr(px(8.)));
        }
        let bar = row().gap(px(9.)).child(path).child(gap()).child(
            div()
                .w(px((width * 0.43).clamp(206., 356.)))
                .child(probe("collection-search", search_field(p, &self.search))),
        );
        let list = form.stack();
        #[cfg(feature = "capture")]
        let list =
            list.on_children_prepainted(|b, _, cx| glass::capture::record("shell-folders", &b, cx));
        let mut list = list;
        let mut count = 0;
        if self.data.folder == 0 {
            for (i, (name, files)) in COLLECTIONS.iter().enumerate() {
                if !name.to_lowercase().contains(&self.lookup) {
                    continue;
                }
                count += 1;
                list = list.child(
                    tap(("collection", i))
                        .aria_label(*name)
                        .h(px(43.))
                        .w_full()
                        .relative()
                        .px(px(10.))
                        .gap(px(9.))
                        .rounded(p.radius(6., 13.))
                        .with_feedback(p.row_feedback())
                        .child(icon(Icon::Folder, 19., p.blue))
                        .child(text(*name, 14., p.ink))
                        .child(gap())
                        .child(form.hint(format!("{} items", files.len())))
                        .child(icon(Icon::ChevronRight, 15., p.muted))
                        .on_click(cx.listener(move |s, _, w, cx| {
                            s.data.folder = i + 1;
                            s.search.update(cx, |f, cx| f.set_value("", w, cx));
                            cx.notify();
                        })),
                );
            }
        } else {
            for file in COLLECTIONS[self.data.folder - 1].1 {
                if !file.to_lowercase().contains(&self.lookup) {
                    continue;
                }
                count += 1;
                list = list.child(
                    row()
                        .h(px(43.))
                        .gap(px(10.))
                        .px(px(10.))
                        .child(icon(Icon::FileText, 17., p.blue))
                        .child(text(file, 13., p.ink)),
                );
            }
        }
        if count == 0 {
            list = list.child(form.hint("No matches in this collection."));
        }
        form.stack()
            .gap(px(18.))
            .child(bar)
            .child(form.card().min_h(px(193.)).child(list))
    }
}
