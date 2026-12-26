//! Exercise real targets and assert both sides of each draft decision.
use super::*;
use anyhow::{Result, ensure};
use gpui_liquid_glass::{Mode, Motion, Surface, appearance, capture, surfaces::Scene};
use std::path::PathBuf;

pub fn run(out: PathBuf) {
    let settings = Settings {
        mode: Mode::Light,
        motion: Motion::Full,
        ..Default::default()
    };
    capture::run_with_config(
        settings,
        WINDOW,
        Preferences::new,
        async move |h, view, cx| {
            capture::fresh_output(&out)?;
            let click = |id: &str, index, cx: &mut AsyncApp| {
                // The switch exposes its inner rail. Its focusable row is 32 px high.
                let minimum = if id == "location" {
                    (40., 24.)
                } else {
                    (30., 30.)
                };
                capture::checked_click(h, id, index, minimum, cx)
            };
            let key = |name, cx: &mut AsyncApp| {
                cx.update(|cx| h.update(cx, |_, w, cx| capture::key(name, w, cx)))?
            };
            let state = |cx: &mut AsyncApp| {
                cx.update(|cx| {
                    let v = view.read(cx);
                    (v.edit.applied, v.edit.draft, v.confirm.active())
                })
            };
            let frame = |name: &str, cx: &mut AsyncApp| -> Result<()> {
                capture::settle(h, cx)?;
                capture::save_frame(h, out.join(format!("{name}.png")), cx)
            };
            frame("initial", cx)?;
            click("actions", 1, cx)?;
            ensure!(
                !cx.update(|cx| view.read(cx).applied_once),
                "Disabled Apply fired"
            );
            let initial = state(cx).0;
            click("cover", 1, cx)?;
            click("location", 1, cx)?;
            click("size", 0, cx)?;
            key("end", cx)?;
            let edited = state(cx).1;
            ensure!(
                edited.cover == Scene::Sunset && !edited.location && edited.size == 22,
                "Check cover, switch and slider focus. Draft {edited:?}"
            );
            ensure!(state(cx).0 == initial);
            frame("draft", cx)?;
            click("actions", 0, cx)?;
            ensure!(state(cx).2, "Expected a confirmation");
            key("ctrl-s", cx)?;
            key("enter", cx)?;
            ensure!(
                state(cx) == (initial, edited, true),
                "Dialog leaked a command"
            );
            frame("confirm", cx)?;
            key("escape", cx)?;
            ensure!(
                state(cx) == (initial, edited, false),
                "Cancel changed the draft"
            );
            key("ctrl-s", cx)?;
            ensure!(
                state(cx) == (edited, edited, false),
                "Shortcut did not apply"
            );
            capture::resize(h, WINDOW.min_size, cx).await?;
            cx.update(|cx| {
                h.update(cx, |_, w, cx| {
                    appearance::set_mode(Mode::Dark, w, cx);
                    appearance::set_motion(Motion::Reduced, w, cx);
                })
            })?;
            click("cover", 2, cx)?;
            frame("compact-dark", cx)?;
            key("escape", cx)?;
            ensure!(state(cx).2);
            click("dialog-actions", 1, cx)?;
            ensure!(
                state(cx) == (edited, edited, false),
                "Discard did not restore the last commit"
            );
            click("location", 1, cx)?;
            let latest = state(cx).1;
            ensure!(latest != edited);
            key("escape", cx)?;
            key("tab", cx)?;
            key("enter", cx)?;
            ensure!(
                state(cx) == (edited, latest, false),
                "Tab must reach Keep editing first"
            );
            click("actions", 1, cx)?;
            ensure!(state(cx) == (latest, latest, false));
            cx.update(|cx| {
                h.update(cx, |_, w, cx| {
                    appearance::set_material(Surface::Solid, w, cx)
                })
            })?;
            frame("applied-solid", cx)?;
            Ok(())
        },
    );
}
