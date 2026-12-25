//! Opt-in end-to-end checks. Use only the directory we create here.
//! The normal file manager contains no fixture generation or input driver.
use super::*;
use anyhow::{Result, ensure};
use gpui_liquid_glass::{Mode, Motion, Surface, appearance, capture};
use std::{fs, time::Duration};

pub(super) fn run(output: PathBuf) -> Result<()> {
    // create_dir protects an existing directory from accidental overwrites.
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::create_dir(&output)?;
    let root = output.join("Field journal");
    fs::create_dir(&root)?;
    for folder in ["Campsites", "Observations", "Trail maps"] {
        fs::create_dir(root.join(folder))?;
    }
    for (file, group) in [
        ("Alpine lake.svg", "illustration"),
        ("Basecamp.zip", "archive"),
        ("Bird census.csv", "survey"),
        ("Camp log.md", "The mist cleared by seven."),
        ("Cloud studies.svg", "illustration"),
        ("Creek sample.wav", "recording"),
        ("Equipment list.txt", "Compass and rope"),
        ("Field notes.md", "Field notes"),
        ("North ridge.svg", "illustration"),
        ("Survey.csv", "survey"),
        (
            "An unusually long file name across the upper plateau.md",
            "Field notes",
        ),
        ("Route data.geojson", "trail"),
        ("天气记录.txt", "雨后初晴。"),
        (".hidden.txt", "private"),
    ] {
        fs::write(root.join(file), group)?;
    }
    let settings = Settings {
        mode: Mode::Light,
        motion: Motion::Reduced,
        ..Default::default()
    };
    capture::run(
        settings,
        move |w, cx| Files::new(root, w, cx),
        async move |h, view, cx| {
            let host = Host { h, view, output };
            host.verify(cx).await
        },
    );
    Ok(())
}

struct Host {
    h: AnyWindowHandle,
    view: Entity<Files>,
    output: PathBuf,
}
impl Host {
    async fn ready(&self, cx: &mut AsyncApp) -> Result<()> {
        for _ in 0..100 {
            cx.background_executor()
                .timer(Duration::from_millis(25))
                .await;
            let done = cx.update(|cx| {
                self.h.update(cx, |_, w, cx| {
                    w.refresh();
                    w.draw(cx).clear(cx);
                    let files = self.view.read(cx);
                    files.load.is_none() && files.read.is_none()
                })
            })?;
            if done {
                return Ok(());
            }
        }
        anyhow::bail!("File task did not finish")
    }
    async fn frame(&self, id: &str, cx: &mut AsyncApp) -> Result<()> {
        self.ready(cx).await?;
        capture::save_frame(self.h, self.output.join(format!("{id}.png")), cx)
    }
    fn check(&self, what: &str, f: impl FnOnce(&Files) -> bool, cx: &mut AsyncApp) -> Result<()> {
        ensure!(
            cx.update(|cx| f(self.view.read(cx))),
            "Files check failed at {what}"
        );
        Ok(())
    }
    fn key(&self, name: &'static str, cx: &mut AsyncApp) -> Result<()> {
        cx.update(|cx| self.h.update(cx, |_, w, cx| capture::key(name, w, cx)))?
    }
    fn click(&self, id: &str, i: usize, cx: &mut AsyncApp) -> Result<()> {
        cx.update(|cx| self.h.update(cx, |_, w, cx| capture::click(id, i, w, cx)))?
    }
    async fn verify(self, cx: &mut AsyncApp) -> Result<()> {
        self.frame("list", cx).await?;
        self.check(
            "default filter",
            |v| v.data.visible.len() == 16 && !v.data.show_hidden,
            cx,
        )?;
        self.key("home", cx)?;
        self.key("enter", cx)?;
        self.frame("empty", cx).await?;
        self.check(
            "empty directory",
            |v| v.data.visible.is_empty() && v.history.current.ends_with("Campsites"),
            cx,
        )?;
        self.key("alt-left", cx)?;
        self.ready(cx).await?;
        self.key("ctrl-f", cx)?;
        cx.update(|cx| {
            self.h.update(cx, |_, w, cx| {
                self.view.update(cx, |files, cx| {
                    files.query.update(cx, |input, cx| {
                        input.replace_text_in_range(None, "Camp log", w, cx)
                    })
                });
            })
        })?;
        self.frame("search", cx).await?;
        self.check("search", |v| v.data.visible.len() == 1, cx)?;
        self.key("enter", cx)?;
        self.frame("preview", cx).await?;
        self.check(
            "read-only preview",
            |v| v.excerpt.as_deref() == Some("The mist cleared by seven."),
            cx,
        )?;
        self.key("ctrl-f", cx)?;
        self.key("escape", cx)?;
        self.ready(cx).await?;
        self.check(
            "clear search",
            |v| v.data.visible.len() == 16 && v.data.query.is_empty(),
            cx,
        )?;
        self.key("end", cx)?;
        self.frame("unicode", cx).await?;
        self.check(
            "unicode final row",
            |v| v.excerpt.as_deref() == Some("雨后初晴。"),
            cx,
        )?;
        self.click("display", 1, cx)?;
        self.frame("grid", cx).await?;
        self.check(
            "grid keeps selection",
            |v| v.grid && v.data.selection().is_some(),
            cx,
        )?;
        self.click("display", 0, cx)?;
        self.click("categories", 2, cx)?;
        self.ready(cx).await?;
        self.check("category", |v| v.data.category == Category::Documents, cx)?;
        self.click("hidden", 1, cx)?;
        self.ready(cx).await?;
        self.check("include hidden", |v| v.data.show_hidden, cx)?;
        self.click("categories", 0, cx)?;
        self.frame("hidden", cx).await?;
        self.check("hidden entry", |v| v.data.visible.len() == 17, cx)?;
        self.click("picker-end", 0, cx)?;
        self.frame("menu", cx).await?;
        self.click("sheet-options", 1, cx)?;
        self.ready(cx).await?;
        self.check(
            "reverse order",
            |v| v.data.order == model::Order::Reverse,
            cx,
        )?;
        self.key("f5", cx)?;
        self.ready(cx).await?;
        self.check(
            "refresh",
            |v| v.data.visible.len() == 17 && v.data.order == model::Order::Reverse,
            cx,
        )?;
        cx.update(|cx| {
            self.h
                .update(cx, |_, w, cx| appearance::set_mode(Mode::Dark, w, cx))
        })?;
        capture::resize(self.h, (720., 500.), cx).await?;
        self.frame("compact", cx).await?;
        cx.update(|cx| {
            self.h.update(cx, |_, w, cx| {
                appearance::set_material(Surface::Solid, w, cx)
            })
        })?;
        self.frame("solid", cx).await?;
        cx.update(|cx| {
            self.h.update(cx, |_, w, cx| {
                self.view.update(cx, |v, cx| {
                    let missing = v.history.root.join("Missing");
                    v.visit(missing, w, cx);
                })
            })
        })?;
        self.frame("missing", cx).await?;
        self.check(
            "missing directory",
            |v| v.error.is_some() && v.data.visible.is_empty(),
            cx,
        )?;
        println!("Files verification passed");
        Ok(())
    }
}
