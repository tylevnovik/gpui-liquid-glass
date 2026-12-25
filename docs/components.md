# Component guide

The public crate is `gpui_liquid_glass`. [Quick start](../examples/quick_start.rs) is the smallest runnable window. The callback owner holds the model and calls `cx.notify()` after a change.

| Need | Entry point | State and behavior |
| --- | --- | --- |
| A host window | `run(title, Settings::default(), make)` | Installs GPUI Kit, embedded icons, a Root and appearance. |
| Appearance | `appearance::{set_mode, set_material, set_motion, flip}` | Takes the active window and app. Settings stay in memory. |
| Layout | `components::{row, col, gap, text, bold, icon, tint}` | Text sizes and spacing use logical pixels. Icons use `gpui::assets::IconName`. |
| A command | `button(id, glyph, label, primary, cx)` | Chain `.on_click(cx.listener(...))`. Use `tool(id, glyph, tooltip, selected, cx)` for a named icon button. |
| Sidebar | `surfaces::sidebar(p)` | Add `navigation(id, p, items, select)`. Each item is an icon, static label, selected flag and application value. |
| Top actions | `surfaces::toolbar(p)` | A horizontal glass plane. Keep strings and icons above its material. |
| Search | `surfaces::search_field(p, &input)` | Create an `Entity<InputState>` once. Observe the input entity and compare values before filtering. See the recipe below. |
| Related destinations | `Tabs::labels(id, p, items, waiting, select)` | Items are (label, selected, value). Pass false for synchronous selection. The typed listener receives &value. |
| One of many | `Picker::new(id, caption, choices, select)` | Use `Choice::new(label, selected, value).hint("Details")`. Add `.style(PickerStyle::End)` near the right edge, `.track_scroll(&scroll)` in a scroller and `.top_inset(68.)` to clear a custom header. |
| A toggle | `Switch::new(id, label, on, change)` | The callback receives `&()`. Toggle once and notify. |
| A value | `Slider::new(id, label, fraction, change).width(230.)` | Fractions are 0 to 1. The callback receives `&f32`. Arrow keys adjust the value. Home and End reach the limits. |
| Status | `Notice::default()` | Store on the view. Call `.done`, `.attention`, `.error` or `.progress`. Attach its `.layer(Placement::Bottom, w, cx, access)` at the root. |
| Confirmation | `Dialog::<Action>::default()` | Call `.open(Question::new(title, detail, verb), action, w, cx)`. Optionally set `.cancel_label("取消")` on the question to localize the dismissal button and accessible name. Render `.layer` last. Forward active keys to `.key`, execute a returned action only through `.answer`. |
| Content above a scene | `surfaces::{Scene, panel, lens}` | A scene fills the parent. Add the lens as the first child of a relative box, then put crisp foreground elements on it. |

An application can import these names together.

```rust
use gpui_liquid_glass::{
    gpui::{assets::IconName as Icon, prelude::*, *},
    components::{row, col, gap, bold, text, icon},
    surfaces::{navigation, sidebar, toolbar, panel},
    Choice, Palette, Picker, PickerStyle, Settings, Tabs, button, tool,
};
```

Use `cx.listener(|this, value: &MyValue, window, cx| { ... })` for typed callbacks. An ordinary button's click event is separate from the values sent by a picker or a rail. In an independent Cargo project put the renderer patch in the consuming workspace root. Cargo ignores patches declared only in a dependency.

## Bind search to a virtual list

The [Files example](../examples/files/main.rs) keeps the input entity, current query and scroll handle in the view. The field's own state preserves text selection, IME and undo. Observe the entity and compare actual values. A notification can mean the caret moved. A programmatic clear also needs to refresh the results.

```rust
let query = cx.new(|cx| InputState::new(w, cx).placeholder("Search this folder"));
cx.observe(&query, |this, input, cx| {
    let value = input.read(cx).value();
    if this.data.query != value.as_str() {
        this.data.query = value.to_string();
        this.filter(cx);
    }
}).detach();
```

