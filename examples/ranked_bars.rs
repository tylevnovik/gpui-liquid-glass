//! A short report with keyboard and pointer activation.
#![cfg_attr(
    all(windows, not(debug_assertions), not(feature = "capture")),
    windows_subsystem = "windows"
)]
use gpui_liquid_glass::{
    Palette, Settings,
    components::{RankedItem, bold, col, ranked_bars, text},
    gpui::{prelude::*, *},
};

struct Summary {
    picked: Option<usize>,
}

impl Render for Summary {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::get(cx);
        let labels = [
            "Basin and range",
            "Rivers and estuaries",
            "Urban ecology",
            "Islands with unusually long display names",
            "Unclassified",
        ];
        let data = [1203, 604, 301, 148, 0];
        let items = (0..data.len()).map(|i| RankedItem::new(labels[i], labels[i], data[i], i));
        col()
            .size_full()
            .items_center()
            .justify_center()
            .bg(p.base())
            .child(
                col()
                    .w(px(340.))
                    .p(px(24.))
                    .gap(px(16.))
                    .rounded(px(18.))
                    .bg(p.panel())
                    .child(bold("Field observations", 20., p.ink))
                    .child(ranked_bars(
                        "groups",
                        p,
                        p.card[0],
                        items,
                        cx.listener(|this, i: &usize, _, cx| {
                            this.picked = Some(*i);
                            cx.notify();
                        }),
                    ))
                    .child(
                        text(
                            self.picked.map_or("Select a group", |i| labels[i]),
                            13.,
                            p.muted,
                        )
                        .truncate(),
                    ),
            )
    }
}

fn main() {
    #[cfg(feature = "capture")]
    {
        let mut args = std::env::args_os().skip(1);
        let output = if args.next().as_deref() == Some(std::ffi::OsStr::new("--verify")) {
            Some(
                args.next()
                    .expect("Pass a new output directory after --verify"),
            )
        } else {
            std::env::var_os("RANKED_BARS_VERIFY")
        };
        if let Some(dir) = output {
            verify(dir.into());
            return;
        }
    }
    gpui_liquid_glass::run("Observations", Settings::default(), |_, _| Summary {
        picked: None,
    });
}

#[cfg(feature = "capture")]
fn verify(dir: std::path::PathBuf) {
    use gpui_liquid_glass::{Mode, Motion, Surface, appearance, capture};
    capture::run(
        Settings {
            mode: Mode::Light,
            motion: Motion::Reduced,
            ..Default::default()
        },
        |_, _| Summary { picked: None },
        async move |handle, view, cx| {
            capture::fresh_output(&dir)?;
            capture::resize(handle, (760., 510.), cx).await?;
            capture::save_frame(handle, dir.join("counts.png"), cx)?;
            cx.update(|cx| handle.update(cx, |_, w, cx| capture::click("groups", 2, w, cx)))??;
            anyhow::ensure!(cx.update(|cx| view.read(cx).picked) == Some(2));
            cx.update(|cx| {
                handle.update(cx, |_, w, cx| {
                    w.focus_next(cx);
                    capture::key("enter", w, cx)
                })
            })??;
            anyhow::ensure!(cx.update(|cx| view.read(cx).picked) == Some(3));
            cx.update(|cx| {
                handle.update(cx, |_, w, cx| {
                    appearance::set_mode(Mode::Dark, w, cx);
                    appearance::set_material(Surface::Solid, w, cx);
                })
            })?;
            capture::save_frame(handle, dir.join("counts-dark.png"), cx)
        },
    );
}
