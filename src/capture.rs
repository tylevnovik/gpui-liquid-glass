//! Opt-in geometry probes for reproducible tests. Nothing is recorded without
//! the capture feature and a Preview registered on the test App.
use crate::motion::{liquid::Surface, menu::Frame};
use gpui_kit::{App, Bounds, Global, Pixels, Styled as _};
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Preview {
    pub rects: BTreeMap<String, Vec<Bounds<Pixels>>>,
    pub lens: Option<(Bounds<Pixels>, Surface)>,
    pub menu: Option<(Bounds<Pixels>, Frame)>,
}
impl Global for Preview {}
thread_local! {
    pub(crate) static WEB_WINDOWS: std::cell::Cell<usize>=const {std::cell::Cell::new(0)};
}
/// Number of live native HTML controllers on this test thread.
pub fn web_windows() -> usize {
    WEB_WINDOWS.get()
}

pub fn record(id: &str, bounds: &[Bounds<Pixels>], cx: &mut App) {
    if cx.has_global::<Preview>() {
        let map = &mut cx.global_mut::<Preview>().rects;
        if let Some(rects) = map.get_mut(id) {
            rects.clear();
            rects.extend_from_slice(bounds);
        } else {
            map.insert(id.to_owned(), bounds.to_vec());
        }
    }
}

/// Tracked scroll containers store their children on the scroll handle. GPUI
/// sends the normal prepaint callback an empty vector for these containers.
pub fn record_scroll(id: &str, scroll: &gpui_kit::ScrollHandle, cx: &mut App) {
    if !cx.has_global::<Preview>() {
        return;
    }
    let bounds: Vec<_> = (0..scroll.children_count())
        .filter_map(|i| scroll.bounds_for_item(i))
        .map(|mut b| {
            b.origin += scroll.offset();
            b
        })
        .collect();
    record(id, &bounds, cx);
}

/// Inject pointer events into a test window without touching the system cursor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pointer {
    Move,
    Down,
    Drag,
    Up,
}

impl Pointer {
    pub fn dispatch(
        self,
        position: gpui_kit::Point<Pixels>,
        w: &mut gpui_kit::Window,
        cx: &mut App,
    ) {
        use gpui_kit::{MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PlatformInput};
        let event = match self {
            Pointer::Move | Pointer::Drag => PlatformInput::MouseMove(MouseMoveEvent {
                pressed_button: (self == Pointer::Drag).then_some(MouseButton::Left),
                position,
                ..Default::default()
            }),
            Pointer::Down => PlatformInput::MouseDown(MouseDownEvent {
                button: MouseButton::Left,
                position,
                click_count: 1,
                ..Default::default()
            }),
            Pointer::Up => PlatformInput::MouseUp(MouseUpEvent {
                button: MouseButton::Left,
                position,
                click_count: 1,
                ..Default::default()
            }),
        };
        w.dispatch_event(event, cx);
    }
}

/// Click a recorded target using its latest measured bounds. Control ids
/// must be unique in this window. Dispatch the whole gesture to GPUI.
pub fn click(id: &str, index: usize, w: &mut gpui_kit::Window, cx: &mut App) -> anyhow::Result<()> {
    let target = cx
        .try_global::<Preview>()
        .and_then(|v| v.rects.get(id))
        .and_then(|r| r.get(index))
        .ok_or_else(|| anyhow::anyhow!("Missing control {id} at {index}"))?
        .center();
    for action in [Pointer::Move, Pointer::Down, Pointer::Up] {
        action.dispatch(target, w, cx);
        w.draw(cx).clear(cx);
    }
    Ok(())
}

pub fn key(key: &'static str, w: &mut gpui_kit::Window, cx: &mut App) -> anyhow::Result<()> {
    use gpui_kit::{KeyDownEvent, KeyUpEvent, Keystroke, PlatformInput};
    w.dispatch_event(
        PlatformInput::KeyDown(KeyDownEvent {
            keystroke: Keystroke::parse(key)?,
            is_held: false,
            prefer_character_input: false,
        }),
        cx,
    );
    w.draw(cx).clear(cx);
    w.dispatch_event(
        PlatformInput::KeyUp(KeyUpEvent {
            keystroke: Keystroke::parse(key)?,
        }),
        cx,
    );
    w.draw(cx).clear(cx);
    Ok(())
}

