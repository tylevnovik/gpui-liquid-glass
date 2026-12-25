use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Demo {
    Charts,
    Graph,
    Metrics,
    Timeline,
    Table,
    Pagination,
    Split,
    Autocomplete,
    Form,
    Menu,
    Empty,
    Shell,
}

impl Demo {
    pub(crate) const ALL: [Self; 12] = [
        Self::Charts,
        Self::Graph,
        Self::Metrics,
        Self::Timeline,
        Self::Table,
        Self::Pagination,
        Self::Split,
        Self::Autocomplete,
        Self::Form,
        Self::Menu,
        Self::Empty,
        Self::Shell,
    ];
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Charts => "Charts",
            Self::Graph => "Graph view",
            Self::Metrics => "Metric cards",
            Self::Timeline => "Timeline",
            Self::Table => "Data table",
            Self::Pagination => "Pagination",
            Self::Split => "Split view",
            Self::Autocomplete => "Autocomplete",
            Self::Form => "Form",
            Self::Menu => "Action menu",
            Self::Empty => "Empty state",
            Self::Shell => "Window shell",
        }
    }
    fn glyph(self) -> Icon {
        match self {
            Self::Charts => Icon::ChartNoAxesCombined,
            Self::Graph => Icon::Network,
            Self::Metrics => Icon::LayoutDashboard,
            Self::Timeline => Icon::Route,
            Self::Table => Icon::ClipboardList,
            Self::Pagination => Icon::BookOpen,
            Self::Split => Icon::PanelRight,
            Self::Autocomplete => Icon::TextSearch,
            Self::Form => Icon::ListChecks,
            Self::Menu => Icon::Layers,
            Self::Empty => Icon::Archive,
            Self::Shell => Icon::Laptop,
        }
    }
    fn help(self) -> &'static str {
        match self {
            Self::Charts => {
                "Compare weekday traffic. Hover to inspect a value, then click to keep it in view."
            }
            Self::Graph => {
                "Follow a connection with the pointer, or use Tab and the arrow keys to explore."
            }
            Self::Metrics => "Choose a reporting period and select a figure to see how it changed.",
            Self::Timeline => {
                "Open a milestone for its notes. Reverse the order to start at the other end."
            }
            Self::Table => {
                "Sort by a column, expand a route and switch column groups without losing the route."
            }
            Self::Pagination => {
                "Select Jump to type a page or drag the rail. Escape keeps the current page."
            }
            Self::Split => {
                "Scroll either pane independently. Use ↑ and ↓ to browse, Home and End to skip."
            }
            Self::Autocomplete => {
                "Type a city, browse with ↑ and ↓, then press Enter. Click a chip to remove it."
            }
            Self::Form => {
                "Create a local task. Try saving an empty name to check the validation state."
            }
            Self::Menu => {
                "Run a command more than once. The trigger keeps its title after every action."
            }
            Self::Empty => {
                "Try a different reason for an empty collection, then use the suggested action."
            }
            Self::Shell => {
                "Collapse the component sidebar, follow the breadcrumb or search the collection."
            }
        }
    }

    // Small expressions for a GPUI render method. The host owns p, cx and state.
    fn source(self, view: &Gallery) -> String {
        match self {
            Self::Charts if view.visuals.kind == 2 => r#"HeatMap::new("week", cells)
    .named_columns().row_height(32.).mark(self.point)
    .build(p, cx.listener(Self::select_cell))"#
                .into(),
            Self::Charts => format!(
                r#"Chart::new("week", labels, series)
    .kind(ChartKind::{}).height(162.).mark(self.point)
    .on_pick(cx.listener(Self::select_day))
    .build(p, width)"#,
                if view.visuals.kind == 0 {
                    "Lines"
                } else {
                    "Bars"
                }
            ),
            Self::Graph => format!(
                r#"let scene = GraphScene {{
    nodes, edges, width, directed: {},
}};
self.graph.build(p, scene, std::convert::identity,
    cx.listener(Self::select_node))"#,
                view.visuals.directed
            ),
            Self::Metrics => r#"let cards = MetricCard::new(p, width);
