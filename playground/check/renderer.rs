//! Check the projection and shared-context backports on the actual D3D device.
use super::*;

struct Strips;

impl Render for Strips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let strip = |angle, start, end| {
            div().w_full().flex_1().bg(linear_gradient(
                angle,
                linear_color_stop(rgb(0), start),
                linear_color_stop(rgb(0xffffff), end),
            ))
        };
        col()
            .size_full()
            .child(strip(135., 0., 1.))
            .child(strip(90., 0.5, 0.5))
            .child(strip(90., 0.65, 0.35))
            .child(
                div()
                    .w_full()
                    .flex_1()
                    .relative()
                    .bg(rgb(Palette::get(cx).blue))
                    .child(
                        glass::surfaces::panel(Palette::get(cx))
                            .absolute()
                            .inset(px(5.))
                            .p_0(),
                    ),
            )
    }
}

async fn open(cx: &mut AsyncApp) -> Result<AnyWindowHandle> {
    let pending = cx.update(|cx| {
        cx.open_window(
            WindowOptions {
                show: false,
                focus: false,
                ..Default::default()
            },
            |_, cx| cx.new(|_| Strips),
        )
    });
    let handle = pending.await?.into();
    capture::resize(handle, (480., 320.), cx).await?;
    Ok(handle)
}

fn inspect(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<()> {
    cx.update(|cx| {
        handle.update(cx, |_, w, cx| -> Result<()> {
            w.refresh();
            w.draw(cx).clear(cx);
            let image = w.render_to_image()?;
            let (width, height) = image.dimensions();
            let sample = |x: f32, y: f32| {
                image
                    .get_pixel((x * width as f32) as u32, (y * height as f32 / 4.) as u32)
                    .0[0]
            };
            // A 45 degree line on the six-to-one strip spans width + height.
            // Varying both axes rules out silently normalizing to a square.
            for (x, y) in [(0.15, 0.9), (0.5, 0.1), (0.85, 0.3)] {
                let expected = 255. * (6. * x + y) / 7.;
                let actual = sample(x, y);
                ensure!(
                    (actual as f32 - expected).abs() < 4.,
                    "Projected gradient at {x},{y}: {actual}, expected {expected}"
                );
            }
            for (y, edge) in [(1.5, 0.5), (2.5, 0.65)] {
                ensure!(
                    sample(edge - 0.015, y) < 4 && sample(edge + 0.015, y) > 251,
                    "Hard stop at {edge} in strip {y} was softened or reversed"
                );
            }
            Ok(())
        })
    })?
}

pub(super) async fn verify(cx: &mut AsyncApp) -> Result<()> {
    let first = open(cx).await?;
    inspect(first, cx)?;
    let next = open(cx).await?;
    inspect(next, cx)?;
    cx.update(|cx| next.update(cx, |_, w, _| w.remove_window()))?;
    cx.background_executor()
        .timer(Duration::from_millis(90))
        .await;
    inspect(first, cx)?;
    cx.update(|cx| first.update(cx, |_, w, _| w.remove_window()))?;
    println!("Verified oblique gradients, hard stops and rendering after a peer window closes");
    Ok(())
}
