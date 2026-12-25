//! A compact, offline example. Selected files stay unopened and all scans are simulated.
#![cfg_attr(
    all(windows, not(debug_assertions), not(feature = "capture")),
    windows_subsystem = "windows"
)]

mod model;
#[cfg(feature = "capture")]
mod replay;
mod view;

use gpui_liquid_glass::{
    DropContent, Notice, Settings, WindowConfig,
    gpui::{
        component::input::{InputEvent, InputState},
        prelude::*,
        *,
    },
};
use model::{Stage, Tab};
use std::time::Duration;

const TITLE: &str = "Receipt Scanner";
const WINDOW: WindowConfig = WindowConfig {
    initial_size: (820., 600.),
    min_size: (440., 488.),
    custom_titlebar: true,
};

struct Scanner {
    tab: Tab,
    stage: Stage,
    field: Entity<InputState>,
    focus: FocusHandle,
    pending: Option<Task<()>>,
    feedback: Notice,
    art: view::Artwork,
}

impl Scanner {
    fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        let field = cx.new(|cx| InputState::new(w, cx).placeholder("Four digits, e.g. 1042"));
        cx.subscribe_in(&field, w, |this, _, e, w, cx| {
            if matches!(e, InputEvent::PressEnter { .. }) {
                this.submit(w, cx);
            }
        })
        .detach();
        let focus = cx.focus_handle();
        w.focus(&focus, cx);
        Self {
            tab: Tab::Photo,
            stage: Stage::Ready,
            field,
            focus,
            pending: None,
            feedback: Notice::default(),
            art: view::Artwork::new(cx),
        }
    }

    fn select(&mut self, tab: Tab, w: &mut Window, cx: &mut Context<Self>) {
        // A picker request belongs to the photo tab.
        if self.tab != tab && self.stage == Stage::Ready {
            self.pending = None;
        }
        self.tab = tab;
        self.feedback.clear();
        if tab == Tab::Manual {
            w.focus(&self.field.focus_handle(cx), cx);
        }
        cx.notify();
    }

    fn reset(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        // Dropping the task cancels its timers. A previous scan cannot replace a new one.
        self.pending = None;
        self.stage = Stage::Ready;
        self.field.update(cx, |s, cx| s.set_value("", w, cx));
        w.focus(&self.focus, cx);
        self.select(Tab::Photo, w, cx);
    }

    fn scan(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        if self.stage != Stage::Ready {
            return;
        }
        self.feedback.clear();
        w.focus(&self.focus, cx);
        self.stage = Stage::Reading(0);
        let id = id.to_owned();
        self.pending = Some(cx.spawn(async move |view, cx| {
            // The timer stands in for a background decoder. Never sleep on the UI thread.
            for percent in [25, 50, 75, 100] {
                cx.background_executor()
                    .timer(Duration::from_millis(300))
                    .await;
                if view
                    .update(cx, |this, cx| {
                        this.stage = if percent == 100 {
                            Stage::Complete(id.clone())
                        } else {
                            Stage::Reading(percent)
                        };
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
            }
        }));
        cx.notify();
    }

    fn accept(&mut self, data: &DropContent, w: &mut Window, cx: &mut Context<Self>) {
        match data {
            DropContent::Paths(paths) => match model::file_id(paths.paths()) {
                Ok(id) => self.scan(id, w, cx),
                Err(message) => {
                    self.feedback.error(message);
                    cx.notify();
                }
            },
            DropContent::Image(_) => self.scan("1042", w, cx),
        }
    }

    fn submit(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let value = self.field.read(cx).value();
        match model::manual_id(&value) {
            Ok(id) => self.scan(id, w, cx),
            Err(message) => {
                self.feedback.error(message);
                cx.notify();
            }
        }
    }

    fn choose(&mut self, cx: &mut Context<Self>, w: &Window) {
        let selection = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Choose receipt".into()),
        });
        self.pending = Some(cx.spawn_in(w, async move |view, cx| {
            let result = selection.await;
            let _ = view.update_in(cx, |this, w, cx| match result {
                Ok(Ok(Some(paths))) => {
                    this.accept(&DropContent::Paths(ExternalPaths(paths.into())), w, cx)
                }
                Ok(Ok(None)) => (),
                _ => {
                    this.feedback.error("Could not open the file picker.");
                    cx.notify();
                }
            });
        }));
    }

    fn key(&mut self, event: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        match key.key.as_str() {
            "escape" if self.feedback.dismissible() => {
                self.feedback.clear();
                cx.notify();
            }
            "escape" => self.reset(w, cx),
            "v" if key.modifiers.control
                && self.stage == Stage::Ready
                && self.tab == Tab::Photo =>
            {
                match cx
                    .read_from_clipboard()
                    .and_then(DropContent::from_clipboard)
                {
                    Some(data) => self.accept(&data, w, cx),
                    None => {
                        self.feedback.error("Copy an image or a file first.");
                        cx.notify();
                    }
                }
            }
            "o" if key.modifiers.control
                && self.stage == Stage::Ready
                && self.tab == Tab::Photo =>
            {
                self.choose(cx, w)
            }
            _ => return,
        }
        w.prevent_default();
        cx.stop_propagation();
    }
}

fn main() {
    #[cfg(feature = "capture")]
    if std::env::args().nth(1).as_deref() == Some("--verify") {
        let output = std::env::args_os()
            .nth(2)
            .expect("Pass a new output directory after --verify");
        replay::run(output.into()).expect("create replay directory");
        return;
    }
    gpui_liquid_glass::run_with_config(TITLE, Settings::default(), WINDOW, Scanner::new);
}
