//! Native, read-only directory browser. See README.md for controls.
#![cfg_attr(
    all(windows, not(debug_assertions), not(feature = "capture")),
    windows_subsystem = "windows"
)]

mod model;
#[cfg(feature = "capture")]
mod replay;
mod view;

use gpui_liquid_glass::{
    Notice, Settings,
    gpui::{component::input::InputState, prelude::*, *},
};
use model::{Category, Directory, History};
use std::path::PathBuf;

struct Files {
    history: History,
    data: Directory,
    query: Entity<InputState>,
    focus: FocusHandle,
    scroll: UniformListScrollHandle,
    details_scroll: ScrollHandle,
    notice: Notice,
    load: Option<Task<()>>,
    read: Option<Task<()>>,
    error: Option<String>,
    excerpt: Option<String>,
    grid: bool,
    inspector: bool,
    columns: usize,
}

impl Files {
    fn new(path: PathBuf, w: &mut Window, cx: &mut Context<Self>) -> Self {
        let query = cx.new(|cx| InputState::new(w, cx).placeholder("Search this folder"));
        // Observe the value so the clear button and programmatic resets follow
        // exactly the same path as typing, without filtering on caret changes.
        cx.observe(&query, |this, input, cx| {
            let value = input.read(cx).value();
            if this.data.query != value.as_str() {
                this.data.query = value.to_string();
                this.filter(cx);
            }
        })
        .detach();
        let focus = cx.focus_handle();
        w.focus(&focus, cx);
        let mut files = Self {
            history: History::new(path),
            data: Directory::default(),
            query,
            focus,
            scroll: UniformListScrollHandle::new(),
            details_scroll: ScrollHandle::new(),
            notice: Notice::default(),
            load: None,
            read: None,
            error: None,
            excerpt: None,
            grid: false,
            inspector: true,
            columns: 1,
        };
        files.reload(cx);
        files
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        let path = self.history.current.clone();
        self.error = None;
        self.read = None;
        self.excerpt = None;
        // Replacing the task drops the old receiver. Only this listing can be installed.
        let order = self.data.order;
        let scan = cx
            .background_executor()
            .spawn(async move { model::scan(&path, order) });
        self.load = Some(cx.spawn(async move |view, cx| {
            let result = scan.await;
            let _ = view.update(cx, |this, cx| {
                this.load = None;
                match result {
                    Ok(listing) => this.data.replace(listing),
                    Err(error) => {
                        this.data.replace(Default::default());
                        this.error = Some(error.to_string());
                    }
                }
                this.preview(cx);
                this.reveal();
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn reveal(&self) {
        let index = self.data.selected.unwrap_or(0);
        self.scroll
            .scroll_to_item(index / self.columns, ScrollStrategy::Top);
    }

    fn preview(&mut self, cx: &mut Context<Self>) {
        self.details_scroll.set_offset(point(px(0.), px(0.)));
        self.read = None;
        self.excerpt = None;
        if let Some(item) = self
            .data
            .selection()
            .filter(|entry| self.inspector && entry.can_preview)
        {
            let path = item.path.clone();
            let read = cx
                .background_executor()
                .spawn(async move { model::preview(&path) });
            self.read = Some(cx.spawn(async move |view, cx| {
                let result = read.await;
                let _ = view.update(cx, |this, cx| {
                    this.read = None;
                    this.excerpt =
                        Some(result.unwrap_or_else(|e| format!("Preview unavailable. {e}")));
                    cx.notify();
                });
            }));
        }
    }

    fn reset_query(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.data.category = Category::All;
        if !self.data.query.is_empty() {
            self.data.query.clear();
            self.query
                .update(cx, |input, cx| input.set_value("", w, cx));
        }
        w.focus(&self.focus, cx);
    }

    fn filter(&mut self, cx: &mut Context<Self>) {
        self.data.rebuild();
        if self.data.selected.is_none() {
            self.preview(cx);
        }
        self.reveal();
        cx.notify();
    }

    fn changed_folder(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.data.replace(Default::default());
        self.reset_query(w, cx);
        self.reload(cx);
    }

    fn visit(&mut self, path: PathBuf, w: &mut Window, cx: &mut Context<Self>) {
        self.history.visit(path);
        self.changed_folder(w, cx);
    }

    fn step(&mut self, forward: bool, w: &mut Window, cx: &mut Context<Self>) {
        if self.history.step(forward) {
            self.changed_folder(w, cx);
        }
    }

    fn up(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(parent) = self.history.parent() {
            self.visit(parent.to_owned(), w, cx);
        }
    }

    fn choose_root(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let result = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Browse folder".into()),
        });
        cx.spawn_in(w, async move |view, cx| {
            let choice = result.await;
            let _ = view.update_in(cx, |this, w, cx| match choice {
                Ok(Ok(Some(paths))) if !paths.is_empty() => {
                    this.history = History::new(paths[0].clone());
                    this.changed_folder(w, cx);
                }
                Ok(Ok(_)) => (),
                _ => {
                    this.notice.error("Could not open the folder picker.");
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn select(&mut self, index: Option<usize>, w: &mut Window, cx: &mut Context<Self>) {
        w.focus(&self.focus, cx);
        self.data.selected = index;
        self.preview(cx);
        cx.notify();
    }

    fn activate(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(item) = self.data.selection() {
            if item.group == Category::Folders {
                self.visit(item.path.clone(), w, cx);
            } else {
                self.inspector = true;
                self.preview(cx);
                cx.notify();
            }
        }
    }

    fn copy_path(&mut self, cx: &mut Context<Self>) {
        let path = self
            .data
            .selection()
            .map_or(&self.history.current, |item| &item.path);
        cx.write_to_clipboard(ClipboardItem::new_string(
            path.to_string_lossy().into_owned(),
        ));
        self.notice.done("Path copied");
        cx.notify();
    }

    fn key(&mut self, event: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        let mods = event.keystroke.modifiers;
        let query = self.query.focus_handle(cx);
        let n = self.data.visible.len();
        match key {
            "f" if mods.control => w.focus(&query, cx),
            "o" if mods.control => self.choose_root(w, cx),
            "left" if mods.alt => self.step(false, w, cx),
            "right" if mods.alt => self.step(true, w, cx),
            "up" if mods.alt => self.up(w, cx),
            "f5" => self.reload(cx),
            "escape" if query.is_focused(w) => {
                self.query
                    .update(cx, |input, cx| input.set_value("", w, cx));
                w.focus(&self.focus, cx);
            }
            "enter" if query.is_focused(w) && n > 0 => self.select(Some(0), w, cx),
            _ if !self.focus.is_focused(w) || self.load.is_some() => return,
            "c" if mods.control => self.copy_path(cx),
            "escape" if self.notice.dismissible() => {
                self.notice.clear();
                cx.notify();
            }
            "escape" => self.select(None, w, cx),
            "backspace" => self.up(w, cx),
            "enter" => self.activate(w, cx),
            "up" | "down" | "home" | "end" | "left" | "right" if n > 0 => {
                let selected = self.data.selected;
                let next = match key {
                    "end" => n - 1,
                    "home" => 0,
                    "up" => selected.map_or(n - 1, |i| i.saturating_sub(self.columns)),
                    "down" => selected.map_or(0, |i| (i + self.columns).min(n - 1)),
                    "left" => selected.unwrap_or(0).saturating_sub(1),
                    _ => selected.map_or(0, |i| (i + 1).min(n - 1)),
                };
                self.select(Some(next), w, cx);
                self.scroll
                    .scroll_to_item(next / self.columns, ScrollStrategy::Nearest);
            }
            _ => return,
        }
        cx.stop_propagation();
        w.prevent_default();
    }
}

fn main() {
    #[cfg(feature = "capture")]
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--verify")) {
        let out = std::env::args_os()
            .nth(2)
            .map(PathBuf::from)
            .expect("Pass a new output directory after --verify");
        replay::run(out).expect("Files verification");
        return;
    }
    let path = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| ".".into());
    let path = std::path::absolute(&path).unwrap_or(path);
    gpui_liquid_glass::run("Files", Settings::default(), move |w, cx| {
        Files::new(path, w, cx)
    });
}
