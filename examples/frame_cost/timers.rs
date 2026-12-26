//! Wall-clock wakeups are separate from synthetic time and GPU measurements.
use super::*;
use gpui_liquid_glass::{
    ActivityIndicator, BarAction, LargeContentViewer, appearance,
    capture::{Pointer, Preview},
    components::row,
    gpui::assets::IconName,
};

#[derive(Default)]
struct Timers {
    renders: usize,
    spinner: bool,
    visits: usize,
}

impl Render for Timers {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.renders += 1;
        row().size_full().justify_center().when_else(
            self.spinner,
            |d| {
                d.child(ActivityIndicator::new())
                    .child(ActivityIndicator::new())
            },
            |d| {
                d.child(
                    LargeContentViewer::new(
                        "tools",
                        [BarAction::new("home", IconName::House, "Home", ())],
                        cx.listener(|v, _, _, cx| {
                            v.visits += 1;
                            cx.notify()
                        }),
                    )
                    .delay(Duration::from_millis(200)),
                )
            },
        )
    }
}

// A hidden HWND has no display loop. Deliver vsync callbacks and redraw
// only when the view actually sends a notification, never on the poll alone.
async fn pump(
    h: AnyWindowHandle,
    dirty: &std::cell::Cell<bool>,
    ms: u64,
    cx: &mut AsyncApp,
) -> Result<()> {
    let until = Instant::now() + Duration::from_millis(ms);
    while Instant::now() < until {
        cx.background_executor()
            .timer(Duration::from_millis(16))
            .await;
        cx.update(|cx| h.update(cx, |_, w, cx| w.simulate_next_frame(cx)))?;
        if dirty.replace(false) {
            cx.update(|cx| h.update(cx, |_, w, cx| w.draw(cx).clear(cx)))?;
        }
    }
    Ok(())
}

pub(super) fn run() {
    let settings = Settings {
        motion: Motion::Full,
        ..Default::default()
    };
    capture::run(
        settings,
        |_, _| Timers {
            spinner: true,
            ..Default::default()
        },
        async move |h, v, cx| {
            let dirty = std::rc::Rc::new(std::cell::Cell::new(false));
            let changed = dirty.clone();
            let _observer = cx.update(|cx| cx.observe(&v, move |_, _| changed.set(true)));
            let renders = |cx: &mut AsyncApp| cx.update(|cx| v.read(cx).renders);
            let visible = |cx: &mut AsyncApp| {
                cx.update(|cx| cx.global::<Preview>().rects.contains_key("tools-hud"))
            };
            let start = renders(cx);
            let at = Instant::now();
            pump(h, &dirty, 1000, cx).await?;
            let rate = (renders(cx) - start) as f64 / at.elapsed().as_secs_f64();
            println!("Two spinners, {rate:.1} redraws/s in hidden test host");
            ensure!(
                (1.0..=13.0).contains(&rate),
                "Spinner did not wake at its visual cadence"
            );
            cx.update(|cx| {
                h.update(cx, |_, w, cx| {
                    appearance::set_motion(Motion::Reduced, w, cx);
                    w.refresh();
                    w.draw(cx).clear(cx);
                })
            })?;
            pump(h, &dirty, 250, cx).await?;
            let start = renders(cx);
            pump(h, &dirty, 350, cx).await?;
            let idle = renders(cx) - start;
            println!("Reduced motion, {idle} idle renders in 350 ms");
            ensure!(idle <= 1, "Reduced motion kept the spinner alive");

            let press = |cx: &mut AsyncApp| {
                cx.update(|cx| {
                    h.update(cx, |_, w, cx| -> Result<_> {
                        cx.global_mut::<Preview>().rects.clear();
                        w.refresh();
                        w.draw(cx).clear(cx);
                        let pos = capture::check_target("tools", 0, (40., 40.), w, cx)?.center();
                        Pointer::Down.dispatch(pos, w, cx);
                        w.draw(cx).clear(cx);
                        Ok(pos)
                    })
                })
            };
            cx.update(|cx| {
                v.update(cx, |v, cx| {
                    v.spinner = false;
                    cx.notify();
                })
            });
            let pos = press(cx)??;
            dirty.set(false);
            ensure!(!visible(cx), "Preview appeared before hold threshold");
            let start = renders(cx);
            pump(h, &dirty, 450, cx).await?;
            println!(
                "Hold without pointer motion, {} additional renders",
                renders(cx) - start
            );
            ensure!(
                visible(cx),
                "Long press needs a wake even without pointer motion"
            );
            cx.update(|cx| h.update(cx, |_, w, cx| Pointer::Up.dispatch(pos, w, cx)))?;
            ensure!(cx.update(|cx| v.read(cx).visits) == 1);
            let pos = press(cx)??;
            cx.update(|cx| {
                h.update(cx, |_, w, cx| {
                    capture::key("escape", w, cx)?;
                    Pointer::Up.dispatch(pos, w, cx);
                    Ok::<_, anyhow::Error>(())
                })
            })??;
            pump(h, &dirty, 350, cx).await?;
            ensure!(
                !visible(cx) && cx.update(|cx| v.read(cx).visits) == 1,
                "Cancelled hold opened a viewer or invoked the action"
            );
            println!("Verified long press, release and cancellation");
            Ok(())
        },
    );
}
