//! A two-day program. Adapt content.rs before changing the rules in model.rs.
#![cfg_attr(
    all(windows, not(debug_assertions), not(feature = "capture")),
    windows_subsystem = "windows"
)]

mod content;
mod model;
#[cfg(feature = "capture")]
mod replay;
mod view;

use content::{DAYS, SESSIONS};
use gpui_liquid_glass::{
    Dialog, Pane, Question, Settings, SplitView, WindowConfig,
    gpui::{component::input::InputState, prelude::*, *},
};
use model::{Agenda, Change, Scope, Session};

const COMPACT: f32 = 830.;
const WINDOW: WindowConfig = WindowConfig {
    initial_size: (1060., 720.),
    min_size: (410., 510.),
    custom_titlebar: false,
};

struct Planner {
    data: Agenda,
    query: Entity<InputState>,
    focus: FocusHandle,
    list: UniformListScrollHandle,
    viewport: Option<Size<Pixels>>,
    detail: Pane,
    reading: bool,
    confirm: Dialog<Change>,
}

impl Planner {
    fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.set_global(gpui_liquid_glass::components::Labels::chinese());
        let data = Agenda::new(SESSIONS, DAYS.len()).expect("Check the built-in program");
        let query = cx.new(|cx| InputState::new(w, cx).placeholder(content::SEARCH));
        cx.observe(&query, |this, input, cx| {
            let next = input.read(cx).value();
            if this.data.query != next.as_str() {
                this.data.query = next.to_string();
                this.refilter(cx);
            }
        })
        .detach();
        let focus = cx.focus_handle().tab_stop(true);
        w.focus(&focus, cx);
        Self {
            data,
            query,
            focus,
            list: UniformListScrollHandle::new(),
            viewport: None,
            detail: Pane::default(),
            reading: false,
            confirm: Dialog::default(),
        }
    }

    fn reveal(&self) {
        if self.data.selected().is_some() {
            if self.data.cursor == 0 {
                self.list.scroll_to_item_strict(0, ScrollStrategy::Top);
            } else {
                self.list
                    .scroll_to_item(self.data.cursor, ScrollStrategy::Nearest);
            }
        }
    }

    fn refilter(&mut self, cx: &mut Context<Self>) {
        self.data.filter();
        self.reading = false;
        self.detail.reset();
        self.reveal();
        cx.notify();
    }

    fn scope(&mut self, scope: &Scope, w: &mut Window, cx: &mut Context<Self>) {
        if self.confirm.active() {
            return;
        }
        self.data.scope = *scope;
        self.refilter(cx);
        w.focus(&self.focus, cx);
    }

    fn reset(&mut self, _: &(), w: &mut Window, cx: &mut Context<Self>) {
        if self.data.browse_on_reset() {
            self.data.scope = Scope::Day(0);
        }
        self.data.query.clear();
        self.query.update(cx, |q, cx| q.set_value("", w, cx));
        self.refilter(cx);
        w.focus(&self.focus, cx);
    }

    fn select(&mut self, i: usize, open: bool, w: &mut Window, cx: &mut Context<Self>) {
        if i >= self.data.visible.len() || self.confirm.active() {
            return;
        }
        if self.data.cursor != i {
            self.detail.reset();
        }
        self.data.cursor = i;
        self.reading = open;
        self.reveal();
        w.focus(&self.focus, cx);
        cx.notify();
    }

    fn back(&mut self, _: &(), w: &mut Window, cx: &mut Context<Self>) {
        self.reading = false;
        self.reveal();
        w.focus(&self.focus, cx);
        cx.notify();
    }

    fn toggle(&mut self, _: &(), w: &mut Window, cx: &mut Context<Self>) {
        if self.confirm.active() {
            return;
        }
        // Keep the navigation target alive when the button or list row
        // disappears. Dialog dismissal will also return to this handle.
        w.focus(&self.focus, cx);
        if let Some(change) = self.data.toggle() {
            let rows = change
                .remove
                .iter()
                .map(|s| format!("{}  {}", s.hours(), s.title))
                .collect::<Vec<_>>()
                .join("\n");
            let question = Question::new(
                "替换冲突场次？",
                format!(
                    "加入《{}》将移除以下 {} 场\n\n{}",
                    change.add.title,
                    change.remove.len(),
                    rows
                ),
                "确认替换",
            )
            .cancel_label("保留原安排")
            .destructive();
            self.confirm.open(question, change, w, cx);
        } else if self.data.scope == Scope::Mine {
            self.detail.reset();
            self.back(&(), w, cx);
        }
        cx.notify();
    }

    fn answer(&mut self, accept: bool, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(change) = self.confirm.answer(accept, w, cx) {
            self.data.accept(change);
        }
        cx.notify();
    }

    fn key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        if self.confirm.active() {
            if let Some(answer) = self.confirm.key(e, w, cx) {
                self.answer(answer, w, cx);
            }
            return;
        }
        let key = e.keystroke.key.as_str();
        let mods = e.keystroke.modifiers;
        let field = self.query.focus_handle(cx);
        match key {
            "f" if mods.control => {
                self.reading = false;
                w.focus(&field, cx);
                cx.notify();
            }
            "1" | "2" if mods.control => self.scope(&Scope::Day(usize::from(key == "2")), w, cx),
            "3" if mods.control => self.scope(&Scope::Mine, w, cx),
            "enter" if mods.control => {
                if !e.is_held {
                    self.toggle(&(), w, cx);
                }
            }
            "escape" if field.is_focused(w) => {
                self.query.update(cx, |q, cx| q.set_value("", w, cx));
                w.focus(&self.focus, cx);
            }
            "escape" if self.reading => self.back(&(), w, cx),
            "enter" if field.is_focused(w) => self.select(0, true, w, cx),
            _ if !self.focus.is_focused(w) || mods.control || mods.alt => return,
            "pageup" | "pagedown" if self.reading || w.viewport_size().width >= px(COMPACT) => {
                let scroll = &self.detail.scroll;
                let page = (scroll.bounds().size.height - px(56.)).max(px(32.));
                let delta = if key == "pageup" { page } else { -page };
                self.detail
                    .glide
                    .scroll_to(scroll, scroll.offset().y + delta, cx);
                cx.notify();
            }
            "enter" => self.select(self.data.cursor, true, w, cx),
            _ => {
                let Some(i) = SplitView::navigate(key, self.data.cursor, self.data.visible.len())
                else {
                    return;
                };
                self.select(i, self.reading, w, cx);
            }
        }
        w.prevent_default();
        cx.stop_propagation();
    }
}

fn main() {
    #[cfg(feature = "capture")]
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--verify")) {
        replay::run(
            std::env::args_os()
                .nth(2)
                .expect("Pass a fresh output directory")
                .into(),
        );
        return;
    }
    let mut settings = Settings::default();
    if std::env::args_os()
        .skip(1)
        .any(|arg| arg == "--full-motion")
    {
        settings.motion = gpui_liquid_glass::Motion::Full;
    }
    gpui_liquid_glass::run_with_config(content::TITLE, settings, WINDOW, Planner::new);
}