cards.group()
    .child(cards.item("Visits", visits, delta, p.blue))
    .child(cards.item("Orders", orders, change, p.plus))"#
                .into(),
            Self::Timeline => r#"let mut log = Timeline::new(p).date_width(74.);
for (date, title) in milestones {
    log.push(date, p.blue, text(title, 14., p.ink));
}
log.build()"#
                .into(),
            Self::Table => r#"let grid = DataTable::new(p);
let header = grid.header(tap("route"), sort_spec);
let line = grid.tr().child(grid.cell(route));
grid.append(grid.table().child(header), line, open, || detail)"#
                .into(),
            Self::Pagination => format!(
                r#"Pagination::new("pages", 997, self.offset, 8)
    .density(Density::{}, width)
    .build(&self.input, self.editor, &self.scroll, cx,
        cx.listener(Self::paginate))"#,
                ["Full", "Compact", "Inline"][view.inputs.density]
            ),
            Self::Split => r#"self.split.tick(w, cx);
let left = self.split.list.body(list);
let right = self.split.detail.body(detail);
SplitView::panes(left, right)"#
                .into(),
            Self::Autocomplete => r#"let field = search_field(p, &self.input);
self.autocomplete.build("cities", field, options, cx,
    cx.listener(Self::suggest),
    cx.listener(Self::scroll_suggestions))"#
                .into(),
            Self::Form => r#"let form = Form::new(p);
form.fields(width, 230., 2)
    .child(form.field("Task", Input::new(&self.task)))
    .child(form.field("Priority", picker))"#
                .into(),
            Self::Menu => r#"action_menu("actions", "Add a stop", vec![
    Choice::heading("Coast"),
    Choice::command("Harbor", "Harbor"),
    Choice::command("Dunes", "Dunes"),
], cx.listener(Self::add_stop))"#
                .into(),
            Self::Empty => r#"empty_state(Icon::Archive, title, explanation, p)
    .child(button("restore", Icon::RefreshCw, action, true, cx)
        .on_click(cx.listener(Self::restore)))"#
                .into(),
            Self::Shell => r#"let shell = WindowShell::measure(self.collapsed,
    &mut self.slide, w, cx);
let bar = WindowShell::titlebar(width, w.is_maximized(),
    leading, Some((field, focused)), tools, cx);
shell.overlay(p, &self.scroll, bar)"#
                .into(),
        }
    }
}

impl Gallery {
    pub(super) fn matches(&self) -> impl Iterator<Item = Demo> + use<> {
        let filter = self.filter.clone();
        Demo::ALL.into_iter().filter(move |d| {
            d.name().to_lowercase().contains(&filter)
                || d.name().to_lowercase().replace(' ', "").contains(&filter)
        })
    }

    pub(super) fn rail(
        &self,
        width: f32,
        alpha: f32,
        p: Palette,
        w: &Window,
        cx: &Context<Self>,
    ) -> Div {
        let compact = w.viewport_size().height < px(714.);
        let mut tabs = Tabs::new(
            "component-list",
            col().gap(px(if compact { 2. } else { 4. })).w_full(),
        )
        .vertical();
        let mut count = 0;
        for demo in self.matches() {
            count += 1;
            let on = demo == self.current;
            let item = WindowShell::entry(
                ("demo-nav", demo as usize),
                p,
                demo.glyph(),
                demo.name(),
                on,
                alpha,
            )
            .h(px(if compact { 31. } else { 37. }));
            tabs.item(
                on,
                item,
                cx.listener(move |s, _, w, cx| s.select(demo, w, cx)),
            );
        }
        let toggle = tool(
            "sidebar-toggle",
            if self.collapsed {
                Icon::PanelLeftOpen
            } else {
                Icon::PanelLeftClose
            },
            "Toggle sidebar",
            false,
            cx,
        )
        .on_click(cx.listener(|s, _, w, cx| s.collapse(w, cx)));
        let mut heading = row().w_full().flex_shrink_0().h(px(31.)).justify_center();
        if alpha > 0. {
            heading = heading.child(
                bold("Library", 15., p.ink)
                    .ml(px(8.))
                    .flex_1()
                    .truncate()
                    .opacity(alpha),
            );
        }
        let mut rail = sidebar(p)
            .w(px(width))
            .p(px(10.))
            .gap(px(if compact { 7. } else { 12. }))
            .overflow_hidden()
            .child(heading.child(probe("collapse", toggle)));
        if alpha > 0. {
            rail =
                rail.child(probe("component-filter", search_field(p, &self.query)).opacity(alpha));
        } else {
            rail = rail.child(row().justify_center().h(px(34.)).child(
                tool("sidebar-find", Icon::Search, "Find a component", false, cx).on_click(
                    cx.listener(|s, _, w, cx| {
                        s.collapsed = false;
                        s.query.update(cx, |f, cx| f.focus(w, cx));
                        cx.notify();
                    }),
                ),
            ));
        }
        if count == 0 {
            rail.child(text("No matches", 13., p.muted).mx_auto().mt(px(12.)))
        } else {
            rail.child(tabs)
        }
    }

