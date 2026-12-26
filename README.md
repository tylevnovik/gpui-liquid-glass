# <img src="assets/gpui-liquid-glass.svg" width="34" height="34" alt=""> GPUI Liquid Glass

**An Apple Liquid Glass–inspired design system for native Windows applications, built with Rust and GPUI.**

[简体中文](README.zh-CN.md) · [Windows x64 · v0.3.1](https://github.com/tylevnovik/gpui-liquid-glass/releases/download/v0.3.1/gpui-liquid-glass-v0.3.1-windows-x86_64.zip) · [Run the Playground](#run-the-playground) · [Build an app](docs/integration.md) · [59 interactive examples](docs/uikit.md) · [Agent guide](docs/agent.md) · [Frame costs](docs/performance.md)

<a href="https://github.com/tylevnovik/gpui-liquid-glass/releases/download/v0.3.0/GPUI-Liquid-Glass-EN-1080p60.mp4">
  <picture>
    <source media="(prefers-reduced-motion: no-preference)" srcset="docs/media/film-en.webp">
    <img alt="Download Light you can feel. Two glass rings introduce a refracting lens, merging buttons and a floating tab bar." src="docs/media/film-en-still.webp" width="100%">
  </picture>
</a>

**Light you can feel.** Download the 48-second film with sound in [1080p](https://github.com/tylevnovik/gpui-liquid-glass/releases/download/v0.3.0/GPUI-Liquid-Glass-EN-1080p60.mp4) or [4K](https://github.com/tylevnovik/gpui-liquid-glass/releases/download/v0.3.0/GPUI-Liquid-Glass-EN-4K60.mp4) · [20-second vertical cut](https://github.com/tylevnovik/gpui-liquid-glass/releases/download/v0.3.0/GPUI-Liquid-Glass-EN-9x16.mp4) · [Brand assets](https://github.com/tylevnovik/gpui-liquid-glass/releases/download/v0.3.0/GPUI-Liquid-Glass-Brand.zip) · [Full media kit](https://github.com/tylevnovik/gpui-liquid-glass/releases/download/v0.3.0/GPUI-Liquid-Glass-Film.zip)

Drag the lens across a letter. Switch to the grid, turn refraction down to zero, then bring it back. The same-window Direct3D 11 renderer samples the pixels that have already been drawn. The type under the lens bends. Labels painted above it stay sharp.

This is an independent implementation for Windows. It uses its own shaders and spring settings. It has no affiliation with Apple.

## Run the Playground

**Portable build · v0.3.1** · [Download the ZIP](https://github.com/tylevnovik/gpui-liquid-glass/releases/download/v0.3.1/gpui-liquid-glass-v0.3.1-windows-x86_64.zip) and compare its [SHA-256](https://github.com/tylevnovik/gpui-liquid-glass/releases/download/v0.3.1/gpui-liquid-glass-v0.3.1-windows-x86_64.zip.sha256). Extract the folder and open `glass-playground.exe`. The same folder contains `files.exe`, `receipt_scanner.exe`, `ranked_bars.exe` and `quick_start.exe`. The portable executables are unsigned. No Rust installation or account is required.

**From source** · Use Windows x64, Rust stable for MSVC, Visual Studio C++ Build Tools and a Windows SDK with `fxc.exe`. Run these commands from PowerShell.

```powershell
git clone https://github.com/tylevnovik/gpui-liquid-glass.git
cd gpui-liquid-glass
cargo run --locked --release
```

- **Lens** lets you drag a circle, tile or capsule over four backgrounds. Press and reverse direction to see the surface deform. Release to let it settle.
- **Inspector** changes refraction, blur radius, highlights, dispersion, stiffness and damping in real time. **Copy Rust** exports the six values as an application-ready `Tuning` expression.
- **Controls** lets you try the anchored picker, compare four presets, save a new one for the session, change appearance and switch to solid surfaces.
- **Components** has [59 interactive pages](docs/uikit.md). Press **Ctrl+F** to search by name, UIKit class or topic. Press Enter to open a match. Each page has a reset button and **Copy Rust** for a short usage example.

### Try the controls

[30-second native demo](docs/media/playground.mp4) · [Lens animation](docs/media/lens.webp) · [Still image](docs/media/playground.png) · [How it was recorded](docs/verification.md#reproduce-the-readme-film)

![A movable glass inspector changes a landscape’s rating without covering the scene selector](docs/media/inspector.png)

[Watch the component demo](docs/media/components.mp4) · [Color spectrum](docs/media/spectrum.png) · [Glass groups](docs/media/joined.png) · [Annotated metrics](docs/media/p99.png) · [Grouped bars](docs/media/components.png)

| Search for | Try this |
| --- | --- |
| `UIGlassContainerEffect` | Drag **Button gap** until three lenses join. Click the heart, then change scenes. |
| `UIColorWell` | Open **Spectrum**, drag to mix a gradient, then drop a color on the other well. |
| `P99` | Choose P50 in the annotated menu. The label returns to the button and the chart keeps its place. |
| `UISheetPresentationController` | Drag the sheet to its second stop. Compare **Done** with Escape. |
| `Data table` | Expand a row, sort the table and change column groups. The open row stays with its record. |
| `Graph view` | Follow a connection with the pointer or use Tab, arrows and Enter. |

The [UIKit cross-reference](docs/uikit.md) pairs controls with runnable Rust code and lists platform differences. [Workbench components](docs/gallery.md) cover data views, pagination and application layout. **Web view** can use the installed Windows WebView2 Runtime for trusted offline pages. A native reader is included. Applications that skip HTML can disable the `webview` feature.

The app respects Windows animation and transparency settings by default. If the lens snaps into place, turn on **Animate** to try the springs. High contrast or disabled transparency can select solid controls.

## Build something with it

Choose a source example by the hardest interaction. The [schedule](examples/planner/main.rs) handles conflicting selections and totals across filters. The [reader](examples/workspace/main.rs) supports independent favorites and a compact back path. The [editor](examples/settings/main.rs) separates live drafts from applied values. All three include state tests and native replays. See the [task guide](docs/agent.md) and [tested acceptance example](docs/acceptance.md). The v0.3.1 source checkout contains all four templates and the generator.

![A two-day program with an independent selection total and a session detail](docs/media/planner.png)

```powershell
# A single view with preview and commit
cargo run --locked --example quick_start

# A read-only browser starting in this repository
cargo run --locked --example files -- .

# A compact window with drag and drop, paste and simulated progress
cargo run --release --locked --example receipt_scanner

# Count bars with click and keyboard selection
cargo run --locked --example ranked_bars

# Find one compiled example, then try a complete flow
python -B scripts/find-ui.py "table sort" --code
cargo run --locked --example workspace
cargo run --locked --example settings
cargo run --locked --example planner

# A separate project. Choose planner, workspace, settings or quick (default).
./scripts/new-app.ps1 ../my-glass-app -Name my-glass-app -Template planner
cargo run --manifest-path ../my-glass-app/Cargo.toml
../my-glass-app/check.ps1 -Native
```

For an existing project, follow [the integration guide](docs/integration.md). The **consumer workspace root** must select the included `gpui_renderer_d3d11` patch. The generator takes care of both Cargo entries.

### What fresh agents built

A low-effort agent turned a reader into a festival guide with working search and compact navigation. It missed scheduling conflicts, date switching and minutes. Read the [scored study in Chinese](docs/blind-study.zh-CN.md) and the [English summary](docs/agent-review.md). The generator now distinguishes the starter smoke test from `./check.ps1 -Delivery`, which checks declared application tests and fresh frames.

A coding agent with no previous conversation received the library, a quick example and guides, then built [Files](examples/files/README.md) without changing the library. It supports real directory navigation, six sort orders, live search, list and grid views, keyboard navigation and bounded text previews. [Read the test notes](docs/agent-review.md) or [run the replay](examples/files/replay.rs).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/files-dark.png">
  <img alt="Files browsing a synthetic Field journal directory, with a sidebar, a virtualized file view and a details pane" src="docs/media/files-light.png" width="100%">
</picture>

[Light grid](docs/media/files-light.png) · [Dark list](docs/media/files-dark.png) · [Smallest example](examples/quick_start.rs)

### A compact drop target

[Receipt Scanner](examples/receipt_scanner/README.md) combines a custom title bar, equal-width icon tabs and a file drop zone in a window that fits at 440 × 488. Choose **Try sample** to see progress, cancel and retry. The example runs offline with simulated results and never opens the camera or reads a selected file.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/receipt-dark.png">
  <img alt="Receipt Scanner with Photo, Camera and Manual tabs on a glass panel over an illustrated bay" src="docs/media/receipt-light.png" width="100%">
</picture>

[Day](docs/media/receipt-light.png) · [Night](docs/media/receipt-dark.png) · [Native replay](examples/receipt_scanner/replay.rs) · [Artwork license](examples/receipt_scanner/assets/LICENSE)

### A report in a small card

[Ranked bars](examples/ranked_bars.rs) shows how to keep counts aligned when labels are long. Pick a row with a click or Tab and Enter. The example includes a group with zero observations.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/ranked-dark.png">
  <img alt="A ranking of observation counts with aligned values and a group with no records" src="docs/media/ranked.png" width="680">
</picture>

## Explore the implementation

| Area | Start here |
| --- | --- |
| Rendering | [Renderer patch](vendor/gpui_renderer_d3d11/README.md) · [Surface shaders](vendor/gpui_renderer_d3d11/src/glass.hlsl) · [Free lens](vendor/gpui_renderer_d3d11/src/loupe.hlsl) |
| Motion | [Deformable selection](src/motion/liquid.rs) · [Menu springs](src/motion/menu.rs) · [Tuning notes and failed experiments](docs/tuning.md) |
| Controls | [UIKit cross-reference](docs/uikit.md) · [Public types](src/controls.rs) · [Gallery source](playground/gallery/) |
| Components | [Recipes](docs/components.md) · [Buttons and palette](src/components.rs) · [Rails and switches](src/tabs.rs) · [Picker](src/components/picker.rs) |
| Application components | [Interactive gallery](docs/gallery.md) · [Tables](src/table.rs) · [Pagination](src/pagination.rs) · [Charts](src/chart.rs) · [Graph view](src/graph.rs) · [Shell](src/shell.rs) |
| Design | [Spacing, materials and motion](docs/design.md) · [Appearance](src/appearance.rs) · [Session presets](playground/presets.rs) |
| Development | [AGENTS.md](AGENTS.md) · [Native checks and recording](docs/verification.md) · [Integration](docs/integration.md) |

The optical path is Windows D3D11 only. GPUI Kit is pinned to 1.1.0 and the renderer to 0.3.0. The API is evolving. Use this source checkout and its lock file. The optional `capture` feature enables application-window readback for tests and documentation. The normal renderer keeps backdrop copies on the GPU.

## License

[Apache-2.0](LICENSE). Includes a modified [GPUI renderer](vendor/gpui_renderer_d3d11/LICENSE-APACHE). Icons are supplied by GPUI Kit Assets. See [NOTICE](NOTICE) and the [Lucide and Feather notices](docs/LICENSE-LUCIDE).
