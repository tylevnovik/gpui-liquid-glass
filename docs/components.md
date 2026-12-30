# Component guide

The public crate is `gpui_liquid_glass`. [Quick start](../examples/quick_start.rs) is the smallest runnable window. The callback owner holds the model and calls `cx.notify()` after a change.

Start with [a schedule with conflict decisions](../examples/planner/view.rs), [a responsive reader](../examples/workspace/view.rs) or [a preference editor](../examples/settings/view.rs). Run `python -B scripts/find-ui.py "pagination" --code` to read one Gallery method. Search for `Dialog::open` to find the corresponding handler and replay. [Choosing a template](agent.md) · [中文](agent.zh-CN.md).

**Selection across filters.** Store permanent IDs separately from the displayed rows. Compute totals over the entire selection and capture all affected IDs before requesting a decision. [Agenda::toggle](../examples/planner/model.rs) returns a pending change on conflict. [Planner::answer](../examples/planner/main.rs) applies it only after confirmation. [The replay](../examples/planner/replay.rs) verifies that a filter and a cancellation leave hidden selections intact.

**Chinese UI.** Install `cx.set_global(gpui_liquid_glass::components::Labels::chinese())` in a single-language host for the library's common labels. Keep product vocabulary, placeholders, accessible names, plurals and recovery text together as in [the reader](../examples/workspace/words.rs). Review the labels in menus and zero-result states.

Use the [full index](uikit.md) to find a control by UIKit name. The [public exports](../src/controls.rs) and [live examples](../playground/gallery/) cover selection, inputs, navigation, collection views, presentation and materials.

See [the interactive gallery](gallery.md) for pagination, split panes, autocomplete, data tables, metric cards, command menus, timelines, charts, graphs, forms, empty states and native window layout. Every row there links the public type to the client that uses it.

