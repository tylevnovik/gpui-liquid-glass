//! A client of the public APIs. All of the data below is local and synthetic.
use super::*;
use glass::{
    Autocomplete, Chart, ChartKind, Choice, DataTable, Form, GraphView, HeatCell, HeatMap,
    MetricCard, PageAction, Pagination, Pane, Picker, Series, SplitView, Suggestion,
    SuggestionAction, Suggestions, Switch, Timeline, WindowShell, action_menu, button,
    components::{tap, tint},
    empty_state,
    graph::{self, Edge, GraphEvent, GraphScene, Node},
    motion::Slide,
    pagination::{Density, Editor, Seek, parse_page},
    surfaces::{search_field, sidebar},
    table::{Direction, Header, active_group, column_groups},
};
use gpui::component::input::{Input, InputEvent, InputState};

mod catalog;
mod data;
mod inputs;
#[cfg(feature = "capture")]
mod replay;
mod visuals;
pub(super) use catalog::Demo;

#[derive(Default)]
struct Inputs {
    editor: Option<Editor>,
    offset: usize,
    density: usize,
    tag_open: bool,
    highlight: usize,
    tags: Vec<usize>,
    commands: Vec<&'static str>,
    priority: usize,
    reminder: bool,
    submitted: Option<String>,
    problem: bool,
}

#[derive(Default)]
struct Data {
    sort: usize,
    direction: Direction,
    group: Option<usize>,
    expanded: Option<usize>,
    current: usize,
    compact: bool,
    empty: usize,
    restored: bool,
    folder: usize,
}

#[derive(Default)]
struct Visuals {
    kind: usize,
    point: Option<usize>,
    single_series: bool,
    active: Option<String>,
    directed: bool,
    metric: usize,
    quarter: bool,
    reversed: bool,
    milestone: Option<usize>,
}

pub(super) struct Gallery {
    current: Demo,
    collapsed: bool,
    slide: Slide,
    focus: FocusHandle,
    query: Entity<InputState>,
    filter: String,
    document: Pane,
    notice: Notice,
    inputs: Inputs,
    page: Entity<InputState>,
    autocomplete: Autocomplete,
    tag_input: Entity<InputState>,
    tag_query: String,
    options: Pane,
    task: Entity<InputState>,
    data: Data,
    split: SplitView,
    search: Entity<InputState>,
    lookup: String,
    visuals: Visuals,
    graph: GraphView,
}

