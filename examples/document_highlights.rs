//! Native test of wrapped Unicode text, overlapping hits and one-shot scrolling.
use anyhow::ensure;
use gpui_liquid_glass::{
    HighlightedText, MatchReveal, Mode, Motion, Palette, Pane, Settings, Surface, WindowConfig,
    appearance, capture,
    components::{bold, col, gap, row, text},
    gpui::{prelude::*, *},
};

struct Reader {
    document: SharedString,
    active: usize,
    reveal: MatchReveal,
    pane: Pane,
}

impl Reader {
    fn sample() -> Self {
        let document=(1..=35).map(|i|format!(
            "{i:02}   Coastal survey  /  潮间带记录\nThe coastal survey follows the tideline past a small bed of 海草 and the rocks on its eastern edge. A second reading is taken at low tide.\n\n"
        )).collect::<String>();
        let reveal = MatchReveal::default();
        reveal.request();
        Self {
            document: document.into(),
            active: 20,
            reveal,
            pane: Pane::default(),
        }
    }
}
impl Render for Reader {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.pane.tick(w, cx);
        let p = Palette::get(cx);
        let hits = self
            .document
            .match_indices("海草")
            .map(|(i, s)| i..i + s.len());
        let document = HighlightedText::new(self.document.clone(), hits, Some(self.active))
            .reveal(&self.reveal, &self.pane.scroll, 58.)
            .build(p)
            .text_size(px(17.))
            .line_height(px(29.))
            .text_color(rgb(p.ink));
        col()
            .size_full()
            .bg(p.panel())
            .font_family("Microsoft YaHei UI")
            .child(
                row()
                    .h(px(54.))
                    .px(px(24.))
                    .child(bold("Coastal survey", 18., p.ink))
                    .child(gap())
                    .child(text(
                        format!("海草     {} / 35", self.active + 1),
                        14.,
                        p.blue,
                    )),
            )
            .child(self.pane.wrap(
                "reading",
                div().w_full().px(px(32.)).pb(px(32.)).child(document),
                cx,
                |v| &mut v.pane,
            ))
    }
}

fn main() {
    let output = std::env::args_os().nth(1).map(std::path::PathBuf::from);
    capture::run_with_config(
        Settings {
            mode: Mode::Light,
            surface: Surface::Solid,
            motion: Motion::Reduced,
        },
        WindowConfig {
            initial_size: (840., 590.),
            min_size: (430., 390.),
            ..Default::default()
        },
        |_, _| Reader::sample(),
        async move |window, view, cx| {
            if let Some(dir) = &output {
                capture::fresh_output(dir)?;
            }
            for (name, mode, size) in [
                ("light", Mode::Light, (840., 590.)),
                ("narrow-dark", Mode::Dark, (430., 390.)),
            ] {
                capture::resize(window, size, cx).await?;
                cx.update(|cx| {
                    window.update(cx, |_, w, cx| {
                        appearance::set_mode(mode, w, cx);
                        view.update(cx, |reader, cx| {
                            reader.pane.reset();
                            reader.active = 20;
                            reader.reveal.request();
                            cx.notify();
                        });
                    })
                })?;
                capture::settle(window, cx)?;
                let offset = cx.update(|cx| view.read(cx).pane.scroll.offset().y);
                ensure!(
                    offset < px(-800.),
                    "did not reveal a distant match: {offset:?}"
                );
                ensure!(!cx.update(|cx| view.read(cx).reveal.pending()));
                if let Some(dir) = &output {
                    capture::save_frame(window, dir.join(format!("{name}.png")), cx)?;
                }
                cx.update(|cx| {
                    view.update(cx, |reader, cx| {
                        reader.pane.scroll.set_offset(point(px(0.), px(-150.)));
                        cx.notify();
                    })
                });
                capture::settle(window, cx)?;
                let manual = cx.update(|cx| view.read(cx).pane.scroll.offset().y);
                ensure!(
                    (manual + px(150.)).abs() < px(1.),
                    "repaint moved the reader: {manual:?}"
                );
                cx.update(|cx| {
                    view.update(cx, |reader, cx| {
                        reader.active = 0;
                        reader.reveal.request();
                        cx.notify();
                    })
                });
                capture::settle(window, cx)?;
                ensure!(
                    cx.update(|cx| view.read(cx).pane.scroll.offset().y) > px(-100.),
                    "reverse jump failed"
                );
                println!("{name} distant match, manual offset and reverse jump passed");
            }
            Ok(())
        },
    );
}
