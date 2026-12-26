# Use the library in an application

[Back to the Playground](../README.md) · [Component recipes](components.md) · [Verification](verification.md)

The supported configuration is Windows x64, Rust stable with the MSVC toolchain and a Windows SDK that includes `fxc.exe`. The SDK's shader compiler is also needed for release builds. The project builds directly from a checkout. The package currently has `publish = false`.

## Start a separate application

Clone the project and open PowerShell in its directory. The following command creates a new sibling folder. It leaves existing folders alone. Paths in the manifest are relative, so place the application on the same drive.

```powershell
./scripts/new-app.ps1 ../my-glass-app -Name my-glass-app -Template workspace
Set-Location ../my-glass-app
cargo run
./check.ps1 -Native
```

Choose [planner](../examples/planner/main.rs) when selections interact or conflict, [settings](../examples/settings/main.rs) for a live draft, [workspace](../examples/workspace/main.rs) for a searchable reader and independent favorites, or [quick](../examples/quick_start.rs) for the default Backdrop example. The v0.3.1 source checkout includes all four templates and the generator. The portable ZIP contains the Playground and four compiled demos.

Follow the generated `AGENTS.md`. The starter check above exercises the sample. Add application tests in `src/acceptance.rs`, extend the replay, fill `acceptance.json` and run `cargo fmt` and `./check.ps1 -Delivery`. [Tested example](acceptance.md) · [File-by-file guide](agent.md). Keep the application's `Cargo.lock` and the sibling library at the same revision for reproducible builds.

![The workspace starter with a virtual list and reading pane](media/workspace.png)

Compare the [schedule](media/planner.png), [quick preview](media/starter.png) and [settings editor](media/settings.png).

## Integrate an existing Cargo workspace

This example assumes the library is checked out next to the application. Put the dependency in the application package. Put the patch in the **top-level workspace manifest**, relative to that manifest. Cargo ignores patches declared only inside a dependency.

```toml
[dependencies]
gpui-liquid-glass = { path = "../gpui-liquid-glass" }

[patch.crates-io]
gpui_renderer_d3d11 = { path = "../gpui-liquid-glass/vendor/gpui_renderer_d3d11" }
```

For a Git dependency, replace both path entries with the same URL and full commit ID. Run `git rev-parse HEAD` in a published checkout and substitute its output for `REVISION` in both places. Commit the application's lockfile and update the two pins together.

```toml
[dependencies]
gpui-liquid-glass = { git = "https://github.com/tylevnovik/gpui-liquid-glass", rev = "REVISION" }

[patch.crates-io]
gpui_renderer_d3d11 = { git = "https://github.com/tylevnovik/gpui-liquid-glass", rev = "REVISION" }
```

For a release pin use `git rev-parse "v0.3.1^{commit}"` in a checkout with tags. The root patch and the library have to resolve to the same source. The [starter script](../scripts/new-app.ps1) disables the default `webview` feature. For an app that only renders GPUI controls, add `default-features = false` to the `gpui-liquid-glass` dependency above. Enable `serde` if you persist supported settings. Enable `capture` only in local test or documentation builds.

`WebView` accepts trusted static HTML fragments with an application-supplied fallback. The Windows implementation needs an installed WebView2 Runtime. The browser child draws above the GPUI surface. Retain the reader but call `.visible(false)` before opening an overlay. The [example](../playground/gallery/help.rs) shows a native reader for the same documents, and the [native replay](../playground/gallery/replay/web.rs) checks visibility, navigation and teardown.

Import GPUI Kit through `gpui_liquid_glass::gpui` to avoid duplicate GPUI types. Start with a single window.

```rust
use gpui_liquid_glass::{
    Palette, Settings, components::{bold, col},
    gpui::{prelude::*, *}, surfaces::{Scene, panel},
};

struct Welcome;

impl Render for Welcome {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::get(cx);
        col().size_full().items_center().justify_center()
            .bg(Scene::Tide.background(p))
            .child(panel(p).child(bold("Hello, glass", 24., p.ink)))
    }
}

fn main() {
    gpui_liquid_glass::run("Welcome", Settings::default(), |_, _| Welcome);
}
```

