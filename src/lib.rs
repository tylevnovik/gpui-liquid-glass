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
pub mod controls;
pub use chart::{Chart, ChartKind, HeatCell, HeatMap, Series};
pub use controls::*;
pub mod dialog;
pub mod document;
pub use components::empty as empty_state;
pub use document::{Form, MetricCard};
pub mod graph;
pub mod highlight;
pub use graph::GraphView;
pub use highlight::{HighlightedText, MatchReveal};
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
pub use components::{
    ControlStyle, Glass, HistogramBin, Palette, RankedItem, button, histogram, ranked_bars, tool,
};
pub use dialog::{Dialog, Question};
pub use notice::{Notice, Placement};
pub use surfaces::{DropContent, drop_zone};
pub use tabs::{Slider, Switch, Tabs};
pub use tuning::{Dynamics, Optics, Tuning};

use gpui_kit::{
    App, AppContext, Bounds, Context, Render, Styled, TaskExt, Window, WindowBounds, WindowOptions,
    component::{Root, TitleBar},
    px, rgba, size,
};

/// Geometry in logical pixels, shared by the interactive and capture hosts.
#[derive(Clone, Copy, Debug)]
pub struct WindowConfig {
    pub initial_size: (f32, f32),
    pub min_size: (f32, f32),
    /// Let the view draw a GPUI Kit `TitleBar`, including its caption buttons.
    pub custom_titlebar: bool,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            initial_size: (1060., 720.),
            min_size: (720., 500.),
            custom_titlebar: false,
        }
    }
}

impl WindowConfig {
    fn dimensions(self) -> ((f32, f32), (f32, f32)) {
        fn valid(value: f32, fallback: f32) -> f32 {
            if value.is_finite() && value > 1. {
                value
            } else {
                fallback
            }
        }
        let defaults = Self::default();
        let min = (
            valid(self.min_size.0, defaults.min_size.0),
            valid(self.min_size.1, defaults.min_size.1),
        );
        let initial = (
            valid(self.initial_size.0, defaults.initial_size.0).max(min.0),
            valid(self.initial_size.1, defaults.initial_size.1).max(min.1),
        );
        (initial, min)
    }

    fn options(self, title: &'static str, visible: bool, cx: &App) -> WindowOptions {
        let (initial, min) = self.dimensions();
        let mut options = if self.custom_titlebar {
            TitleBar::window_options()
        } else {
            WindowOptions::default()
        };
        options.titlebar.get_or_insert_default().title = Some(title.into());
        options.show = visible;
        options.focus = visible;
        options.window_bounds = Some(WindowBounds::Windowed(Bounds::centered(
            None,
            size(px(initial.0), px(initial.1)),
            cx,
        )));
        options.window_min_size = Some(size(px(min.0), px(min.1)));
        options
    }
}

/// Host a single top-level view with the default [WindowConfig].
pub fn run<V: Render + 'static>(
    title: &'static str,
    settings: Settings,
    make: impl FnOnce(&mut Window, &mut Context<V>) -> V + 'static,
) {
    run_with_config(title, settings, WindowConfig::default(), make);
}

/// Use a custom window size or title bar with the same assets, preferences,
/// shutdown handling and optional snapshot support as [run].
pub fn run_with_config<V: Render + 'static>(
    title: &'static str,
    settings: Settings,
    config: WindowConfig,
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
            let window = cx.open_window(config.options(title, visible, cx), move |window, cx| {
                appearance::install(window, cx, settings);
                let content = cx.new(|cx| make(window, cx));
                cx.new(|cx| Root::new(content, window, cx).bg(rgba(0)))
            });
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
                    let result = capture::snapshot(_handle.into(), path, config, cx).await;
                    capture::finish(result, cx);
                    return Ok(());
                }
                cx.update(|cx| cx.activate(true));
                Ok::<_, anyhow::Error>(())
            })
            .detach_and_log_err(cx);
        });
}

#[cfg(test)]
mod tests {
    use super::WindowConfig;

    #[test]
    fn default_window_keeps_its_original_geometry() {
        assert_eq!(
            WindowConfig::default().dimensions(),
            ((1060., 720.), (720., 500.))
        );
    }

    #[test]
    fn compact_window_respects_minimum_and_falls_back_per_axis() {
        let config = WindowConfig {
            initial_size: (400., f32::NAN),
            min_size: (440., 488.),
            custom_titlebar: true,
        };
        assert_eq!(config.dimensions(), ((440., 720.), (440., 488.)));
        let invalid = WindowConfig {
            min_size: (f32::INFINITY, 0.),
            ..config
        };
        assert_eq!(invalid.dimensions(), ((720., 720.), (720., 500.)));
    }
}
