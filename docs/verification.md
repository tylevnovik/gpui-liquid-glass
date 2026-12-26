# Verification

These checks target Windows x64. A desktop session with D3D11 and transparency enabled is required for optical checks. Unit tests and Clippy can run without a visible application window.

## Build and test

```powershell
cargo fmt --all -- --check
cargo test --locked --all-targets
cargo test --locked --all-targets --all-features
cargo test --locked --all-targets --no-default-features
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo clippy --locked --all-targets --no-default-features -- -D warnings
cargo doc --locked --all-features --no-deps
cargo build --release --locked --bins --examples
python -B scripts/test-search.py
./scripts/test-starters.ps1
```

## Solid surfaces

Run `cargo run --locked --no-default-features --features capture --example solid_overlay` on Windows. A sidebar, toolbar, form panel and document straddle black and white backgrounds in each theme. The two center samples must match each other and the expected sheet color. This checks the fallback used for solid material and disabled transparency. Mica keeps its separate tint.

## Document matches

Run `cargo run --locked --features capture --example document_highlights -- target/highlight-check` with a fresh output path. The example checks forward and reverse jumps in wrapped mixed-language text and verifies that a later repaint preserves the manual scroll offset. Inspect the active and secondary marks in the light and narrow dark frames. Omit the output path to run the assertions without saving images.

## Native checks

Start in the repository root. Use fresh output folders. The file browser check refuses an existing destination, then creates its own synthetic directory inside the new destination.

```powershell
cargo run --release --locked --features capture -- --verify captures/playground
cargo run --release --locked --features capture --example files -- --verify captures/files
cargo run --release --locked --features capture --example receipt_scanner -- --verify captures/receipt
cargo run --release --locked --features capture --example ranked_bars -- --verify captures/ranked
cargo run --release --locked --features capture --example workspace -- --verify captures/workspace
cargo run --release --locked --features capture --example settings -- --verify captures/settings
cargo run --release --locked --features capture --example planner -- --verify captures/planner
./scripts/test-starters.ps1 -Native
```

The [Playground checks](../playground/check/assertions.rs) dispatch GPUI pointer events to measured targets and check state and geometry. They cover grabbing, dragging and releasing a lens, switching shapes, crossing the resting point, cancelling a slider, keyboard movement, menu selection, dialog cancellation and confirmation, dark and light themes, solid fallback, reduced motion and a compact viewport. The shader check varies one parameter at a time and counts pixels that change inside the lens on a fixed grid. The result varies by display scale and GPU.

The [component replay](../playground/gallery/replay.rs) is included in `--verify`. It visits [all 60 sidebar destinations](uikit.md) at two sizes. The wide pass checks interactions. The compact pass exercises layout and navigation with reduced motion. The replay clicks heat cells, follows focus with the keyboard, expands a row, drags lenses and verifies that menu choices preserve the chart position. Separate input transactions exercise composition-aware submission, including full-width page digits and rejection of out-of-range input. The test leaves the system clipboard alone.

For a quick pass choose a comma-separated list of page title fragments. Use `--verify` for the full input sequence. `--gallery` repeats the gallery without the optical lens probes. With `GLASS_SOLID` set it disables glass and checks the solid fallback.

```powershell
try {
    $env:GLASS_TOUR = 'pop-up,color wells,sheets'
    cargo run --locked --features capture -- --tour captures/selection
    $env:GLASS_SOLID = '1'
    cargo run --locked --features capture -- --gallery captures/solid
} finally {
    $env:GLASS_TOUR = $null
    $env:GLASS_SOLID = $null
}
```

The [Web view replay](../playground/gallery/replay/web.rs) checks actual WebView2 titles, bounds, visibility, navigation and controller release. Native child windows are excluded from GPUI captures. To require the installed runtime, set `$env:GLASS_REQUIRE_WEBVIEW = '1'` before `--verify` or a `--tour` that includes `Web view`. Clear the variable before checking the native reader with `--no-default-features --features capture`.

The [Files replay](../examples/files/replay.rs) waits for real background work, checks selection and filtering, switches layouts, visits an empty directory and exercises the missing-folder error. It writes only test material in its output folder. The application itself reads local files and never invokes an external viewer.

The [reader](../examples/workspace/replay.rs) and [preference editor](../examples/settings/replay.rs) test the starter flows at their initial and minimum sizes. Use `capture::fresh_output` to reserve a new directory. Use `capture::checked_click` to clear old measurements, redraw, check a target's minimum size and viewport position and send a complete gesture. Assert the resulting state. A target can still be clipped by an ancestor or covered by another layer. The reader checks the first and last selected rows against their list bounds. Wait for background state before `capture::settle`. That helper advances the library clock by 1.2 seconds and keeps it virtual for the rest of the replay. Use the wall-clock timer probe separately.

