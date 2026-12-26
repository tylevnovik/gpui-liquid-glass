//! Real GPUI events, followed by checks on the application model.
//! For two simultaneous conflicts, include three consecutive sessions on
//! the first day in which the middle one overlaps both of its neighbours.
use super::*;
use anyhow::{Result, ensure};
use gpui_liquid_glass::{Mode, Motion, Surface, appearance, capture};
use std::path::PathBuf;

pub fn run(out: PathBuf) {
    let settings = Settings {
        mode: Mode::Light,
        motion: Motion::Full,
        ..Default::default()
    };
    capture::run_with_config(settings, WINDOW, Planner::new, async move |h, view, cx| {
        capture::fresh_output(&out)?;
        let key = |name, cx: &mut AsyncApp| {
            cx.update(|cx| h.update(cx, |_, w, cx| capture::key(name, w, cx)))?
        };
        let click = |name: &str, index, cx: &mut AsyncApp| {
            capture::checked_click(h, name, index, (30., 30.), cx)
        };
        let frame = |name: &str, cx: &mut AsyncApp| -> Result<()> {
            capture::settle(h, cx)?;
            capture::save_frame(h, out.join(format!("{name}.png")), cx)
        };
        let search = |value: &'static str, cx: &mut AsyncApp| -> Result<()> {
            key("ctrl-f", cx)?;
            cx.update(|cx| {
                h.update(cx, |_, w, cx| -> Result<()> {
                    let field = view.read(cx).query.clone();
                    ensure!(
                        field.focus_handle(cx).is_focused(w),
                        "Search must own focus"
                    );
                    field.update(cx, |input, cx| input.set_value(value, w, cx));
                    Ok(())
                })
            })?
        };
        let current = |cx: &mut AsyncApp| cx.update(|cx| view.read(cx).data.selected());
        let state = |cx: &mut AsyncApp| {
            cx.update(|cx| {
                let v = view.read(cx);
                (v.data.count(), v.data.minutes, v.confirm.active())
            })
        };
        let includes =
            |s: &Session, cx: &mut AsyncApp| cx.update(|cx| view.read(cx).data.contains(s));
        let rows = cx.update(|cx| view.read(cx).data.visible.clone());
        let first = rows
            .first()
            .copied()
            .ok_or_else(|| anyhow::anyhow!("Provide a first-day example"))?;
        frame("wide", cx)?;
        capture::resize(h, (COMPACT, 560.), cx).await?;
        frame("split", cx)?;
        capture::resize(h, WINDOW.initial_size, cx).await?;
        click("scope", 2, cx)?;
        ensure!(current(cx).is_none());
        frame("empty", cx)?;
        click("reset", 0, cx)?;
        ensure!(current(cx) == Some(first));
        search(first.by, cx)?;
        ensure!(current(cx) == Some(first));
        frame("search", cx)?;
        search("__missing_9087__", cx)?;
        ensure!(current(cx).is_none());
        click("reset", 0, cx)?;
        ensure!(current(cx) == Some(first));

        // Keep one second-day entry throughout both decisions.
        key("ctrl-2", cx)?;
        let other = current(cx).ok_or_else(|| anyhow::anyhow!("Provide a second-day example"))?;
        ensure!(other.day == 1);
        click("toggle", 0, cx)?;
        let extra = u32::from(other.duration());
        ensure!(state(cx) == (1, extra, false));
        click("scope", 0, cx)?;
        ensure!(current(cx) == Some(first));
        let triple = rows
            .windows(3)
            .position(|s| s[0].overlaps(s[1]) && s[1].overlaps(s[2]) && !s[0].overlaps(s[2]));
        if let Some(i) = triple {
            let (a, b, c) = (rows[i], rows[i + 1], rows[i + 2]);
            for _ in 0..i {
                key("down", cx)?;
            }
            ensure!(current(cx) == Some(a));
            click("toggle", 0, cx)?;
            key("down", cx)?;
            key("down", cx)?;
            ensure!(
                current(cx) == Some(c),
                "Arrow navigation after a click selected {:?}",
                current(cx)
            );
            key("ctrl-enter", cx)?;
            let before = extra + u32::from(a.duration() + c.duration());
            ensure!(
                state(cx) == (3, before, false),
                "Both compatible slots must fit"
            );
            search(b.title, cx)?;
            ensure!(
                state(cx) == (3, before, false),
                "Filtering changed the global total"
            );
            // A title need not be unique. Bring this precise occurrence into
            // view even when the filtered list is taller than the window.
            let position = cx
                .update(|cx| view.read(cx).data.visible.iter().position(|s| *s == b))
                .ok_or_else(|| anyhow::anyhow!("The matching title was filtered out"))?;
            key("enter", cx)?;
            for _ in 0..position {
                key("down", cx)?;
            }
            ensure!(current(cx) == Some(b));
            click(&format!("slot/{}", b.id), 0, cx)?;
            click("toggle", 0, cx)?;
            ensure!(
                state(cx) == (3, before, true),
                "Conflict preview changed the plan"
            );
            key("enter", cx)?;
            key("ctrl-3", cx)?;
            ensure!(state(cx) == (3, before, true));
            ensure!(cx.update(|cx| view.read(cx).data.scope) == Scope::Day(0));
            frame("decision", cx)?;
            key("escape", cx)?;
            ensure!(state(cx) == (3, before, false) && includes(a, cx) && includes(c, cx));
            capture::settle(h, cx)?;
            capture::resize(h, (420., 600.), cx).await?;
            key("ctrl-enter", cx)?;
            frame("compact-decision", cx)?;
            click("dialog-actions", 0, cx)?;
            ensure!(state(cx) == (3, before, false) && !includes(b, cx));
            capture::settle(h, cx)?;
            key("ctrl-enter", cx)?;
            key("right", cx)?;
            key("enter", cx)?;
            ensure!(state(cx) == (2, extra + u32::from(b.duration()), false));
            ensure!(includes(b, cx) && includes(other, cx) && !includes(a, cx) && !includes(c, cx));
            frame("replaced", cx)?;
            println!("Verified multiple conflicts, both cancellations and one replacement");
        } else {
            println!("No matching triple in these data. Conflict replay skipped.");
        }

        search("", cx)?;
        key("escape", cx)?;
        key("ctrl-3", cx)?;
        ensure!(cx.update(|cx| view.read(cx).data.visible.len()) == state(cx).0);
        frame("agenda", cx)?;
        let saved = state(cx);
        search("__missing_9087__", cx)?;
        ensure!(current(cx).is_none() && state(cx) == saved);
        click("reset", 0, cx)?;
        ensure!(cx.update(|cx| view.read(cx).data.scope) == Scope::Mine);
        ensure!(current(cx).is_some() && state(cx) == saved);
        key("end", cx)?;
        ensure!(current(cx) == Some(other));
        key("ctrl-enter", cx)?;
        ensure!(!includes(other, cx));
        key("ctrl-1", cx)?;
        capture::resize(h, (420., 600.), cx).await?;
        cx.update(|cx| {
            h.update(cx, |_, w, cx| {
                appearance::set_mode(Mode::Dark, w, cx);
                appearance::set_motion(Motion::Reduced, w, cx);
            })
        })?;
        key("end", cx)?;
        let last = *rows.last().unwrap();
        ensure!(current(cx) == Some(last));
        frame("compact", cx)?;
        cx.update(|cx| {
            h.update(cx, |_, w, cx| -> Result<()> {
                cx.global_mut::<capture::Preview>().rects.clear();
                w.refresh();
                w.draw(cx).clear(cx);
                let list = capture::check_target("list", 0, (150., 72.), w, cx)?;
                let end =
                    capture::check_target(&format!("slot/{}", last.id), 0, (150., 60.), w, cx)?;
                ensure!(
                    end.top() >= list.top() - px(1.) && end.bottom() <= list.bottom() + px(1.),
                    "Last slot clipped"
                );
                Ok(())
            })
        })??;
        key("home", cx)?;
        let long = rows
            .iter()
            .enumerate()
            .max_by_key(|(_, s)| s.title.chars().count())
            .unwrap()
            .0;
        for _ in 0..long {
            key("down", cx)?;
        }
        key("enter", cx)?;
        ensure!(cx.update(|cx| view.read(cx).reading));
        frame("compact-detail", cx)?;
        capture::resize(h, WINDOW.min_size, cx).await?;
        let scroll = cx.update(|cx| view.read(cx).detail.scroll.clone());
        if scroll.max_offset().y > px(1.) {
            key("pagedown", cx)?;
            ensure!(
                scroll.offset().y < px(0.),
                "Page Down did not scroll the detail"
            );
            key("pageup", cx)?;
            ensure!(scroll.offset().y == px(0.) && current(cx) == Some(rows[long]));
        }
        click("back", 0, cx)?;
        ensure!(current(cx) == Some(rows[long]) && !cx.update(|cx| view.read(cx).reading));
        key("enter", cx)?;
        key("escape", cx)?;
        ensure!(!cx.update(|cx| view.read(cx).reading));
        cx.update(|cx| {
            h.update(cx, |_, w, cx| {
                appearance::set_material(Surface::Solid, w, cx)
            })
        })?;
        frame("solid", cx)?;
        Ok(())
    });
}