Use `cargo tree -i gpui_renderer_d3d11` to verify that the platform and the library both resolve to the same patched 0.3.0 directory. Missing `glass` imports usually mean that Cargo selected the registry renderer. Check the root patch before updating a lock file.

## Add an application component

The [gallery](gallery.md) is a separate binary. It uses the same imports, inputs and callback signatures available to an outside crate. Start with [the gallery root](../playground/gallery.rs) to see the state lifetime and [the navigation example](../playground/gallery/data.rs) for scroll ownership. Keep domain objects and asynchronous fetches in the application. `WindowShell` supplies the caption row, sidebar geometry and animated navigation entries. Compose these with `surfaces::sidebar`, `Tabs` and `Pane`.

The library requires the renderer’s `liquid-glass` feature. If Cargo reports a missing feature, check the patch path in the application root. This also keeps the shader cache separate from older 0.3.0 renderer builds sharing a target directory.

The optional `serde` feature adds lowercase serialization for `Mode`, `Surface` and `Motion`. It never writes preference files. Use `components::Labels` to supply localized caption, confirmation and notice labels. For pagination, select `pagination::Language` and pass a localized item name to `Pagination::language`. The `capture` feature is independent. Exclude it from a distributed binary.

## Custom windows

The default `run` helper initializes GPUI Kit, registers the bundled icon catalog, hosts a single view in `Root` and installs Windows appearance preferences. It starts at 1060 × 720 with a 720 × 500 minimum. To change those dimensions, use the same view factory with `run_with_config`.

```rust
let config = gpui_liquid_glass::WindowConfig {
    initial_size: (820., 600.),
    min_size: (440., 488.),
    ..Default::default()
};
gpui_liquid_glass::run_with_config("Welcome", Settings::default(), config, |_, _| Welcome);
```

Sizes use logical pixels. Each invalid dimension (non-finite or at most one pixel) falls back to its default. Initial dimensions grow to fit the minimum. Set `custom_titlebar: true` when the view supplies its own GPUI Kit `TitleBar`. The [Receipt Scanner header](../examples/receipt_scanner/view.rs) uses `components::captions` for Windows controls and disables the title bar's duplicate buttons.

For an application that owns its window lifecycle, see [the Playground entry point](../playground/main.rs). Initialize GPUI Kit, register `AllAssets` and call `appearance::install` when the first window is ready. The application owns its root, focus, resize handling and shutdown.

The appearance configuration and optical tuning are shared. Treat them as one active configuration per application. `Tuning::apply` updates the next frame across open windows, and the D3D11 renderer reads a process-wide optical snapshot. Copy Rust in the Playground exports the six tuning values. The selected background, shape and session presets are application state and stay local.

## Troubleshooting

| Symptom | What to check |
| --- | --- |
| Shader build fails | Install the Windows SDK with Visual Studio C++ Build Tools. If detection misses it, point `GPUI_FXC_PATH` at the SDK's x64 `fxc.exe`. |
| Old shaders after a change | Unset an obsolete `GPUI_SHADERS_DIR` override. The checked-in build script tracks both HLSL includes. |
| Motion snaps immediately | The default tracks Windows animation preferences. Use the Playground's **Animate** switch for a session override. |
| Solid surfaces | Check high contrast, system transparency and `GPUI_DISABLE_DIRECT_COMPOSITION`. Read `appearance::current(cx).reason`. Keep the fallback usable. |
| A popup is under a custom title bar | Set `.top_inset(height)` on the picker and pass its scroller with `.track_scroll(&handle)`. |
| Capture produces a 1×1 surface | Await `capture::resize` before reading the window. Check minimum dimensions. Use a Windows desktop session with D3D11 available. |