impl Gallery {
    pub(super) fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        let query = cx.new(|cx| InputState::new(w, cx).placeholder("Find a component"));
        let page = cx.new(|cx| InputState::new(w, cx).placeholder("Page"));
        let tag_input = cx.new(|cx| InputState::new(w, cx).placeholder("Find a city"));
        let task = cx.new(|cx| InputState::new(w, cx).placeholder("Name a task"));
        let search = cx.new(|cx| InputState::new(w, cx).placeholder("Search this collection"));
        cx.observe(&query, |s, field, cx| {
            let next = field.read(cx).value().trim().to_lowercase();
            if s.filter != next {
                s.filter = next;
                cx.notify();
            }
        })
        .detach();
        cx.observe(&search, |s, field, cx| {
            let next = field.read(cx).value().trim().to_lowercase();
            if s.lookup != next {
                s.lookup = next;
                cx.notify();
            }
        })
        .detach();
        cx.observe(&tag_input, |s, field, cx| {
            let next = field.read(cx).value().trim().to_lowercase();
            if s.tag_query != next {
                s.tag_query = next;
                s.inputs.highlight = 0;
                s.options.reset();
                if !s.tag_query.is_empty() {
                    s.inputs.tag_open = true;
                }
                cx.notify();
            }
        })
        .detach();
        cx.subscribe_in(&query, w, |s, _, event, w, cx| {
            if matches!(event, InputEvent::PressEnter { .. })
                && let Some(demo) = s.matches().next()
            {
                s.select(demo, w, cx);
            }
        })
        .detach();
        cx.subscribe_in(&page, w, |s, _, event, w, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) && s.inputs.editor.is_some() {
                s.paginate(&PageAction::Submit, w, cx);
            }
        })
        .detach();
        cx.subscribe_in(&tag_input, w, |s, _, event, w, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) && s.inputs.tag_open {
                s.suggest(&SuggestionAction::Pick(s.inputs.highlight), w, cx);
            }
        })
        .detach();
        cx.subscribe_in(&task, w, |s, _, event, w, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                s.submit(w, cx);
            }
            if matches!(event, InputEvent::Change) {
                s.inputs.problem = false;
                s.inputs.submitted = None;
                cx.notify();
            }
        })
        .detach();
        Self {
            current: Demo::Charts,
            collapsed: false,
            slide: Slide::default(),
            focus: graph::page_focus(cx),
            query,
            filter: String::new(),
            document: Pane::default(),
            notice: Notice::default(),
            page,
            inputs: Inputs::default(),
            tag_input,
            tag_query: String::new(),
            options: Pane::default(),
            autocomplete: Autocomplete::default(),
            task,
            data: Data::default(),
            split: SplitView::default(),
            search,
            lookup: String::new(),
            visuals: Visuals::default(),
            graph: GraphView::new(cx),
        }
    }

    pub(super) fn activate(&mut self, active: bool, w: &mut Window, cx: &mut Context<Self>) {
        self.inputs.editor = None;
        self.inputs.tag_open = false;
        self.notice.clear();
        self.document.glide.cancel();
        if active {
            w.focus(&self.focus, cx);
        }
        cx.notify();
    }

    fn select(&mut self, demo: Demo, w: &mut Window, cx: &mut Context<Self>) {
        self.current = demo;
        self.document.reset();
        self.activate(true, w, cx);
    }

    fn collapse(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.collapsed = !self.collapsed;
        if self.collapsed && !self.filter.is_empty() {
            self.query.update(cx, |f, cx| f.set_value("", w, cx));
        }
        w.focus(&self.focus, cx);
        cx.notify();
    }

    fn key(&mut self, event: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let k = &event.keystroke;
        let key = k.key.as_str();
        let focused = |f: &Entity<InputState>| f.focus_handle(cx).is_focused(w);
        if (k.modifiers.control || k.modifiers.platform) && key == "f" {
            self.collapsed = false;
            self.query.update(cx, |f, cx| {
                f.focus(w, cx);
                f.select_all(w, cx);
            });
        } else if focused(&self.query) {
            if key != "escape" {
                return;
            }
            self.query.update(cx, |f, cx| f.set_value("", w, cx));
            w.focus(&self.focus, cx);
        } else if self.inputs.editor.is_some() {
            match key {
                "escape" => self.paginate(&PageAction::Cancel, w, cx),
                "up" | "down" => {
                    let pages = self.pages();
                    Editor::step(&self.page, pages.page(), pages.last(), key == "up", w, cx);
                }
                _ => return,
            }
        } else if self.inputs.tag_open {
            let Some(action) =
                Autocomplete::key(key, self.inputs.highlight, self.city_options().len())
            else {
                return;
            };
            self.suggest(&action, w, cx);
        } else if self.current == Demo::Graph {
            let Some(event) = self
                .graph
                .key(k, w, cx, &self.focus, Some(&self.document.scroll))
            else {
                return;
            };
            if let GraphEvent::Activate(id) = event {
                self.visuals.active = Some(id);
            }
        } else if self.current == Demo::Split && self.focus.is_focused(w) {
            let Some(index) = SplitView::navigate(key, self.data.current, data::PLACES.len())
            else {
                return;
            };
            self.open_place(index, w, cx);
        } else {
            return;
        }
        w.prevent_default();
        cx.stop_propagation();
        cx.notify();
    }

    fn example(&self, width: f32, p: Palette, w: &Window, cx: &Context<Self>) -> Div {
        match self.current {
            Demo::Charts => self.charts(width, p, cx),
            Demo::Graph => self.network(width, p, cx),
            Demo::Metrics => self.metrics(width, p, cx),
            Demo::Timeline => self.timeline(p, cx),
            Demo::Table => self.table(p, cx),
            Demo::Pagination => self.pagination(width, p, cx),
            Demo::Split => self.split_view(width, p, cx),
            Demo::Autocomplete => self.autocomplete(p, w, cx),
            Demo::Form => self.form(width, p, cx),
            Demo::Menu => self.menu(p, cx),
            Demo::Empty => self.empty(p, cx),
            Demo::Shell => self.shell(width, p, cx),
        }
    }
}

impl Render for Gallery {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::get(cx);
        let shell = WindowShell::measure(self.collapsed, &mut self.slide, w, cx);
        let frame = f32::from(w.viewport_size().width);
        let side = (shell.side + 12. * shell.label_opacity).max(64.);
        let padding = if frame < 990. { 18. } else { 30. };
        let width = (frame - side - 2. * padding - 22.).clamp(360., 1024.);
        self.document.tick(w, cx);
        self.graph.hide();
        if self.current == Demo::Split {
            self.split.tick(w, cx);
        }
        if self.inputs.tag_open {
            self.options.tick(w, cx);
        }
        let rail = self.rail(side, shell.label_opacity, p, w, cx);
        let demo = self.current;
        let body = col()
            .w(px(width))
            .gap(px(18.))
            .flex_shrink_0()
            .pt(px(12.))
            .pb(px(28.))
            .child(self.heading(p, cx))
            .child(self.example(width, p, w, cx))
            .child(self.snippet(p, cx));
        let content = col()
            .w_full()
            .items_center()
            .child(glass::motion::enter(("demo", demo as usize), body));
        let pane = self
            .document
            .wrap("demo-scroll", content, cx, |v| &mut v.document);
        div()
            .relative()
            .size_full()
            .track_focus(&self.focus)
            .capture_key_down(cx.listener(Self::key))
            .child(
                row()
                    .size_full()
                    .items_stretch()
                    .pl(px(14.))
                    .pb(px(12.))
                    .child(rail)
                    .child(pane),
            )
            .children(
                self.notice
                    .layer(Placement::Bottom, w, cx, |g| &mut g.notice),
            )
    }
}