/// Dispatch one platform file drag event without touching the OS cursor.
/// Send Entered, optional Pending events, then Submit or Exited. Each call
/// gets its own update so deferred listeners run between events.
pub fn file_drop(
    window: gpui_kit::AnyWindowHandle,
    event: gpui_kit::FileDropEvent,
    cx: &mut gpui_kit::AsyncApp,
) -> anyhow::Result<()> {
    cx.update(|cx| {
        window.update(cx, |_, w, cx| {
            w.dispatch_event(gpui_kit::PlatformInput::FileDrop(event), cx);
            w.draw(cx).clear(cx);
        })
    })
}

/// Resize a native window without closing it. A hidden D3D surface can start
/// as a single pixel, so wait for its real client size before reading pixels.
pub async fn resize(
    window: gpui_kit::AnyWindowHandle,
    dims: (f32, f32),
    cx: &mut gpui_kit::AsyncApp,
) -> anyhow::Result<()> {
    use gpui_kit::{px, size};
    anyhow::ensure!(
        dims.0.is_finite() && dims.1.is_finite() && dims.0 > 1. && dims.1 > 1.,
        "Invalid capture dimensions"
    );
    let extent = size(px(dims.0), px(dims.1));
    cx.update(|cx| window.update(cx, |_, w, _| w.resize(extent)))?;
    for delay in [60, 60, 90, 120, 180, 250] {
        cx.background_executor()
            .timer(std::time::Duration::from_millis(delay))
            .await;
        let actual = cx.update(|cx| {
            window.update(cx, |_, w, cx| {
                w.bounds_changed(cx);
                w.refresh();
                w.draw(cx).clear(cx);
                w.viewport_size()
            })
        })?;
        if (actual.width - extent.width).abs() <= px(1.)
            && (actual.height - extent.height).abs() <= px(1.)
        {
            return Ok(());
        }
    }
    anyhow::bail!(
        "Window did not reach {} × {} logical pixels. Check minimum size and display bounds",
        dims.0,
        dims.1
    )
}

/// Draw and save a single frame. Reusable within an existing test host.
/// Neither this nor the resize helper terminates the app.
pub fn save_frame(
    window: gpui_kit::AnyWindowHandle,
    path: impl AsRef<std::path::Path>,
    cx: &mut gpui_kit::AsyncApp,
) -> anyhow::Result<()> {
    let path = path.as_ref();
    cx.update(|cx| {
        window.update(cx, |_, w, cx| -> anyhow::Result<()> {
            w.refresh();
            w.draw(cx).clear(cx);
            let picture = w.render_to_image()?;
            anyhow::ensure!(
                picture.width() > 1 && picture.height() > 1,
                "Window has no drawable frame"
            );
            picture.save(path)?;
            println!(
                "Saved {} × {} {}",
                picture.width(),
                picture.height(),
                path.display()
            );
            Ok(())
        })
    })?
}

/// Capture the default dimensions at the normal entry point.
pub async fn save_window(
    window: gpui_kit::AnyWindowHandle,
    path: std::path::PathBuf,
    cx: &mut gpui_kit::AsyncApp,
) -> anyhow::Result<()> {
    snapshot(window, path, crate::WindowConfig::default(), cx).await
}

pub(crate) async fn snapshot(
    window: gpui_kit::AnyWindowHandle,
    path: std::path::PathBuf,
    config: crate::WindowConfig,
    cx: &mut gpui_kit::AsyncApp,
) -> anyhow::Result<()> {
    let dims = match std::env::var("GLASS_SNAPSHOT_SIZE") {
        Ok(value) => dimensions(&value)?,
        Err(_) => config.dimensions().0,
    };
    save_window_at(window, path, dims, cx).await
}

fn dimensions(s: &str) -> anyhow::Result<(f32, f32)> {
    let (w, h) = s
        .split_once(['x', 'X', '×'])
        .ok_or_else(|| anyhow::anyhow!("Expected WIDTHxHEIGHT"))?;
    let size = (w.trim().parse::<u16>()?, h.trim().parse::<u16>()?);
    anyhow::ensure!(
        (1..=8192).contains(&size.0) && (1..=8192).contains(&size.1),
        "Dimensions outside supported range"
    );
    Ok((size.0.into(), size.1.into()))
}