| Need | Entry point | State and behavior |
| --- | --- | --- |
| A host window | `run(title, Settings::default(), make)` | Installs GPUI Kit, embedded icons, a Root and appearance. |
| Custom size or title bar | `run_with_config(title, settings, config, make)` | Pass a [WindowConfig](integration.md#custom-windows) in logical pixels. |
| Appearance | `appearance::{set_mode, set_material, set_motion, flip}` | Takes the active window and app. Settings stay in memory. |
| Layout | `components::{row, col, gap, text, bold, icon, tint}` | Text sizes and spacing use logical pixels. Icons use `gpui::assets::IconName`. |
| A command | `button(id, glyph, label, primary, cx)` | Chain `.on_click(cx.listener(...))`. Use `tool(id, glyph, tooltip, selected, cx)` for a named icon button. |
| Sidebar | `surfaces::sidebar(p)` | Add `navigation(id, p, items, select)`. Each item is an icon, static label, selected flag and application value. |
| Top actions | `surfaces::toolbar(p)` | A horizontal glass plane. Keep strings and icons above its material. |
| Search | `surfaces::search_field(p, &input)` | Create an `Entity<InputState>` once. Observe the input entity and compare values before filtering. See the recipe below. |
| Related destinations | `Tabs::labels(id, p, items, waiting, select)` | Items are (label, selected, value). Pass false for synchronous selection. The typed listener receives &value. |
| Equal-width destinations | `Tabs::icon_labels(id, p, items, waiting, select)` | Items are (IconName, label, selected, value). The rail fills the available width. |
| File input | `drop_zone(id, label, p, accept)` | Add children to the highlighted target. Receive paths on release inside. Pair it with an accessible alternative such as a file picker. |
| One of many | `Picker::new(id, caption, choices, select)` | Use `Choice::new(label, selected, value).hint("Details")`. Add `.style(PickerStyle::End)` near the right edge, `.track_scroll(&scroll)` in a scroller and `.top_inset(68.)` to clear a custom header. |
| A toggle | `Switch::new(id, label, on, change)` | The callback receives `&()`. Toggle once and notify. |
| A value | `Slider::new(id, label, fraction, change).width(230.)` | Fractions are 0 to 1. The callback receives `&f32`. Arrow keys adjust the value. Home and End reach the limits. |
| Status | `Notice::default()` | Store on the view. Call `.done`, `.attention`, `.error` or `.progress`. Attach its `.layer(Placement::Bottom, w, cx, access)` at the root. |
| Confirmation | `Dialog::<Action>::default()` | Call `.open(Question::new(title, detail, verb), action, w, cx)`. By default the button and its accessible name inherit `Labels::cancel`. Override one question with `.cancel_label("Keep editing")`. Render `.layer` last. Forward active keys to `.key`, execute a returned action only through `.answer`. |
| Content above a scene | `surfaces::{Scene, panel, lens}` | A scene fills the parent. Add the lens as the first child of a relative box, then put crisp foreground elements on it. |

An application can import these names together.

```rust
use gpui_liquid_glass::{
    gpui::{assets::IconName as Icon, prelude::*, *},
    components::{row, col, gap, bold, text, icon},
    surfaces::{navigation, sidebar, toolbar, panel},
    Choice, DropContent, Palette, Picker, PickerStyle, Settings, Tabs, button, drop_zone, tool,
};
```

Use `cx.listener(|this, value: &MyValue, window, cx| { ... })` for typed callbacks. An ordinary button's click event is separate from the values sent by a picker or a rail. In an independent Cargo project put the renderer patch in the consuming workspace root. Cargo ignores patches declared only in a dependency.

## Handle a value, a draft and a measurement

A stepper emits a value. Store it on the owning view. For a sheet, edit a draft, copy the draft on Done, and discard it on cancel. This keeps a drag-to-dismiss and a keyboard dismissal consistent. See the [printing example](../playground/gallery/panels.rs).

Use `Sheet::fixed_header` for tabs or validation that must remain reachable while a long form scrolls. Keep this header short enough for the smaller detent. To jump to a field or return to the top, supply a persistent `ScrollHandle` through `Sheet::track_scroll`. This also enables a vertical scrollbar. Each option works on its own. Without either option the whole body scrolls as before.

```rust
Sheet::new("draft", "Edit", self.level, fields, cx.listener(Self::set_level))
    .fixed_header(sections)
    .track_scroll(&self.form_scroll)
    .trailing(done)
```

Reset the handle with `self.form_scroll.set_offset(Default::default())` on a new draft or section change. Pass the same handle to a picker inside the body so scrolling dismisses its menu. A picker in the fixed header stays put.

```rust
Stepper::new("copies", "Copies", self.copies, 1..=99,
    cx.listener(|view, &next, _, cx| {
        view.copies = next;
        cx.notify();
    }))
    .step(1)
    .autorepeat(true)
```

Choose the semantics of a bar before setting its color. Both constructors accept a fraction from 0 to 1. A measured zero is valid. When the denominator is absent, keep the measurement missing.

```rust
let loading = ProgressView::new("download", "Downloading", None);
let coverage = ProgressView::meter("coverage", "Coverage", observed_fraction);
```

The [progress demo](../playground/gallery/basic.rs) animates an operation. The [metric demo](../playground/gallery/selection.rs) toggles a missing observation. Only the operation uses animated indeterminate progress.

## Keep input and scroll state

Create `InputState` and `TextareaState` entities once. Pass them to `text_field`, `text_view` or `credential_fields` on every render. The application owns password masking, submission and persistence. For filtering, `SearchBar` sends text and token actions to the owner. [Text examples](../playground/gallery/editing.rs) · [Editing commands](../playground/gallery/commands.rs) · [Formatting](../playground/gallery/format.rs)

Use one `ScrollHandle` for the reading surface and its attachments. Share it with `ScrollingTabBar`, or track it in the picker to keep a popup near the control. A transient toolbar can draw a scroll edge behind itself. Reserve enough bottom space to bring the last item above the toolbar. [Working example](../playground/gallery/reading.rs)

## Switch input sources and accept files

For one editable path keep an `InputState` and render a `PathField`. Pass localized editor and button labels. The button and F4 send `PathFieldEvent::Browse`. Use a custom chooser as in [Document picker](../playground/gallery/imports.rs), or await `DocumentPicker::folders().open(cx)` and set the input only after a successful selection. A single drop sends `Dropped(PathBuf)` unchanged. `Multiple(count)` lets the view explain why a draft was preserved. The field performs no filesystem access. Validate type and permissions in the host, and pair `.invalid(true)` with a message. `.disabled(true)` suspends editing, shortcuts, browsing and drops.

```rust
PathField::new("output", "Output folder", "Browse", &self.path, cx.listener(Self::edit_path))
    .disabled(self.busy)
    .invalid(self.error.is_some())
```

The [Receipt Scanner view](../examples/receipt_scanner/view.rs) gives the rail a bounded parent and keeps exactly one item selected. Each cell retains its accessible label even when the text truncates. Arrow keys, Home, End and pointer drags use the same selection logic as `Tabs::labels`.

```rust
let items = [
    (Icon::Image, "Photo", self.tab == Tab::Photo, Tab::Photo),
    (Icon::Keyboard, "Manual", self.tab == Tab::Manual, Tab::Manual),
];
let tabs = Tabs::icon_labels("source", p, items, false,
    cx.listener(|this, &tab: &Tab, w, cx| this.select(tab, w, cx)));
let target = drop_zone("receipt-drop", "Drop an image", p, cx.listener(Self::accept))
    .w_full().h(px(160.)).child(text("Drop an image here", 14., p.ink));
```

The callback receives `&DropContent`, `&mut Window` and the application context. A shell drop delivers one nonempty `DropContent::Paths` list. Leaving the target cancels the highlight. The view decides which paths to accept and when to open them.

To support paste, read the clipboard only on an explicit paste command in the relevant view. Call `cx.read_from_clipboard().and_then(DropContent::from_clipboard)` and pass the result to the same handler. The helper takes the first nonempty file list or encoded image in clipboard order. It ignores plain text, even when the text looks like a path. Leave text input paste shortcuts alone. See the [event handlers](../examples/receipt_scanner/main.rs).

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

## Highlight document matches

[HighlightedText](../examples/document_highlights.rs) takes the displayed text, UTF-8 byte ranges and an optional active index in the original order. It ignores invalid ranges and merges overlapping passive highlights. The active match retains its own color and weight. Keep the query, result list and active index in the view.

```rust
// Run on Next or Previous, once the new active result is known.
self.pane.glide.cancel();
self.reveal.request(); // A retained MatchReveal
cx.notify();

// In render, inside the tracked scroll container.
let content = HighlightedText::new(text, hits, active)
    .reveal(&self.reveal, &self.pane.scroll, 48.)
    .build(p)
    .text_size(px(16.))
    .line_height(px(26.));
```

The request uses the text layout after wrapping. A repaint alone will not move the viewport. Use one request per text block and cancel it on deselection. Omit `.reveal(...)` for passive highlighting. The host supplies ranges for the exact displayed string and handles navigation between documents.

## Show counts by interval

[Histogram](../playground/gallery/community.rs) keeps intervals in the supplied order. Use a unique key, a short caption, an optional count, an RGB color and a typed action for each `HistogramBin`. The host chooses interval boundaries. The highest observed count sets the scale. A zero remains actionable. A missing observation displays a dash and skips keyboard focus.

```rust
let bins = buckets.iter().map(|b| {
    HistogramBin::new(b.key, b.label, b.count, p.card[0], b.start)
        .description(b.accessible_label.clone())
        .selected(self.start == Some(b.start))
});
histogram("duration", p, bins, cx.listener(Self::select_start))
```

Allow 153 logical pixels vertically and enough width for the captions. Use `description` for localized units, interval boundaries and unavailable values. Tab to an observed bin and press Enter to select its action. Releasing outside cancels a pointer gesture. Reset and changes of dataset belong to the host.

## Show ranked counts

Use [the ranked bars example](../examples/ranked_bars.rs) for short, interactive summaries. `components::ranked_bars` takes an ID, a palette, an RGB color, a sequence of `RankedItem::new(key, label, count, action)` and a typed callback. Pass stable string keys unique within the list. The application decides the order. The largest count sets the scale, ties have equal length and a zero has an empty track. Counts remain visible when long labels truncate. Hover for the full caption or use Tab and Enter to activate a row.

```powershell
cargo run --locked --example ranked_bars
cargo run --locked --features capture --example ranked_bars -- --verify captures/ranked
```

## Compose feedback

Use the [shape rules](design.md#check-the-contour-in-code) for a custom control. Import `gpui_liquid_glass::ControlStyle`. Call `with_feedback` once after setting the four host corners. Use `p.feedback().confined()` for parts that already have a fill and `p.row_feedback().inset(px(4.))` for a separated row highlight. A free-standing glass primary button can use `p.primary_feedback()` to supply its elastic fill. Keep labels above that plane.

Use `Tabs::segments(...).in_toolbar()` to share a toolbar's material. Reserve fixed space for a changing value adjacent to a `ColorWell`. The [gradient example](../playground/gallery/colors.rs) keeps both anchors still as the hexadecimal value and opacity change. The [picker](../src/controls/color.rs) paints its selection stroke without changing the flex grid.

For an `ImageView` with zoom, give the host a bounded size. Its source can be a GPUI resource, a decoded image, encoded bytes or a custom loader. The zoomable path uses the window's asset cache for resources and encoded bytes. To supply your own cache, pass a decoded image or a custom loader. Only the source rectangle grows. The viewport keeps its original radius while panning.

[The inspector](../playground/inspector.rs) writes a Rust snippet on an explicit click, updates its retained `Notice` and calls `cx.notify()`. [Its parent](../playground/main.rs) appends the resulting notice layer after the content. Append an active dialog last and forward its keys. [The presets view](../playground/presets.rs) keeps an action enum separate from the outgoing dialog pixels. Only a returned action can change state.

## Create a movable optical surface

Start with a relative container of measured size. Add `surfaces::elevated_lens(p, rounding, frost, elevation)` as its first child. Place any foreground type afterwards. Rounding and frost are fractions. Elevation is 0–12 logical pixels. Preserve the pointer offset when a drag begins. Feed each axis to a retained `motion::liquid::Liquid`, then use each sampled position and length to paint the container. Keep the resting target separate from the pointer contact.

[The stage](../playground/stage.rs) is the full implementation. [The two-surface light](../src/components/light.rs) is another pattern. Give its backdrop and panel the same smoothed position, then let the panel report its bounds at prepaint. This keeps the diffuse glow outside and the edge reflection on the card.