The [planner replay](../examples/planner/replay.rs) checks two dates, stable totals across filters, a compact back path, the split breakpoint, cancellation by keyboard and pointer, and the exact entries after confirmation. The sample emits eleven frames. If the first day lacks three consecutive entries where only the middle overlaps both others, the replay reports a skip and emits eight frames. Review the skip before claiming conflict coverage.

The [starter check](../scripts/test-starters.ps1) generates four independent Cargo applications. CI compiles the [documented Rust test](acceptance.md) and rejects empty lists, starter-only evidence, invalid file names, absent tests and ignored tests. With a desktop, add `-Native` to verify fresh output, including a rejection of an old frame.

In the generated application use `./check.ps1 -Native` to exercise the starter. Use `./check.ps1 -Delivery` to run the application's declared checks. It verifies exact test names and PNG headers in a new directory, writes `evidence.json` and leaves semantic and visual review to the developer. [Review notes](agent-review.md) · [Blind study](blind-study.zh-CN.md).

The [Receipt Scanner replay](../examples/receipt_scanner/replay.rs) uses `capture::run_with_config` to exercise the same custom title bar and window limits as the interactive example. It checks equal cell widths, drag reversal and cancellation, keyboard selection, validation, Escape dismissal, platform file drags after keyboard input, cancelled work and a completed sample. `capture::file_drop` injects one GPUI file event at a time. The paths are synthetic. The replay leaves the system clipboard, cursor and file picker alone. Inspect the day, night, compact, hover, progress, error and solid frames in the fresh output folder.

To capture one ordinary example, use the standard host. The size is in logical pixels. The default is 1060 × 720 or the configured initial size for `run_with_config`. The output directory must exist.

```powershell
$env:GLASS_SNAPSHOT = Join-Path $env:TEMP 'glass.png'
$env:GLASS_SNAPSHOT_SIZE = '720x500'
try {
    cargo run --locked --features capture --example quick_start
} finally {
    Remove-Item Env:GLASS_SNAPSHOT, Env:GLASS_SNAPSHOT_SIZE
}
```

A single-shot application exits after saving. For sequences use `capture::run` with an async callback as in Files. Its `resize`, `click`, `key`, `Pointer::dispatch` and `save_frame` functions can operate on the same window repeatedly. Wait for the model before saving asynchronous data. The helpers use GPUI events and read back this application's own window. The feature is opt-in.

### Control geometry

The [native geometry checks](../playground/gallery/replay/geometry.rs) run in `--verify`, `--gallery` and matching `--tour` pages. They compare the actual bounds and window pixels in both layouts. The separate backdrop comparison can match perfectly when both render paths draw the same layout mistake.

### Fractional scaling and interrupted gestures

Run `--verify` at a fractional scale such as 125% or 175%. The [long menu replay](../playground/presets/replay.rs) creates 55 temporary presets and measures the current option against its trigger at 31 instants from 8 to 650 ms. Allow one physical pixel for the difference between odd and even heights. Inspect `long-picker-40.png` and `long-picker-650.png` for a continuous label. Escape must preserve the current value. Opening again and clicking the adjacent row must choose exactly that row. A selection constrained by a window edge travels with the opening list.

The [edge regression](../src/components/picker/shape.rs) also checks menus that fit at rest but spring past the window margin. Run `cargo test --locked --lib spring_overshoot_keeps_a_fitting_row`. For a native check, center a 55-item Picker in a 788 × 720 logical-pixel window at 175% scaling. Open the first, 36th and last selections. Watch the row center against the trigger for the full first half-second, including peak spring travel around 167 ms. The rim can expand without moving a fitting row. Repeat at height 800 to check that free edges still bounce. Hold the last selection, drag one row up, and release. The 54th item must be selected.

Run `cargo run --locked --release --features capture --example popup_bounds` at 100% and at a fractional scale. The [native menu check](../examples/popup_bounds.rs) opens eight command menus against the right edge of a 930 × 650 window in both glass and solid modes. It checks the fitted margin (14 device pixels at 175%, 8 at 100%), a stationary trigger and exactly one invocation of the clicked command. The popup origin is resolved before the children are painted, so the clickable rows use the same physical coordinates as the visible labels.

For a short pass use `--tour` with `GLASS_TOUR` set to `Pop-up,Date & time,Font picker,Segmented controls,Sliders,Tab bar,Page control,Swipe & reorder,Context menus`. Repeat with `GLASS_SOLID=1`. The interaction checks cover the following cases.

- Open the date, font and help panels. The button stays still and the panel stays on one side as it opens.
- Grab a wheel or a reordered row while it is moving. Use the visible position for the press. Check cancellation and release without a second move.
- Click the first pixel of a joined segment or page dot. The cell beginning there owns the click. Changing tab geometry must place the selection correctly on the first frame.
- Press and release off center on the slider thumb without changing its value. Activate the small expand button while the larger rail is still fading.

