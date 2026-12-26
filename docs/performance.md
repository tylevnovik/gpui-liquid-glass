# Frame cost and visual equivalence

[中文开发指南](agent.zh-CN.md) · [Native verification](verification.md) · [Renderer bounds](../vendor/gpui_renderer_d3d11/README.md) · [Raw samples](measurements/2026-12-26-frame-cost.csv)

## Reading the v0.3.0 measurements

There were two rounds on 2026-12-26. The first isolated rendering, graph and animation costs against v0.2.0. The [second round](#control-geometry-and-interaction) compared that optimized build with the subsequent control changes. The release includes both. For the final gallery's per-frame checks, see the [native verification](verification.md#control-geometry).

## Renderer, graph and motion

The largest repeatable CPU savings came from reusing a graph layout and skipping integration for springs at rest. In a separate 212-frame Playground comparison the renderer issued **800 instead of 1,841 quad draws** and copied **664,264,252 instead of 681,424,924 backdrop bytes**. The reductions were 56.5% and 2.5%. All 212 pairs matched byte for byte. The solid gallery matched in 188 pairs with 631 quad draws and zero backdrop bytes on each side.

### Eight paired runs

Windows x64, two Xeon Silver 4210R CPUs, GeForce RTX 3090, Rust 1.100.1 MSVC, release profile with capture enabled. A 1060 × 720 logical window at 175% produced 1855 × 1260 physical pixels. The baseline used `1ba8f3f294777a40801f39781bfc352cf14324d2` with the workload and counters added before optimization. The second executable included the new library and renderer. We alternated which executable ran first in each pair. Both used the same fixture, full motion, maximum optical settings and a synthetic 60 Hz library clock. The same-scene comparison switch was off for timings.

Each case warms up for 10 frames and samples 100. Values below are medians across the eight per-process percentiles, in microseconds. The [96 CSV rows](measurements/2026-12-26-frame-cost.csv) include readback p95 and the final frame's counts.

| Workload | Build p50 before → after | Build p95 before → after | Image pass p50 before → after |
| --- | ---: | ---: | ---: |
| Procedural grid | 146.5 → 145 | 183.5 → 178 | 6,592 → 6,586 |
| 48 separated controls | 390 → 387 | 437.5 → 438 | 7,470 → 7,008.5 |
| Eight overlapping layers | 176.5 → 169 | 223 → 216 | 7,755.5 → 7,486 |
| 256 resting spring pairs | 336 → 165 | 383 → 216 | 7,685 → 7,655.5 |
| 80 nodes, changing selection | 5,252 → 4,103.5 | 5,883.5 → 4,582 | 8,528.5 → 8,466.5 |
| Same graph, width changing every frame | 5,576.5 → 5,240.5 | 6,372 → 5,834 | 10,169.5 → 10,132.5 |

Each of the last three cases had a lower build p50 in all eight pairs. The reductions were 50.9%, 21.9% and 6.0%. Treat the small build differences in the first three cases as inconclusive. The separated controls had a 0.5 µs higher build p95 and a 6.2% lower median image pass. All 6 final images from the first pair and all 6 from the last pair matched the baseline exactly.

Build time covers `Window::draw` and arena cleanup after requesting a refresh. The image pass includes GPU work, synchronization and readback through `render_to_image`. A hidden window exercises a different path from foreground presentation. These numbers cannot establish display FPS, dedicated GPU time, system power consumption or perceived latency.

### What changes in an actual frame

| Case at 175% | Before | After |
| --- | ---: | ---: |
| First grid-only page, backdrop allocation | 9,349,200 B | 0 B |
| Separated controls, copies | 48 | 48 |
| Separated controls, bytes copied | 6,690,816 | 5,358,720 |
| Separated controls, quad draws | 97 | 8 |
| Overlapping layers, copies | 8 | 8 |
| Overlapping layers, bytes copied | 8,602,764 | 8,424,036 |
| Overlapping layers, quad draws | 9 | 8 |

The byte counters measure logical BGRA8 rectangles. They exclude driver padding. Quad draws exclude path, sprite, shadow and opaque prepass draws. The first sampling control allocates the texture. Later pages can reuse it until resize or teardown, including the graph pages in the CSV. A separate 100% run avoided 3,052,800 B on the first page and reduced the 48-control copy from 3,144,192 to 2,319,312 B. Do not mix timings across display scales.

### Conditions for preserving the result

- [D3D11](../vendor/gpui_renderer_d3d11/src/directx_renderer.rs) keeps painter order. Each lens still receives its own copy. A shared draw is safe only if all pending writes miss the entire next read region. Masking, fractional edges and maximum optical reach count. See [the exact per-material margins](../vendor/gpui_renderer_d3d11/README.md#sampling-limits). The shader programs and optical multipliers are unchanged.
- [GraphView](../src/graph.rs) retains a single layout keyed by exact size, node count and normalized ordered weighted edges. Selection, text and actions remain live. A resize triggers layout. More than 6,400 parallel or other links bypass retention. The cold layout skips impossible collisions and stops after a collision-free pass.
- [Springs](../src/motion/liquid.rs) keep their last sample time, pressed impulses and coalesced release point. All moving paths retain the same tuning. [ActivityIndicator](../src/controls/indicators.rs) schedules its next distinct spoke. [LargeContentViewer](../src/controls/viewer.rs) uses a cancellable deadline. Continuous effects still animate continuously.

The 175% baseline and updated optical checks both reported 71.71 logical pixels of overshoot. Varying refraction, blur, highlights and dispersion changed 73,218, 46,833, 113,875 and 7,529 pixels respectively. At 100% both reported 71.00 logical pixels. At 175%, a 146 logical pixel drag spans 255.5 device pixels. The original inspector check required exact equality and failed on both builds. The [replay](../playground/gallery/replay/controls/presentation.rs) now checks landing within half a physical pixel plus floating-point slack, and exact positions after cancellation and Home.

## Control geometry and interaction

The second comparison used separate build directories for the two revisions on the same machine at 175% scale. The [interaction samples](measurements/2026-12-26-controls.csv) cover eight pairs in alternating order. Each process warmed up for 96 events, then timed 288 events including dispatch and CPU frame construction. A separate image pass every 24 events recorded copies and draws for 12 sampled frames. Each cell below gives the median of eight runs. The wide and compact windows were 1280 × 800 and 880 × 640 logical pixels.

| Gesture | Wide p50, µs | Compact p50, µs |
| --- | ---: | ---: |
| Drag between the first and last segment | 1,817 → 1,815 | 1,850 → 1,847 |
| Drag between the first and last tab | 1,735.5 → 1,733 | 1,745.5 → 1,746.5 |
| Sweep all 96 color cells, alternating direction by row | 2,797.5 → 2,497.5 | 2,826.5 → 2,532 |

On the picker, p50 fell by 10.7% and 10.4%. The compact segment drag had a 43 µs increase in p95. Across all six interactions, sampled backdrop copies grew by 1.3–2.1% in bytes with the new geometry. Quad draw counts stayed at 51 for each drag and 72 for the color grid over the 12 samples.

In a [new run of the six workloads](measurements/2026-12-26-geometry.csv), copy counts, copied bytes, texture sizes and quad draw counts stayed the same. The first and last rounds gave identical images within each revision. Across revisions the grid, springs and both graph images matched. The strips and layers changed by 18,096 and 304 pixels respectively. Every change fell inside the rounded scroll-edge corners and their antialiasing margins.

## Reproduce

Use an interactive Windows session with D3D11 and transparency enabled. Run from a source checkout. Choose fresh directories.

```powershell
# Time a single build. Repeat on the same screen and alternate build order.
cargo run --locked --release --features capture --example frame_cost -- captures/frame-cost
cargo run --locked --release --features capture --example frame_cost -- --timers

# Compare pixels separately. Preserve any existing process setting.
$previous = $env:GLASS_CHECK_BACKDROP
try {
    $env:GLASS_CHECK_BACKDROP = '1'
    cargo run --locked --release --features capture --example frame_cost
    cargo run --locked --release --features capture -- --verify captures/full
    $solid = $env:GLASS_SOLID
    try {
        $env:GLASS_SOLID = '1'
        cargo run --locked --release --features capture -- --gallery captures/solid
    } finally { $env:GLASS_SOLID = $solid }
} finally { $env:GLASS_CHECK_BACKDROP = $previous }
```

[frame_cost](../examples/frame_cost.rs) checks allocation, copy counts and draw budgets, independent of machine speed. Its six cases also passed 660 same-frame comparisons. [The timer probe](../examples/frame_cost/timers.rs) delivers vsync callbacks in a hidden host and draws on view notifications. Two spinners together gave about eight redraws per second, then zero during a 350 ms idle interval with reduced motion. A stationary long press caused one extra render. Cancellation left the action count unchanged.

[The comparator](../vendor/gpui_renderer_d3d11/src/glass/profile.rs) uses the same scene, pointer and GPUI animation samples for both passes. The reference draws each sampling lens separately with the previous broad margin. A mismatch reports the first differing pixel. This isolates batching and copy bounds. It cannot detect an error shared by both paths. Use the independent baseline images and optical and interaction checks as well. Capturing the entire Playground in two separate processes can differ even on an unchanged build because GPUI has its own timing for hover and scroll feedback. No counters or pixel readback are needed in the normal release configuration.
