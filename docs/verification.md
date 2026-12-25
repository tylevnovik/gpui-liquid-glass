# Verification

These checks target Windows x64. A desktop session with D3D11 and transparency enabled is required for optical checks. Unit tests and Clippy can run without a visible application window.

## Build and test

```powershell
cargo fmt --all -- --check
cargo test --locked --all-targets
cargo test --locked --all-targets --all-features
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo doc --locked --all-features --no-deps
cargo build --release --locked --bins --examples
```

## Native checks

Start in the repository root. Use fresh output folders. The file browser check refuses an existing destination, then creates its own synthetic directory inside the new destination.

```powershell
cargo run --release --locked --features capture -- --verify captures/playground
cargo run --release --locked --features capture --example files -- --verify captures/files
cargo run --release --locked --features capture --example receipt_scanner -- --verify captures/receipt
```

The [Playground checks](../playground/check/assertions.rs) dispatch GPUI pointer events to measured targets and check state and geometry. They cover grabbing, dragging and releasing a lens, switching shapes, crossing the resting point, cancelling a slider, keyboard movement, menu selection, dialog cancellation and confirmation, dark and light themes, solid fallback, reduced motion and a compact viewport. The shader check varies one parameter at a time and counts pixels that change inside the lens on a fixed grid. The result varies by display scale and GPU.

The [component replay](../playground/gallery/replay.rs) is included in `--verify`. To iterate just on those pages, run `cargo run --release --locked --features capture -- --gallery captures/gallery`. It measures all 12 sidebar destinations at two sizes. It clicks a heat cell and a graph node, follows focus with the keyboard, expands a table row across sorting and column changes, tests drag preview, sends a wheel event to the detail pane, and checks repeated commands, recovery and sidebar collapse. Separate input transactions exercise composition-aware submission, including full-width page digits and rejection of out-of-range input. The test leaves the system clipboard alone.

The [Files replay](../examples/files/replay.rs) waits for real background work, checks selection and filtering, switches layouts, visits an empty directory and exercises the missing-folder error. It writes only test material in its output folder. The application itself reads local files and never invokes an external viewer.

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

## Reproduce the README film

Install an FFmpeg build containing libx264 and libwebp_anim. Use a fresh directory with space for the intermediate PNGs. The command retains the frames for inspection.

```powershell
./scripts/record.ps1 -Output ./captures/film
```

For a separate FFmpeg executable, supply `-Encoder 'path\to\ffmpeg.exe'`. The [driver](../playground/check/film.rs) steps the library animation clock by 1/60 second, draws the same controls, and adds a contact marker inside the application. It renders 1,801 frames over 30.02 seconds. The opening 180 frames make a three-second loop. The encoder creates a silent H.264 video, an animated WebP and a PNG poster.

## Windows run for 0.2.0

| Check | Observed result |
| --- | --- |
| Default and capture-enabled suites | 45 and 46 passing tests respectively, including five file browser tests |
| Formatting and strict Clippy | Passed in the final source tree, Clippy checked both feature sets |
| Native Playground | 51 reference frames at 1280 × 800 and 880 × 640 |
| Native Files | 11 frames across 1060 × 720 and 720 × 500 |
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

The [packager](../scripts/package.py) builds the three executables without the capture feature, remaps local source paths, verifies the PE architecture and subsystem, and creates a ZIP and checksum in `dist`. It includes a dependency inventory, notices and the [Taffy license from the pinned crate's source commit](https://github.com/DioxusLabs/taffy/blob/d0ab9cf7344d702d2d24774d31e5237bde989c14/LICENSE). The files have no Authenticode signature. Compute a fresh checksum for each build. Timestamps and toolchain changes can affect the archive bytes.

Before publishing, extract to a fresh folder and open `glass-playground.exe`, `files.exe` and `quick_start.exe` there. Check the Glass Playground, Files and Backdrop windows and close each one normally. Repeat with the uploaded archive and compare its checksum.

## Renderer regression probes

`--verify` opens two additional hidden D3D11 windows with 6:1 test strips. It samples a 135° ramp at three positions and checks coincident and reversed stops on both sides of the transition. It draws both surfaces, closes the second and samples the surviving surface again. This catches state left unbound on a shared context. The test does not measure driver memory usage or simulate device loss. See the [upstream fixes](../vendor/gpui_renderer_d3d11/README.md#upstream-fixes-on-the-030-abi).