The unit tests also exercise a page window with more than nine dots, offscreen menu choices after disabled entries, and a page scrubber with more pages than distinct pixel positions.

### More layout checks

```powershell
try {
    $env:GLASS_TOUR = 'Metric cards,Data table,Stepper,Progress & gauges,Segmented controls,Sliders,Tab bar,Image view,Color wells,Onscreen keyboard,Swipe & reorder'
    cargo run --release --locked --features capture -- --tour captures/geometry
    $env:GLASS_SOLID = '1'
    cargo run --release --locked --features capture -- --tour captures/geometry-solid
} finally {
    $env:GLASS_TOUR = $null
    $env:GLASS_SOLID = $null
}
```

- Check the four settled insets, cell widths and selection bounds to within one device pixel after snapping. An intentional overshoot during a drag is allowed. Check the track centers of the switch and continuous slider separately.
- With an unknown transfer total, sample six phases of the progress bar. Both ends must light up without filling their corners. Under reduced motion compare the entire center line on successive frames.
- Sample inside the arcs against the flat surrounding page. Cover the first and last metric, a lifted list row at either end, an image after zoom and pan, and the bottom scroll edge. Sample the highlight near the seam of the stepper and the corner of a keyboard key.
- Expand a table row and change column groups. Check that the indent under its disclosure has a continuous background and that there is space before the next separator.
- The [color replay](../playground/gallery/replay/geometry/colors.rs) visits all 96 cells. Each move must leave all grid rectangles, both triggers, the mode rail and the opacity slider unchanged. Verify selected and hovered cells, keyboard focus, switching modes, alpha and the two ambiguous hue endpoints.

### Windows geometry run on 2026-12-26

Compare the same control at rest in both windows. At 175% the dark-window probes measured these **physical pixels** before and after the contour changes. The two widths gave the same measurements.

| What to measure | Before | After |
| --- | ---: | ---: |
| First Chart segment, left / top / bottom | 7 / 5 / 5 | 7 / 7 / 7 |
| First Home tab, left / top / bottom | 7 / 5 / 5 | 9 / 9 / 9 |
| Yellow cell, initial / hover / selected | 42 / 47 / 48 | 42 / 42 / 42 |
| Horizontal travel of the color well and the opacity rail during the same six states | 10 | 0 |

