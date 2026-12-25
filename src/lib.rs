//! Windows liquid glass surfaces, deformable controls and motion for GPUI.
//! Start with [run] and the `quick_start` example. The root Cargo manifest must
//! select the patched D3D11 renderer; see the integration guide.
pub use gpui_kit as gpui;
pub mod appearance;
pub mod autocomplete;
pub use autocomplete::{Autocomplete, Suggestion, SuggestionAction, Suggestions};
#[cfg(feature = "capture")]
pub mod capture;
pub mod chart;
pub mod components;
pub use chart::{Chart, ChartKind, HeatCell, HeatMap, Series};
pub mod dialog;
pub mod document;
pub use components::empty as empty_state;
pub use document::{Form, MetricCard};
pub mod graph;
pub use graph::GraphView;
pub mod motion;
pub mod notice;
pub mod pagination;
pub mod shell;
pub mod split;
pub mod surfaces;
pub use pagination::{PageAction, Pagination};
pub use shell::WindowShell;
pub use split::{Pane, SplitView};
pub mod table;
pub use table::DataTable;
pub mod tabs;
pub mod timeline;
pub mod tuning;
pub use timeline::Timeline;

pub use appearance::{Mode, Motion, Settings, Surface};
pub use components::picker::{Button as Picker, Choice, Style as PickerStyle, action_menu};
pub use components::{Glass, Palette, button, tool};
pub use dialog::{Dialog, Question};
pub use notice::{Notice, Placement};
pub use tabs::{Slider, Switch, Tabs};
pub use tuning::{Dynamics, Optics, Tuning};

use gpui_kit::{component::Root, *};

/// Host a single top-level view in a standard native window. For custom chrome
/// call [appearance::install] in an existing GPUI Kit window instead.
pub fn run<V: Render + 'static>(
    title: &'static str,
    settings: Settings,
    make: impl FnOnce(&mut Window, &mut Context<V>) -> V + 'static,
) {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(move |cx| {
            gpui_kit::init(cx);
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();
            #[cfg(feature = "capture")]
            let snapshot = std::env::var_os("GLASS_SNAPSHOT").map(std::path::PathBuf::from);
            #[cfg(feature = "capture")]
            let visible = snapshot.is_none();
            #[cfg(not(feature = "capture"))]
            let visible = true;
            let window = cx.open_window(
                WindowOptions {
                    show: visible,
                    focus: visible,
                    window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                        None,
                        size(px(1060.), px(720.)),
                        cx,
                    ))),
                    window_min_size: Some(size(px(720.), px(500.))),
                    titlebar: Some(TitlebarOptions {
                        title: Some(title.into()),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                move |window, cx| {
                    appearance::install(window, cx, settings);
                    let content = cx.new(|cx| make(window, cx));
                    cx.new(|cx| Root::new(content, window, cx).bg(rgba(0)))
                },
            );
            cx.spawn(async move |cx| {
                let _handle = match window.await {
                    Ok(handle) => handle,
                    Err(error) => {
                        #[cfg(feature = "capture")]
                        if snapshot.is_some() {
                            capture::finish(Err(error), cx);
                            return Ok(());
                        }
                        cx.update(|cx| cx.quit());
                        return Err(error);
                    }
                };
                #[cfg(feature = "capture")]
                if let Some(path) = snapshot {
                    let result = capture::save_window(_handle.into(), path, cx).await;
                    capture::finish(result, cx);
                    return Ok(());
                }
                cx.update(|cx| cx.activate(true));
                Ok::<_, anyhow::Error>(())
            })
            .detach_and_log_err(cx);
        });
}
