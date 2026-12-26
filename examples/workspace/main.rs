//! A responsive reader. Start with content.rs, then change the data adapter.
#![cfg_attr(
    all(windows, not(debug_assertions), not(feature = "capture")),
    windows_subsystem = "windows"
)]

mod content;
mod model;
#[cfg(feature = "capture")]
mod replay;
mod view;
mod words;

use gpui_liquid_glass::{
    Notice, Pane, Settings, SplitView, WindowConfig,
    gpui::{component::input::InputState, prelude::*, *},
};

const COMPACT: f32 = 800.;
const WINDOW: WindowConfig = WindowConfig {
    initial_size: (1060., 720.),
    min_size: (410., 480.),
    custom_titlebar: false,
};

struct Reader {
    data: model::Library,
    query: Entity<InputState>,
    focus: FocusHandle,
    list: UniformListScrollHandle,
    viewport: Option<Size<Pixels>>,
    article: Pane,
    reading: bool,
    size: f32,
    notice: Notice,
    loading: Option<Task<()>>,
    error: Option<&'static str>,
}

impl Reader {
    fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        if words::CHINESE {
            cx.set_global(gpui_liquid_glass::components::Labels::chinese());
        }
        let query = cx.new(|cx| InputState::new(w, cx).placeholder(words::SEARCH));
        cx.observe(&query, |this, input, cx| {
            let value = input.read(cx).value();
            if this.data.query != value.as_str() {
                this.data.query = value.to_string();
                this.apply_filter(cx);
            }
        })
        .detach();
        let focus = cx.focus_handle().tab_stop(true);
        w.focus(&focus, cx);
        let mut view = Self {
            data: Default::default(),
            query,
            focus,
            list: UniformListScrollHandle::new(),
            viewport: None,
            article: Pane::default(),
            reading: false,
            size: 16.,
            notice: Notice::default(),
            loading: None,
            error: None,
        };
        view.load(cx);
        view
    }

    fn load(&mut self, cx: &mut Context<Self>) {
        self.error = None;
        // Replacing the receiver cancels delivery of a stale response.
        let result = cx.background_executor().spawn(async { content::load() });
        self.loading = Some(cx.spawn(async move |view, cx| {
            let result = result.await;
            let _ = view.update(cx, |this, cx| {
                this.loading = None;
                this.error = result.and_then(|notes| this.data.replace(notes)).err();
                this.reveal();
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn reveal(&self) {
        if let Some(i) = self.data.position() {
            if i == 0 {
                self.list.scroll_to_item_strict(0, ScrollStrategy::Top);
            } else {
                self.list.scroll_to_item(i, ScrollStrategy::Nearest);
            }
        }
    }

    fn apply_filter(&mut self, cx: &mut Context<Self>) {
        self.notice.clear();
        let old = self.data.selected();
        self.data.filter();
        if self.data.selected() != old {
            self.article.reset();
        }
        self.reading = false;
        self.reveal();
        cx.notify();
    }

    fn reset(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.data.saved_only = false;
        self.data.query.clear();
        self.query.update(cx, |s, cx| s.set_value("", w, cx));
        self.apply_filter(cx);
        w.focus(&self.focus, cx);
    }

    fn select(&mut self, index: usize, open: bool, w: &mut Window, cx: &mut Context<Self>) {
        if index >= self.data.visible.len() {
            return;
        }
        self.notice.clear();
        if self.data.position() != Some(index) {
            self.article.reset();
        }
        self.data.select(index);
        self.reading = open;
        self.reveal();
        w.focus(&self.focus, cx);
        cx.notify();
    }

    fn back(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.notice.clear();
        self.reading = false;
        self.reveal();
        w.focus(&self.focus, cx);
        cx.notify();
    }

    fn bookmark(&mut self, _: &(), w: &mut Window, cx: &mut Context<Self>) {
        let Some(saved) = self.data.toggle_saved() else {
            return;
        };
        if self.data.saved_only {
            self.article.reset();
            self.back(w, cx);
        }
        self.notice.done(if saved {
            words::SAVED_NOTE
        } else {
            words::REMOVED
        });
        cx.notify();
    }

    fn key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let k = e.keystroke.key.as_str();
        let mods = e.keystroke.modifiers;
        let field = self.query.focus_handle(cx);
        if self.loading.is_some() || self.error.is_some() || self.data.notes.is_empty() {
            return;
        }
        match k {
            "f" if mods.control => {
                self.notice.clear();
                self.reading = false;
                w.focus(&field, cx);
                cx.notify();
            }
            "escape" if field.is_focused(w) => {
                self.query.update(cx, |s, cx| s.set_value("", w, cx));
                w.focus(&self.focus, cx);
            }
            "escape" if self.reading => self.back(w, cx),
            "enter" if field.is_focused(w) => self.select(0, true, w, cx),
            _ if !self.focus.is_focused(w) || mods.control || mods.alt => return,
            "enter" => self.select(self.data.position().unwrap_or(0), true, w, cx),
            _ => {
                let Some(i) = SplitView::navigate(
                    k,
                    self.data.position().unwrap_or(0),
                    self.data.visible.len(),
                ) else {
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
    gpui_liquid_glass::run_with_config(content::TITLE, settings, WINDOW, Reader::new);
}