The [design dimensions](design.md#working-dimensions) use logical pixels. Check the snapped bounds at the current scale. These physical measurements are examples for a specific scale.

The full run wrote 208 PNGs and the solid gallery wrote 192 at each scale on one Windows machine. At both 175% desktop scaling and an effective 100% in a separate process, all 270 full-run and 246 solid-gallery comparisons passed. Each pair compares batched and separate draws of the **same version**. The geometry probes above separately test contours, layout and interaction.

## Reproduce the README film

These commands reproduce the two silent Playground demos linked in the README. The [48-second launch film](https://github.com/tylevnovik/gpui-liquid-glass/releases/tag/v0.3.0) combines native captures with 3D animation, camera moves, retimed interactions and an original score. Its 60 fps playback rate describes the video. See [frame costs](performance.md) for renderer measurements.

Install an FFmpeg build containing libx264 and libwebp_anim. Use a fresh directory with space for the intermediate PNGs. The command retains the frames for inspection.

```powershell
./scripts/record.ps1 -Output ./captures/film
./scripts/record.ps1 -Components -Output ./captures/controls
```

For a separate FFmpeg executable, supply `-Encoder 'path\to\ffmpeg.exe'`. The [driver](../playground/check/film.rs) steps the library animation clock by 1/60 second, draws the same controls, and adds a contact marker inside the application. It renders 1,801 frames over 30.02 seconds. The opening 180 frames make a three-second loop. The encoder creates a silent H.264 video, an animated WebP and a PNG poster.

The second command records the [component film](media/components.mp4) in 1,469 frames over 24.48 seconds. Each cut opens a page through the sidebar. Dragging, release and menu changes use the regular view events.

## Windows run for 0.3.0

The release build was checked on Windows x64 with D3D11. Both sizes were exercised at 175% desktop scale and at an effective 100% using DPI compatibility mode for a separate process on the same machine.

| Check | Observed result |
| --- | --- |
| Locked Rust tests | 105 default, 107 all features, 104 without default features. Strict Clippy passed for all three. |
| Formatting and guides | Rust formatting, six component finder tests and documentation with warnings denied passed. |
| Playground | All 59 pages at both widths. At each scale, 270 glass comparisons and 246 solid-gallery comparisons matched pixel for pixel. The four runs wrote 800 PNGs. |
| [Control geometry](#control-geometry) | First and last items, pressed and dragged shapes, progress caps, disclosure rows and all 96 swatches passed in both layouts. |
| Rendering and timers | 660 additional matched scenes. Reduced motion caused zero idle renders during the 350 ms observation. Long press, release and cancellation passed. |
| Application captures | Files 11, Receipt Scanner 9, Ranked bars 2, Quick start 1, Workspace 9, Settings 5 and Planner 11. |
| Portable ZIP | All five extracted programs opened on an isolated desktop, responded to a window message and exited normally. |

The [frame cost guide](performance.md) separates performance measurements from intentional changes to shape and color. Same-frame comparisons use two render paths on the same build. They do not measure foreground display latency.

## Windows run for 0.2.0

| Check | Observed result |
| --- | --- |
| Tests | 89 default, 90 all features and 88 with no default features. Each suite includes the gallery index and file browser checks. |
| Formatting and strict Clippy | Passed in the source tree, Clippy checked all three configurations |
| Native Playground | 192 captures in the full run at 1280 × 800 and 880 × 640. The solid gallery produced 176 separate captures. |
| Materials | In a debug run, joining the glass group changed 240 channel samples in the gap. The scroll edge changed 10,963 samples behind the accessory. Both probes remained unchanged in solid mode. |
| Embedded HTML | Three chapters loaded in the native WebView2 control. The tested child was hidden, shown again and released. |
| Native Files | 11 frames across 1060 × 720 and 720 × 500 |
| Other applications | 9 Receipt Scanner captures, 2 Ranked bars captures and a Quick start preview. Five portable programs opened, responded and shut down after extraction. |
| Matched grid frames | Refraction changed 23,753 pixels, blur 22,809, highlights 37,284 and dispersion 2,177. At least one RGB channel changed by three or more levels. |
| Drag release | The default lens crossed its target by 71 logical pixels after the scripted pull and returned within one pixel of its origin |
| Keyboard | Tab enters the graph from the page, arrows move between nodes, Tab leaves, Shift+Tab returns and Escape restores page focus |
| Shader compatibility | The build accepted the current quad shader and rejected an older 0.3.0 shader without `glass_optics`. Packaging checks every executable for that optical buffer. |
| Independent consumer | A generated sibling Cargo app compiled with a single patched renderer and rendered its preview |

The captures establish visual output, movement under controlled timing and interaction outcomes. For perceived smoothness, inspect the visible application on the target monitor. The checks leave the physical clipboard and OS file picker alone. They do not cover every graphics driver, monitor scaling combination, system accessibility setting or device-loss path.

## Package the portable build

Use Python 3.11 or later and the Windows x64 MSVC toolchain described in the [README](../README.md#run-the-playground). Keep the Rust documentation component installed for `COPYRIGHT-library.html`. Use the standard Cargo registry cache so the archive for `option-ext` can be included and checked against the lock file.

```powershell
rustup component add rust-docs
python -B scripts/package.py
Get-FileHash .\dist\*.zip -Algorithm SHA256
Get-Content .\dist\*.sha256
```

The [packager](../scripts/package.py) builds five executables without the capture feature, remaps local source paths, verifies the PE architecture and subsystem, and creates a ZIP and checksum in `dist`. It includes a dependency inventory, notices and the [Taffy license from the pinned crate's source commit](https://github.com/DioxusLabs/taffy/blob/d0ab9cf7344d702d2d24774d31e5237bde989c14/LICENSE). The files have no Authenticode signature. Compute a fresh checksum for each build. Timestamps and toolchain changes can affect the archive bytes.

The bundle includes the [WebView2 terms](licenses/webview2-LICENSE.txt), [SDK notices](licenses/webview2-NOTICE.txt) and [Rust bindings license](licenses/webview2-rs-MIT.txt). The static loader is from [Microsoft.Web.WebView2 1.0.3800.47](https://www.nuget.org/packages/Microsoft.Web.WebView2/1.0.3800.47). The runtime is installed separately.

Before publishing, extract to a fresh folder and open `glass-playground.exe`, `files.exe`, `quick_start.exe`, `receipt_scanner.exe` and `ranked_bars.exe` there. Check the Glass Playground, Files, Backdrop, Receipt Scanner and Observations windows and close each one normally. Repeat with the uploaded archive and compare its checksum.

## Renderer regression probes

Follow the [frame cost guide](performance.md) for same-scene RGBA comparison, CPU and readback timing, allocation and draw budgets and real timer checks. `GLASS_CHECK_BACKDROP=1` adds a second draw for each capture and invalidates display timing comparisons.

`--verify` opens two additional hidden D3D11 windows with 6:1 test strips. It samples a 135° ramp at three positions and checks coincident and reversed stops on both sides of the transition. It draws both surfaces, closes the second and samples the surviving surface again. This catches state left unbound on a shared context. The test does not measure driver memory usage or simulate device loss. See the [upstream fixes](../vendor/gpui_renderer_d3d11/README.md#upstream-fixes-on-the-030-abi).
