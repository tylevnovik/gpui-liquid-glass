# Build one verifiable interaction

[简体中文](agent.zh-CN.md) · [Control index](uikit.md) · [Design](design.md) · [Frame costs](performance.md)

Start in a source checkout on Windows x64 with stable Rust MSVC, Visual Studio C++ build tools and a Windows SDK with FXC. Only the optional finder needs Python 3. It uses the standard library and works offline.

## Choose by the hardest interaction

Write down the action, what changes and what must survive a cancellation or failure. Pick the starter that implements that rule. Check the remaining requirements against the code and test a missing behavior first.

| Task | Start with | First edit | Keep working |
| --- | --- | --- | --- |
| Scheduling, totals across filters, conflict decisions | [planner](../examples/planner/main.rs) | [Typed sessions](../examples/planner/content.rs) | Preview every conflict, keep the plan until confirmed |
| Search, list, detail and favorites | [workspace](../examples/workspace/main.rs) | [content.rs](../examples/workspace/content.rs) | Stable selection when results change, a way back on narrow screens |
| Live preview, apply, discard and cancel | [settings](../examples/settings/main.rs) | [model.rs](../examples/settings/model.rs) | A separate draft, one commit and a safe way to cancel |
| Single-window experiment | [quick](../examples/quick_start.rs) | Generated `src/main.rs` | Preview and applied values, add a replay for new behavior |
| One control in an existing app | [Find a function](../scripts/find-ui.py) | Existing state owner | Current host, theme, input and navigation |

```powershell
# Use a fresh directory on the same drive as the library
./scripts/new-app.ps1 ../agenda -Template planner -Name agenda
Set-Location ../agenda
cargo run
./check.ps1 -Native
# After implementing the task, adding tests and filling acceptance.json
cargo fmt
./check.ps1 -Delivery
```

Substitute any template from the table. Omitting the parameter keeps the original `quick` starter. Keep the generated Cargo.lock with the application. Follow the [tested example](acceptance.md) for the test and JSON. For existing workspaces see [integration](integration.md), especially the top-level renderer patch.

Add `-Chinese` to generate Chinese controls, including the empty state and dismissal labels. The planner already uses Chinese. Translate your own records and messages separately. The reader and editor keep their labels in `src/words.rs`. Quick keeps its labels in `src/main.rs`.

The planner, reader and editor follow Windows animation preferences. Use `cargo run --release -- --full-motion` for a single preview of the springs. System preferences stay unchanged.

### Plan a schedule

![Choose a workshop, see its time and venue, and keep the full plan total in view](media/planner.png)

1. Set product labels, two days and typed intervals in [content.rs](../examples/planner/content.rs). Use `at(9, 30)` and a different stable key per occurrence. Keep at least one event per day for the replay. This example stores the plan only in memory.
2. [The model](../examples/planner/model.rs) keeps every session, selected IDs and visible rows separate. Totals and conflicts use the full selection. Touching intervals fit. On overlap, `toggle` returns a proposal. [The host](../examples/planner/main.rs) lists every affected row. Only confirmation calls `accept`, which rechecks the proposal before committing it.
3. In [the UI](../examples/planner/view.rs) try Ctrl+1, 2 or 3 to switch scope, Ctrl+F to search, arrows to select, Enter to read, Page Up or Page Down to scroll and Ctrl+Enter to toggle. Use left or right and Enter to answer a dialog, Escape to cancel or go back.
4. [The replay](../examples/planner/replay.rs) uses three consecutive first-day slots. The middle overlaps both compatible neighbors. Save both neighbors and a second-day entry, filter to the middle slot, cancel twice and confirm once. With no such triple the replay prints a skip. Supply a fixture or write a new decision test before claiming coverage.

### Browse and read

![Search, filters, virtual rows and a reading pane](media/workspace.png)

1. Edit [content.rs](../examples/workspace/content.rs). For Chinese controls set `CHINESE` to true. Adapt [words.rs](../examples/workspace/words.rs) for search, actions, counts, empty states, errors and accessible names. Give each record a permanent key. Keep two or more synthetic rows for the traversal replay. Unit tests cover zero and one. Favorites are in memory for the session.
2. Change [data rules](../examples/workspace/model.rs) before [presentation](../examples/workspace/view.rs). The [view](../examples/workspace/main.rs) retains input, selection, scroll handles and the background receiver. Keep retry on failure and the filter reset when there are no matches. For large data sets, page or search in the background. Virtualizing the rows only bounds drawing work.
3. Extend [the replay](../examples/workspace/replay.rs). Try Ctrl+F, arrows, Home, End, Enter and Escape. Open the last row in a narrow window and go back. Check that selection stays visible. Try a long title, Unicode text, duplicate titles with different keys and a failed load.