    pub(super) fn heading(&self, p: Palette, cx: &Context<Self>) -> Div {
        let demo = self.current;
        let reset = tool("reset-demo", Icon::RotateCcw, "Reset example", false, cx)
            .on_click(cx.listener(|s, _, w, cx| s.reset(w, cx)));
        col()
            .gap(px(5.))
            .flex_shrink_0()
            .child(
                row()
                    .gap(px(10.))
                    .child(bold(demo.name(), 27., p.ink).line_height(px(35.)))
                    .child(gap())
                    .child(probe("reset-example", reset)),
            )
            .child(text(demo.help(), 13.5, p.muted).line_height(px(20.)))
    }
    fn reset(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let clear = |field: &Entity<InputState>, w: &mut Window, cx: &mut App| {
            field.update(cx, |f, cx| f.set_value("", w, cx))
        };
        match self.current {
            Demo::Charts => {
                self.visuals.kind = 0;
                self.visuals.point = None;
                self.visuals.single_series = false;
            }
            Demo::Graph => {
                self.visuals.active = None;
                self.visuals.directed = false;
            }
            Demo::Metrics => {
                self.visuals.metric = 0;
                self.visuals.quarter = false;
            }
            Demo::Timeline => {
                self.visuals.milestone = None;
                self.visuals.reversed = false;
            }
            Demo::Table => {
                self.data.sort = 0;
                self.data.direction = Direction::Unsorted;
                self.data.group = None;
                self.data.expanded = None;
            }
            Demo::Pagination => {
                self.inputs.offset = 0;
                self.inputs.density = 0;
            }
            Demo::Split => {
                self.data.current = 0;
                self.data.compact = false;
                self.split.list.reset();
                self.split.detail.reset();
            }
            Demo::Autocomplete => {
                self.inputs.tags.clear();
                clear(&self.tag_input, w, cx);
            }
            Demo::Form => {
                self.inputs.priority = 0;
                self.inputs.reminder = false;
                self.inputs.submitted = None;
                self.inputs.problem = false;
                clear(&self.task, w, cx);
            }
            Demo::Menu => self.inputs.commands.clear(),
            Demo::Empty => {
                self.data.empty = 0;
                self.data.restored = false;
            }
            Demo::Shell => {
                self.collapsed = false;
                self.data.folder = 0;
                clear(&self.search, w, cx);
            }
        }
        self.select(self.current, w, cx);
    }
    pub(super) fn snippet(&self, p: Palette, cx: &Context<Self>) -> Div {
        let source = self.current.source(self);
        let copy = source.clone();
        let button = button("demo-copy", Icon::Copy, "Copy Rust", false, cx).on_click(cx.listener(
            move |s, _, _, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(copy.clone()));
                s.notice.done("Rust snippet copied");
                cx.notify();
            },
        ));
        col()
            .w_full()
            .flex_shrink_0()
            .gap(px(8.))
            .child(
                row()
                    .child(bold("Usage", 15., p.ink))
                    .child(gap())
                    .child(button),
            )
            .child(
                text(source, 12.5, p.ink)
                    .font_family("Consolas")
                    .line_height(px(18.))
                    .p(px(15.))
                    .rounded(p.radius(7., 17.))
                    .bg(p.shade(11)),
            )
    }
}
