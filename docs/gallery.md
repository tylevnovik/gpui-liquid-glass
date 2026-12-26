# Workbench components in the Playground

These twelve pages cover data and workspace interactions. The [full component index](uikit.md) includes controls, navigation, pickers, text editing, lists, presentation, materials, accessibility and community examples.

Open **Components** in Glass Playground. Use **Ctrl+F** to filter the sidebar. Enter opens the first match. Each example has its own reset button. **Copy Rust** copies the short expression under **Usage**. The expression assumes a GPUI render method with a palette, application state and listeners. Follow the links below for complete, compiled handlers.

The gallery imports the same public crate as a separate application. Its examples use local, synthetic data and keep edits in memory. The library has no application-specific accounts, endpoints, storage paths or document formats.

![A grouped bar chart comparing two sets of weekday values](media/components.png)

| Example | Try this | Public API | Working client |
| --- | --- | --- | --- |
| Charts | Switch from lines to grouped bars. Hide the comparison series. Pick a time slot on the heat map. | [Chart and Series](../src/chart.rs), [HeatMap](../src/chart/heatmap.rs) | [charts](../playground/gallery/visuals.rs) |
| Graph view | Hover over an edge. Select a stop, press an arrow and Enter, then turn on directed edges. | [GraphView](../src/graph.rs) | [network](../playground/gallery/visuals.rs) |
| Metric cards | Change the reporting period and select a figure to read its comparison. | [MetricCard](../src/document.rs) | [metrics](../playground/gallery/visuals.rs) |
| Timeline | Open a milestone, then reverse the list. Its notes stay attached to the same event. | [Timeline](../src/timeline.rs) | [timeline](../playground/gallery/visuals.rs) |
| Data table | Open a route. Sort twice by distance and switch to the Activity group. | [DataTable and column_groups](../src/table.rs) | [table](../playground/gallery/data.rs) |
| Pagination | Select Jump, type `１２`, press ↑ then Enter. Drag the rail and release. Try the inline variant. | [Pagination and Editor](../src/pagination.rs), [Seek](../src/tabs/scrubber.rs) | [pagination](../playground/gallery/inputs.rs) |
| Split view | Scroll the right pane, then select a route on the left. Use Home, End and compact rows. | [SplitView and Pane](../src/split.rs) | [split_view](../playground/gallery/data.rs) |
| Autocomplete | Type Japan, press ↓ and Enter to add Osaka. Remove the chip or press Escape in the popup. | [Autocomplete](../src/autocomplete.rs) | [autocomplete](../playground/gallery/inputs.rs) |
| Form | Save an empty task, fill in the name, pick a priority, enable the reminder and save again. | [Form](../src/document.rs), [Picker](../src/components/picker.rs) | [form](../playground/gallery/inputs.rs) |
| Action menu | Add Harbor twice, then undo the latest stop. Headings and closed routes are inert. | [action_menu](../src/components/picker.rs) | [menu](../playground/gallery/inputs.rs) |
| Empty state | Switch between an empty collection, a filter with no matches and offline use. Try each recovery action. | [empty_state](../src/components.rs) | [empty](../playground/gallery/data.rs) |
| Window shell | Collapse the actual gallery sidebar, search for Photos, open the folder and follow the breadcrumb back. | [WindowShell](../src/shell.rs) | [rail](../playground/gallery/catalog.rs), [shell](../playground/gallery/data.rs) |

## What the application owns

The [gallery root](../playground/gallery.rs) holds the focus handles, scroll positions, inputs and business values. Each render reads these values and returns elements. Assign separate, stable IDs to controls displayed together.

### Navigation and input

- Use `Form::primary` for a main command, `Form::secondary` for an ordinary action, and `Form::disabled` when the action is unavailable. The disabled control has the same geometry and no focus stop or listener. A `Form::tool` can include an icon and a short caption. A `Form::link` wraps at two lines. Supply a stable element ID and bind actions on the owning view.
- Use `Picker` to choose a value. Use `action_menu` to run commands. Choosing a value that was already selected is a no-op. A command can run again on the next activation.
- Create one `Entity<InputState>` per editor. For IME, receive Enter exactly once from `InputEvent::PressEnter`. Capture arrows and Escape on the owner. See [the input handlers](../playground/gallery/inputs.rs) and [subscriptions](../playground/gallery.rs).
- Keep `Pagination` offsets zero-based and its visible page numbers one-based. `Editor::begin` selects the draft. `parse_page` rejects empty, overflowing and out-of-range values. A `Seek::Preview` must leave the committed offset and text draft unchanged. Fetch only on `PageAction::Go`, valid submit or `Seek::Commit`. A cancelled drag clears its preview.
- Keep one `Pane` per scroll area and tick active panes before building their children. Use `Pane::body` with direct child rows when calling `reveal` by index. Use `Pane::wrap` to let a regular document own wheel input. Give the two slots of `SplitView::panes` a bounded height.
- Pass the visible header height to popups. Reuse `WindowShell::measure` for sidebar width, label opacity and layout. Keep file operations, persistence and account controls with the host.

### Tables and visualizations

- For clickable metrics, wrap `MetricCard::item` in `MetricCard::choice(control, index, count, selected_color)`. Pass the visible position, the visible count and `None` for inactive cells. Keep the stable ID on the control. The helper owns the first and last corners, selection tint and feedback.
- Use `DataTable::header_row` for the heading and `tr` for each record. `append` lazily renders expanded content. `detail(value, leading)` aligns the note after a disclosure glyph and gap. The next record owns the separator. Show fields missing from the current column group.
- Give `column_groups` an identity column and priority indices. Keep the current group's `start` offset so a resize can recompute the active group. Key expanded rows by record ID. Let the application sort rows or request a new ordering from its source.
- Series must align one-to-one with labels. Use `None` for a gap. Non-finite values are treated as missing. `with_rank_axis` puts first place at the top of a line chart. A grouped bar chart uses zero as its baseline.
- Supply a small, categorical matrix to `HeatMap`. Rows and columns follow first appearance, and duplicate pairs use the final record. Missing pairs leave an empty space. An explicit unknown value is still selectable. For tooltip fidelity supply the source text with `HeatCell::formatted`.
- Pass a bounded subset to `GraphView`. `MAX_NODES` is 80. Edges refer to positions in the supplied node vector. The layout is deterministic for the same order, links and dimensions. It is for display only. Pass the available inner width, forward keys to `GraphView::key` and return focus to the owning view on exit. Use `graph::page_focus(cx)` for a programmatically focused parent when the graph is its main content. From that parent, Tab enters the first node in one keystroke, even after a long toolbar. Arrow keys move within the graph and Tab moves on. Keep focus on the node after activating it unless the command opens a new view.

## Verify an integration

Follow [the Cargo guide](integration.md) and [the replay instructions](verification.md). The [gallery replay](../playground/gallery/replay.rs) drives pointer and keyboard input, verifies selected records, enters text through GPUI input handlers, and records native frames at two sizes. The consumer can opt into `capture` for its own hidden-window checks.
