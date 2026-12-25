//! Synthetic native replay. The test does not open a picker or change the clipboard.
use super::*;
use anyhow::{Result, ensure};
use gpui_liquid_glass::{
    Mode, Motion, Surface, appearance,
    capture::{self, Pointer},
};
use std::{fs, path::PathBuf};

pub(super) fn run(output: PathBuf) -> Result<()> {
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::create_dir(&output)?;
    let settings = Settings {
        mode: Mode::Light,
        motion: Motion::Full,
        ..Default::default()
    };
    capture::run_with_config(settings, WINDOW, Scanner::new, async move |h, view, cx| {
        let click = |id, index, cx: &mut AsyncApp| -> Result<()> {
            cx.update(|cx| h.update(cx, |_, w, cx| capture::click(id, index, w, cx)))?
        };
        let key = |name, cx: &mut AsyncApp| -> Result<()> {
            cx.update(|cx| h.update(cx, |_, w, cx| capture::key(name, w, cx)))?
        };
        let tab = |cx: &mut AsyncApp| cx.update(|cx| view.read(cx).tab);
        let ready = |cx: &mut AsyncApp| cx.update(|cx| view.read(cx).stage == Stage::Ready);
        // Debug builds may take more than one capture interval to rasterize the SVGs.
        let artwork_ready = |cx: &mut AsyncApp| {
            cx.update(|cx| view.read(cx).art.scenes.iter().all(Option::is_some))
        };
        for _ in 0..250 {
            if artwork_ready(cx) {
                break;
            }
            cx.background_executor()
                .timer(Duration::from_millis(40))
                .await;
        }
        ensure!(artwork_ready(cx), "Day/night backdrops failed to decode");
        capture::save_window_at(h, output.join("light.png"), WINDOW.initial_size, cx).await?;
        let cells = cx.update(|cx| cx.global::<capture::Preview>().rects["source"].clone());
        ensure!(
            cells.len() == 3
                && cells
                    .iter()
                    .all(|c| (c.size.width - cells[0].size.width).abs() <= px(1.)),
            "Unequal tab widths"
        );
        let a = cells[0].center();
        let b = cells[2].center();
        let outside = point(a.x, a.y + px(80.));
        cx.update(|cx| {
            h.update(cx, |_, w, cx| {
                for (event, pos) in [
                    (Pointer::Move, a),
                    (Pointer::Down, a),
                    (Pointer::Drag, b),
                    (Pointer::Drag, a),
                    (Pointer::Drag, b),
                    (Pointer::Drag, outside),
                    (Pointer::Up, outside),
                ] {
                    event.dispatch(pos, w, cx);
                    w.draw(cx).clear(cx);
                }
            })
        })?;
        ensure!(tab(cx) == Tab::Photo, "Drag-out committed a tab");
        click("source", 1, cx)?;
        ensure!(tab(cx) == Tab::Camera, "Click failed");
        capture::save_window_at(h, output.join("camera.png"), WINDOW.min_size, cx).await?;
        key("left", cx)?;
        ensure!(tab(cx) == Tab::Photo, "Left arrow failed");
        key("end", cx)?;
        ensure!(tab(cx) == Tab::Manual, "End failed");
        key("enter", cx)?;
        ensure!(
            cx.update(|cx| view.read(cx).feedback.failure().is_some()),
            "Missing validation"
        );
        capture::save_window_at(h, output.join("manual-error.png"), WINDOW.min_size, cx).await?;
        key("escape", cx)?;
        ensure!(
            tab(cx) == Tab::Manual && cx.update(|cx| !view.read(cx).feedback.dismissible()),
            "Escape must dismiss only the notice"
        );
        key("escape", cx)?;
        ensure!(tab(cx) == Tab::Photo, "Reset failed");
        capture::save_window_at(h, output.join("compact.png"), WINDOW.min_size, cx).await?;
        // No pointer move between the keyboard input and the incoming platform drag.
        let position = point(px(220.), px(205.));
        let enter = |name: &str, cx: &mut AsyncApp| -> Result<()> {
            let paths = ExternalPaths(vec![PathBuf::from(name)].into());
            capture::file_drop(h, FileDropEvent::Entered { position, paths }, cx)?;
            capture::file_drop(h, FileDropEvent::Pending { position }, cx)
        };
        enter("sample.png", cx)?;
        capture::save_frame(h, output.join("hover.png"), cx)?;
        capture::file_drop(h, FileDropEvent::Exited, cx)?;
        ensure!(ready(cx), "Cancelled drag started a scan");
        enter("sample.png", cx)?;
        let away = point(px(8.), px(150.));
        capture::file_drop(h, FileDropEvent::Pending { position: away }, cx)?;
        capture::file_drop(h, FileDropEvent::Submit { position: away }, cx)?;
        ensure!(ready(cx), "Release outside the target started a scan");
        enter("sample.txt", cx)?;
        capture::file_drop(h, FileDropEvent::Submit { position }, cx)?;
        ensure!(
            ready(cx) && cx.update(|cx| view.read(cx).feedback.failure().is_some()),
            "Unsupported file was not rejected"
        );
        key("escape", cx)?;
        cx.background_executor()
            .timer(Duration::from_millis(300))
            .await;
        enter("sample.png", cx)?;
        capture::file_drop(h, FileDropEvent::Submit { position }, cx)?;
        ensure!(
            cx.update(|cx| matches!(view.read(cx).stage, Stage::Reading(_))),
            "Drop after Escape failed"
        );
        cx.background_executor()
            .timer(Duration::from_millis(360))
            .await;
        capture::save_frame(h, output.join("reading.png"), cx)?;
        key("escape", cx)?;
        cx.update(|cx| {
            h.update(cx, |_, w, cx| {
                appearance::set_mode(Mode::Dark, w, cx);
                appearance::set_motion(Motion::Reduced, w, cx);
            })
        })?;
        capture::save_window_at(h, output.join("dark.png"), WINDOW.initial_size, cx).await?;
        cx.background_executor()
            .timer(Duration::from_millis(750))
            .await;
        ensure!(ready(cx), "Cancelled scan returned a stale result");
        cx.update(|cx| {
            h.update(cx, |_, w, cx| {
                appearance::set_material(Surface::Solid, w, cx)
            })
        })?;
        capture::save_window_at(h, output.join("solid.png"), WINDOW.min_size, cx).await?;
        click("photo-actions", 0, cx)?;
        for _ in 0..100 {
            if cx.update(|cx| matches!(view.read(cx).stage, Stage::Complete(_))) {
                break;
            }
            cx.background_executor()
                .timer(Duration::from_millis(30))
                .await;
        }
        ensure!(
            cx.update(|cx| view.read(cx).stage == Stage::Complete("1042".into())),
            "Sample failed"
        );
        capture::save_frame(h, output.join("complete.png"), cx)?;
        println!("Receipt Scanner verification passed");
        Ok(())
    });
    Ok(())
}