`filter` updates visible indices and counts, retains the selected path if possible and calls `cx.notify()`. Clear the displayed value with `query.update(cx, |s, cx| s.set_value("", w, cx))`. The observer reconciles typed text, the clear button and application updates.

[The list renderer](../examples/files/view.rs) uses a `UniformListScrollHandle` that survives renders. Compute the row count as `visible.len().div_ceil(columns)`. Ask `uniform_list` to construct the requested range, expanding one row into `columns` cells. Give a cell the stable path as its ID. Draw placeholders in the final row to preserve column widths. On a width change, recalculate the number of columns and reveal the selected index divided by the new column count. Use `ScrollStrategy::Top` for the first row and `Nearest` for keyboard traversal.

For background work, capture the path and sort order by value. Start enumeration on `cx.background_executor()` and retain the receiving `Task` in the view. Replacing the handle drops the previous receiver. Recheck the selection when installing a result if your executor permits jobs to finish out of order. Keep listing and preview tasks separate. See [the filesystem model](../examples/files/model.rs).

## Build a picker that grows from its button

```rust
let order = Picker::new(
    "sort",
    "Sort by",
    [("Name", "A to Z"), ("Date", "Newest first")]
        .map(|(name, hint)| Choice::new(name, self.order == name, name).hint(hint))
        .into_iter()
        .collect(),
    cx.listener(|view, &value: &&'static str, _, cx| {
        view.order = value;
        cx.notify();
    }),
)
.style(PickerStyle::End)
.track_scroll(&self.scroll);
```

Use an invariant ID. Give each option a primary label and an optional short hint. A heading is inert. The selected item supplies the closed button's value. If a custom toolbar is drawn inside the window, use `top_inset` to reserve its height. The ordinary client area starts at zero. The list scrolls internally after twelve visible rows. Hold and scrub to choose on release, or click once and navigate with the keyboard.

![A single anchored surface with descriptions beside preset names](media/menu.png)

## Show ranked counts

Use [the ranked bars example](../examples/ranked_bars.rs) for short, interactive summaries. `components::ranked_bars` takes an ID, a palette, an RGB color, a sequence of `RankedItem::new(key, label, count, action)` and a typed callback. Pass stable string keys unique within the list. The application decides the order. The largest count sets the scale, ties have equal length and a zero has an empty track. Counts remain visible when long labels truncate. Hover for the full caption or use Tab and Enter to activate a row.

```powershell
cargo run --locked --example ranked_bars
$env:RANKED_BARS_VERIFY = Join-Path $env:TEMP ("bars-" + [guid]::NewGuid())
try {
    cargo run --locked --features capture --example ranked_bars
} finally {
    Remove-Item Env:RANKED_BARS_VERIFY
}
```

## Compose feedback

[The inspector](../playground/inspector.rs) writes a Rust snippet on an explicit click, updates its retained `Notice` and calls `cx.notify()`. [Its parent](../playground/main.rs) appends the resulting notice layer after the content. Append an active dialog last and forward its keys. [The presets view](../playground/presets.rs) keeps an action enum separate from the outgoing dialog pixels. Only a returned action can change state.

## Create a movable optical surface

Start with a relative container of measured size. Add `surfaces::elevated_lens(p, rounding, frost, elevation)` as its first child. Place any foreground type afterwards. Rounding and frost are fractions. Elevation is 0–12 logical pixels. Preserve the pointer offset when a drag begins. Feed each axis to a retained `motion::liquid::Liquid`, then use each sampled position and length to paint the container. Keep the resting target separate from the pointer contact.

[The stage](../playground/stage.rs) is the full implementation. [The two-surface light](../src/components/light.rs) is another pattern. Give its backdrop and panel the same smoothed position, then let the panel report its bounds at prepaint. This keeps the diffuse glow outside and the edge reflection on the card.
