//! Native fallback regression. Each surface straddles a black/white boundary.
use anyhow::{Result, ensure};
use gpui_liquid_glass::{
    Mode, Motion, Palette, Settings, Surface, appearance, capture,
    components::{col, row},
    gpui::{prelude::*, *},
    surfaces::{panel, sidebar, toolbar},
};

struct Overlay;

impl Render for Overlay {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::get(cx);
        col()
            .relative()
            .size_full()
            .child(
                row()
                    .absolute()
                    .inset_0()
                    .child(div().flex_1().h_full().bg(rgb(0)))
                    .child(div().flex_1().h_full().bg(rgb(0xffffff))),
            )
            .child(sidebar(p).w_full().h(relative(0.25)))
            .child(toolbar(p).w_full().h(relative(0.25)))
            .child(panel(p).w_full().h(relative(0.25)))
            .child(div().w_full().h(relative(0.25)).bg(p.panel()))
    }
}

fn main() {
    capture::run(
        Settings {
            mode: Mode::Light,
            surface: Surface::Solid,
            motion: Motion::Reduced,
        },
        |_, _| Overlay,
        async |window, _, cx| {
            for mode in [Mode::Light, Mode::Dark] {
                cx.update(|cx| {
                    window.update(cx, |_, w, cx| -> Result<()> {
                        appearance::set_mode(mode, w, cx);
                        w.refresh();
                        w.draw(cx).clear(cx);
                        let image = w.render_to_image()?;
                        let (width, height) = image.dimensions();
                        ensure!(width >= 100 && height >= 100);
                        let p = Palette::get(cx);
                        ensure!(!p.glass && !p.mica);
                        for (row, name) in ["sidebar", "toolbar", "panel", "document"]
                            .iter()
                            .enumerate()
                        {
                            let y = height * (row as u32 * 2 + 1) / 8;
                            let a = image.get_pixel(width / 4, y);
                            let b = image.get_pixel(width * 3 / 4, y);
                            ensure!(
                                a == b,
                                "{name} leaked its backdrop in {mode:?}: {a:?} vs {b:?}"
                            );
                            let expected = rgb(p.sheet);
                            let color = [expected.r, expected.g, expected.b];
                            ensure!(
                                (0..3).all(|i| a[i].abs_diff((color[i] * 255.).round() as u8) <= 2),
                                "unexpected {name} color in {mode:?}: {a:?}"
                            );
                        }
                        println!(
                            "{mode:?}: opaque sidebar, toolbar, panel and document at {}x",
                            w.scale_factor()
                        );
                        Ok(())
                    })
                })??;
            }
            Ok(())
        },
    );
}
