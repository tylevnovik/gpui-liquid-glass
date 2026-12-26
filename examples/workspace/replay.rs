//! Exercise the actual targets, including the compact back path and a failed load.
use super::*;
use anyhow::{Result, ensure};
use gpui_liquid_glass::{Mode, Motion, Surface, appearance, capture};
use std::{path::PathBuf, time::Duration};

async fn ready(view: &Entity<Reader>, cx: &mut AsyncApp) -> Result<()> {
    for _ in 0..100 {
        if cx.update(|cx| view.read(cx).loading.is_none()) {
            ensure!(cx.update(|cx| view.read(cx).error.is_none()), "Load failed");
            return Ok(());
        }
        cx.background_executor()
            .timer(Duration::from_millis(20))
            .await;
    }
    anyhow::bail!("Timed out loading notes")
}

pub fn run(out: PathBuf) {
    let settings = Settings {
        mode: Mode::Light,
        motion: Motion::Full,
        ..Default::default()
    };
    capture::run_with_config(settings, WINDOW, Reader::new, async move |h, view, cx| {
        capture::fresh_output(&out)?;
        ready(&view, cx).await?;
        let sample = cx.update(|cx| view.read(cx).data.notes.clone());
        ensure!(sample.len() >= 2, "Provide two sample notes for navigation");
        let click = |name: &str, index, cx: &mut AsyncApp| {
            capture::checked_click(h, name, index, (30., 30.), cx)
        };
        let key = |name, cx: &mut AsyncApp| {
            cx.update(|cx| h.update(cx, |_, w, cx| capture::key(name, w, cx)))?
        };
        let frame = |name: &str, cx: &mut AsyncApp| {
            capture::settle(h, cx)?;
            capture::save_frame(h, out.join(format!("{name}.png")), cx)
        };
        let visible = |id: &str, cx: &mut AsyncApp| {
            cx.update(|cx| {
                h.update(cx, |_, w, cx| -> Result<()> {
                    cx.global_mut::<capture::Preview>().rects.clear();
                    w.refresh();
                    w.draw(cx).clear(cx);
                    let list = capture::check_target("list", 0, (100., 64.), w, cx)?;
                    let row = capture::check_target(&format!("row/{id}"), 0, (100., 60.), w, cx)?;
                    ensure!(
                        row.top() >= list.top() - px(1.) && row.bottom() <= list.bottom() + px(1.),
                        "Selected row {id} is clipped. Row {row:?}, list {list:?}"
                    );
                    Ok(())
                })
            })?
        };
        let selected = |cx: &mut AsyncApp| cx.update(|cx| view.read(cx).data.selected());
        let miss = |cx: &mut AsyncApp| -> Result<()> {
            key("ctrl-f", cx)?;
            cx.update(|cx| {
                h.update(cx, |_, w, cx| -> Result<()> {
                    let query = view.read(cx).query.clone();
                    ensure!(
                        query.focus_handle(cx).is_focused(w),
                        "Search is not focused"
                    );
                    query.update(cx, |input, cx| input.set_value("no-match-0000", w, cx));
                    Ok(())
                })
            })??;
            ensure!(selected(cx).is_none());
            Ok(())
        };
        frame("wide", cx)?;
        visible(&sample[0].id, cx)?;
        click(&format!("row/{}", sample[1].id), 0, cx)?;
        ensure!(
            selected(cx) == Some(sample[1].id.clone()),
            "Row click did not select the second note"
        );
        key("home", cx)?;
        ensure!(selected(cx) == Some(sample[0].id.clone()));
        click("bookmark", 0, cx)?;
        ensure!(cx.update(|cx| view.read(cx).data.saved.len()) == 1);
        cx.update(|cx| {
            h.update(cx, |_, w, cx| {
                appearance::set_motion(Motion::Reduced, w, cx);
                appearance::set_mode(Mode::Dark, w, cx);
            })
        })?;
        click("filters", 1, cx)?;
        ensure!(cx.update(|cx| view.read(cx).data.visible.len()) == 1);
        frame("saved-dark", cx)?;
        miss(cx)?;
        ensure!(cx.update(|cx| view.read(cx).data.saved.contains(&sample[0].id)));
        frame("hidden-saved", cx)?;
        key("escape", cx)?;
        ensure!(selected(cx) == Some(sample[0].id.clone()));
        ensure!(cx.update(|cx| view.read(cx).data.saved_only));
        click("bookmark", 0, cx)?;
        ensure!(selected(cx).is_none());
        frame("empty", cx)?;
        click("reset", 0, cx)?;
        ensure!(selected(cx).is_some());
        capture::resize(h, WINDOW.min_size, cx).await?;
        key("end", cx)?;
        let last = sample.last().unwrap();
        ensure!(selected(cx) == Some(last.id.clone()));
        frame("compact-list", cx)?;
        visible(&last.id, cx)?;
        key("enter", cx)?;
        ensure!(cx.update(|cx| view.read(cx).reading));
        frame("compact-detail", cx)?;
        click("back", 0, cx)?;
        ensure!(selected(cx) == Some(last.id.clone()) && !cx.update(|cx| view.read(cx).reading));
        click(&format!("row/{}", last.id), 0, cx)?;
        miss(cx)?;
        frame("filtered", cx)?;
        click("reset", 0, cx)?;
        ensure!(selected(cx).is_some());
        cx.update(|cx| {
            h.update(cx, |_, w, cx| {
                appearance::set_material(Surface::Solid, w, cx);
                view.update(cx, |v, cx| {
                    v.error = Some(words::UNREADABLE);
                    v.notice.clear();
                    cx.notify();
                });
            })
        })?;
        frame("error-solid", cx)?;
        click("retry", 0, cx)?;
        ready(&view, cx).await?;
        ensure!(selected(cx).is_some());
        frame("recovered", cx)?;
        key("end", cx)?;
        ensure!(
            selected(cx) == Some(last.id.clone()),
            "List lost focus after retry"
        );
        key("home", cx)?;
        ensure!(selected(cx) == Some(sample[0].id.clone()));
        key("ctrl-f", cx)?;
        key("enter", cx)?;
        ensure!(
            cx.update(|cx| view.read(cx).reading),
            "Enter did not open the search result"
        );
        let scroll = cx.update(|cx| view.read(cx).article.scroll.clone());
        scroll.set_offset(point(px(0.), -scroll.max_offset().y));
        click("back", 0, cx)?;
        ensure!(
            !cx.update(|cx| view.read(cx).reading),
            "Back left the compact article open"
        );
        key("enter", cx)?;
        key("escape", cx)?;
        ensure!(
            !cx.update(|cx| view.read(cx).reading),
            "Escape did not return to the list"
        );
        Ok(())
    });
}