### Edit a draft

![A live cover and size preview before applying the session settings](media/settings.png)

1. In [the model](../examples/settings/model.rs), separate the draft from the last applied value. Controls update the draft. This example applies to the current session. For persistent changes, retain the submitted snapshot and mark it applied only after a successful write. On failure preserve edits and offer retry.
2. The [view](../examples/settings/view.rs) disables redundant actions. Route clicks and shortcuts to the same [commands](../examples/settings/main.rs). The active dialog owns keyboard input. Restore focus on dismissal and discard back to the last commit.
3. Test the disabled action, slider, Ctrl+S, Escape, confirmation and cancellation in [the replay](../examples/settings/replay.rs). Check state after every important action. In particular, pressing Ctrl+S behind a dialog must leave both values alone.

## Find just enough code

Run in the library root. The generated AGENTS.md includes the path from the new app.

```powershell
python -B scripts/find-ui.py "table sort"
python -B scripts/find-ui.py DataTable --code
python -B scripts/find-ui.py "确认框" --limit 1 --json
python -B scripts/find-ui.py Tabs::icon_labels
```

The default is three hits. Open the function at `source` and `line` or use `--code` to see the first Gallery method. Read `api`, `rule` and `try` before adapting it. Follow `example` for a complete app. When present, `flow` identifies its template, handler and replay line. Try `确认替换` to jump to the pending decision in the planner. In the source-built Playground, press Ctrl+F in Components to look up English, UIKit and Chinese keywords. Both the Gallery method and Copy Rust expect host state and callbacks.

## Keep these constraints

- Use `Palette::get(cx)`. Put dense content on quiet opaque panels and reserve glass for navigation, selection and temporary layers. Start from `surfaces::metrics` with a 20 logical pixel gutter, 12 between groups, 32 for common controls and 42 for a toolbar.
- Give each region a clear primary action. Label icon buttons. Keep the target stationary and move the selection plane. Support keyboard focus, drag cancellation and an alternative to color for state.
- Update the model in handlers. Build visible content in render. Reuse inputs and scroll handles. Select by ID and ignore stale results. Keep IO, index building and scans of large collections out of render.
- Use built-in feedback and springs. Preserve full motion, reduced motion and solid rendering. Request another frame only while something changes.

### Before importing or adapting a control

Read the [shared shape rules](design.md#one-set-of-rules-for-every-control). Use one floating layer for navigation and a quiet shared background for content. Set the host corners before `with_feedback`, then add the label. Use `confined()` on joined cells and `inset(px(4.))` to leave a gap before a separator. Keep hover and focus strokes out of layout. Test both ends of each group and the longest displayed value in [native replay](verification.md#control-geometry).

## When a check fails

| Symptom | What to check | How to verify the repair |
| --- | --- | --- |
| Missing renderer patch or accidental capture | Inspect the workspace root and run `cargo tree -e features -i gpui_renderer_d3d11`. Use the [same checkout](integration.md) for both paths. | `./check.ps1` should find one local renderer with `liquid-glass`. Enable capture only for the replay. |
| `Missing control` or a click does nothing | Compare the ID and index in the view and replay. Wait for the load, reveal the virtual row, dismiss any overlay and draw again. | Use [checked_click](../src/capture.rs), then assert which record or draft changed. Advancing the animation clock cannot finish IO. |
| A control is too small or outside the window | Inspect the compact frame. Give the text room to shrink or wrap. Move secondary actions into a menu if needed. | Retest with the longest label. Keep the hit-size checks and confirm that Tab and Enter reach the action. |
| A dialog accepts a command meant for the page | Route the key to the modal first. Restore focus when it closes. | Assert that Ctrl+S leaves both values alone and Escape preserves the draft in [the editor replay](../examples/settings/replay.rs). |

## Ready-to-use brief

> Build a Chinese report reader. Save just one of two reports with the same title. Change the search term, clear it and show that the same ID is still saved. Remove the last saved entry and recover the full list. Reach the last report by keyboard, read its long title at a width of 420 and return. Add state tests, adapt the records and labels and extend the native replay. Record each test and frame in acceptance.json. Run cargo fmt and ./check.ps1 -Delivery. Inspect both sizes. Report the changes, checks, gaps and capture directory.

`./check.ps1` checks the renderer, default features, formatting, compilation, tests and Clippy. `-Native` exercises the starter. Quick captures two sizes. `-Delivery` matches the declared cases to passing tests and fresh images and writes `evidence.json`. Follow the [tested example](acceptance.md) and check the brief for omissions. Inspect contrast, focus, occlusion and long text visually. Judge responsiveness in a foreground window.