/// Capture an explicit size and leave the window open. For asynchronous
/// views, prefer waiting on application state and calling save_frame directly.
pub async fn save_window_at(
    window: gpui_kit::AnyWindowHandle,
    path: std::path::PathBuf,
    dims: (f32, f32),
    cx: &mut gpui_kit::AsyncApp,
) -> anyhow::Result<()> {
    resize(window, dims, cx).await?;
    for delay in [60, 120, 180, 180] {
        cx.background_executor()
            .timer(std::time::Duration::from_millis(delay))
            .await;
        cx.update(|cx| {
            window.update(cx, |_, w, cx| {
                w.refresh();
                w.draw(cx).clear(cx)
            })
        })?;
    }
    save_frame(window, path, cx)
}

/// A hidden host for application-level checks. The test callback can resize
/// the same window, dispatch events and save any number of frames.
/// Errors are printed and set a failing status for use in a test script.
pub fn run<V: gpui_kit::Render + 'static>(
    settings: crate::Settings,
    make: impl FnOnce(&mut gpui_kit::Window, &mut gpui_kit::Context<V>) -> V + 'static,
    exercise: impl AsyncFnOnce(
        gpui_kit::AnyWindowHandle,
        gpui_kit::Entity<V>,
        &mut gpui_kit::AsyncApp,
    ) -> anyhow::Result<()>
    + 'static,
) {
    run_with_config(settings, crate::WindowConfig::default(), make, exercise);
}

/// Run a hidden replay with the same window chrome and bounds as the application.
pub fn run_with_config<V: gpui_kit::Render + 'static>(
    settings: crate::Settings,
    config: crate::WindowConfig,
    make: impl FnOnce(&mut gpui_kit::Window, &mut gpui_kit::Context<V>) -> V + 'static,
    exercise: impl AsyncFnOnce(
        gpui_kit::AnyWindowHandle,
        gpui_kit::Entity<V>,
        &mut gpui_kit::AsyncApp,
    ) -> anyhow::Result<()>
    + 'static,
) {
    use gpui_kit::{AppContext as _, component::Root, rgba};
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(move |cx| {
            gpui_kit::init(cx);
            cx.set_global(Preview::default());
            let pending = cx.open_window(config.options("", false, cx), move |w, cx| {
                crate::appearance::install(w, cx, settings);
                let view = cx.new(|cx| make(w, cx));
                cx.new(|cx| Root::new(view, w, cx).bg(rgba(0)))
            });
            cx.spawn(async move |cx| {
                let result = async {
                    let handle = pending.await?;
                    let view = cx.update(|cx| {
                        handle.update(cx, |root, _, _| {
                            root.view().clone().downcast::<V>().expect("capture root")
                        })
                    })?;
                    resize(handle.into(), config.dimensions().0, cx).await?;
                    exercise(handle.into(), view, cx).await
                }
                .await;
                finish(result, cx);
            })
            .detach();
        });
}

pub(crate) fn finish(result: anyhow::Result<()>, cx: &mut gpui_kit::AsyncApp) {
    if let Err(error) = result {
        eprintln!("Native capture failed: {error:#}");
        std::process::exit(1);
    }
    cx.update(|cx| cx.quit());
}

thread_local! {
    static FRAME: std::cell::Cell<Option<std::time::Instant>> = const { std::cell::Cell::new(None) };
}
pub(crate) fn frame_time() -> Option<std::time::Instant> {
    FRAME.get()
}

/// Override the library animation clock on this thread for a frame sequence.
/// Start before the first gesture. Advance monotonically, then end the session
/// after the last frame. This never changes the OS or GPUI clock.
pub fn set_frame_time(time: Option<std::time::Instant>) {
    FRAME.set(time);
}

#[cfg(test)]
mod tests {
    #[test]
    fn valid_dimensions() {
        for value in ["720x500", "720 X 500", "720×500"] {
            assert_eq!(super::dimensions(value).unwrap(), (720., 500.));
        }
        for value in ["0x0", "20000x20000", "abc", "NaNx500", "3x4x5"] {
            assert!(super::dimensions(value).is_err());
        }
    }
}
