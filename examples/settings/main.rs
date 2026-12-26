//! An in-memory preference editor. No files or system settings are changed.
#![cfg_attr(
    all(windows, not(debug_assertions), not(feature = "capture")),
    windows_subsystem = "windows"
)]

mod model;
#[cfg(feature = "capture")]
mod replay;
mod view;
mod words;

use gpui_liquid_glass::{
    Dialog, Question, Settings, WindowConfig,
    gpui::{prelude::*, *},
};

const TITLE: &str = words::TITLE;
const WINDOW: WindowConfig = WindowConfig {
    initial_size: (570., 610.),
    min_size: (410., 510.),
    custom_titlebar: false,
};

struct Preferences {
    edit: model::Editor,
    focus: FocusHandle,
    confirm: Dialog<()>,
    applied_once: bool,
}

impl Preferences {
    fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        if words::CHINESE {
            cx.set_global(gpui_liquid_glass::components::Labels::chinese());
        }
        let focus = cx.focus_handle();
        w.focus(&focus, cx);
        Self {
            focus,
            edit: Default::default(),
            confirm: Dialog::default(),
            applied_once: false,
        }
    }

    fn apply(&mut self, _: &(), w: &mut Window, cx: &mut Context<Self>) {
        if self.confirm.active() || self.edit.apply().is_none() {
            return;
        }
        // This starter applies only to the current session. For async storage,
        // commit the submitted snapshot only after a successful write.
        self.applied_once = true;
        // The disabled button will leave the tab order.
        w.focus(&self.focus, cx);
        cx.notify();
    }

    fn discard(&mut self, _: &(), w: &mut Window, cx: &mut Context<Self>) {
        if self.confirm.active() || !self.edit.dirty() {
            return;
        }
        self.confirm.open(
            Question::new(words::QUESTION, words::DETAIL, words::DISCARD)
                .cancel_label(words::KEEP)
                .destructive(),
            (),
            w,
            cx,
        );
        cx.notify();
    }

    fn answer(&mut self, accept: bool, w: &mut Window, cx: &mut Context<Self>) {
        if self.confirm.answer(accept, w, cx).is_some() {
            self.edit.discard();
            w.focus(&self.focus, cx);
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
        if e.is_held {
            return;
        }
        match e.keystroke.key.as_str() {
            "s" if e.keystroke.modifiers.control => self.apply(&(), w, cx),
            "escape" if self.edit.dirty() => self.discard(&(), w, cx),
            _ => return,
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
    gpui_liquid_glass::run_with_config(TITLE, settings, WINDOW, Preferences::new);
}
