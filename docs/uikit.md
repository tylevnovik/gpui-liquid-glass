# UIKit and the Playground

Start Glass Playground, open **Components** and press **Ctrl+F**. Search for an API name such as `UIColorWell` or a topic such as `P99`. Enter opens the first match. The circular arrow resets that example. Each link in the first column opens the actual Rust implementation used by the demo.

From a source checkout, try `python -B scripts/find-ui.py 表格 --code` to read a matching method or `python -B scripts/find-ui.py --all --json` for a machine-readable index. The [finder](../scripts/find-ui.py) joins the headings and recipes below to the live Playground aliases and method names. [Application patterns](agent.md) · [中文](agent.zh-CN.md).

This is a Windows implementation in Rust and GPUI. The index follows Apple's [UIKit Catalog](https://developer.apple.com/documentation/uikit/uikit-catalog-creating-and-customizing-views-and-controls), [views and controls](https://developer.apple.com/documentation/uikit/views-and-controls) and [component guidelines](https://developer.apple.com/design/human-interface-guidelines/components). It also includes the project's own data views and desktop patterns from the guidelines. The reference column identifies the closest interaction. The Rust API and state model are specific to GPUI. One page can demonstrate several controls.

[Try the workbench components](gallery.md) · [Start an app](integration.md) · [Interaction checks](verification.md)

[Component film](media/components.mp4) · [Fusion](media/joined.png) · [Color wells](media/spectrum.png) · [Metric hints](media/p99.png) · [Inspector](media/inspector.png)

## Data & insights

| Playground page | Reference or use | Public API | Try this |
| --- | --- | --- | --- |
| [Charts](../playground/gallery/visuals.rs) | Charts and heat maps | `Chart` · `Series` · `HeatMap` | Keep a selection across render passes. Supply missing observations as `None`. |
| [Graph view](../playground/gallery/visuals.rs) | Node-link diagrams | `GraphView` · `GraphScene` | Use the keyboard to follow a neighbor and Escape to return focus. |
| [Metric cards](../playground/gallery/visuals.rs) | Summary tiles | `MetricCard` | Use MetricCard::choice for interactive tiles. Apply one tint and round only the two ends of the visible group. |
| [Timeline](../playground/gallery/visuals.rs) | History | `Timeline` | Reverse events while preserving the open item. |
| [Data table](../playground/gallery/data.rs) | UITableView, desktop tables | `DataTable` · `column_groups` | Sort and expand rows by stable ID. Use header_row, append and detail. Place one separator between records. |
| [Pagination](../playground/gallery/inputs.rs) | Paged results | `Pagination` · `Editor` · `Seek` | Drag to preview. Commit on release or enter an explicit page number. |

## Workspace

| Playground page | Reference or use | Public API | Try this |
| --- | --- | --- | --- |
| [Split view](../playground/gallery/data.rs) | UISplitViewController | `SplitView` · `Pane` | Navigate the master list while keeping independent pane offsets. |
| [Autocomplete](../playground/gallery/inputs.rs) | Combo boxes | `Autocomplete` · `Suggestions` | Accept a suggestion by keyboard and remove its token. |
| [Form](../playground/gallery/inputs.rs) | Forms | `Form` | Resolve an inline validation error, then submit once. |
| [Action menu](../playground/gallery/inputs.rs) | Pull-down buttons | `action_menu` · `Choice` | Run the same action twice. Headings and unavailable rows stay inert. |
| [Empty state](../playground/gallery/data.rs) | UIContentUnavailableView | `empty_state` | Try recovery from empty, filtered and offline states. |
| [Window shell](../playground/gallery/data.rs) | Windows and sidebars | `WindowShell` | Collapse a live sidebar and navigate the breadcrumb. |

## Controls

| Playground page | Reference or use | Public API | Try this |
| --- | --- | --- | --- |
| [Buttons](../playground/gallery/basic.rs) | UIButton and button configurations | `ActionButton` · `ButtonStyle` | Try plain, tinted, filled and glass actions, including busy and destructive states. |
| [Stepper & rating](../playground/gallery/basic.rs) | UIStepper and ratings | `Stepper` · `Rating` | Hold to repeat. Shift changes the increment. Both halves share a straight seam. Select a star again to clear. |
| [Progress & gauges](../playground/gallery/basic.rs) | UIProgressView, UIActivityIndicatorView and gauges | `ProgressView` · `ActivityIndicator` · `Gauge` | Compare determinate, waiting and paused operations. Display independent rings. |
| [Segmented controls](../playground/gallery/selection.rs) | UISegmentedControl | `Tabs::segments` · `Tabs::icon_labels` | Use equal cells with a 4 px inset. Use Tabs::segments(...).in_toolbar() inside an existing toolbar. Drag to preview or cancel. |
| [Sliders & switches](../playground/gallery/selection.rs) | UISlider and UISwitch | `Slider` · `Switch` | Adjust with arrows, cancel a drag and mute without losing the level. |

## Navigation

| Playground page | Reference or use | Public API | Try this |
| --- | --- | --- | --- |
| [Tab bar](../playground/gallery/navigation.rs) | UITabBar, UITabBarItem | `TabBar` · `TabItem` | Rest the lens inside equal margins, 5 px for stacked labels and 4 for inline labels. Move the lens or clear a badge. |
| [Navigation & tools](../playground/gallery/navigation.rs) | UINavigationBar, UIToolbar and UIBarButtonItem groups | `NavigationBar` · `Toolbar` · `BarAction` · `path_control` · `CompactPath` | Navigate folders. Keep a path on one line with a keyboard-accessible ancestor menu. Shrink the available space to move lower-priority actions into More. |
| [Page control](../playground/gallery/navigation.rs) | UIPageControl | `PageControl` · `PageChange` | Scrub among pages, then release outside to preserve the old choice. |
| [Image view](../playground/gallery/navigation.rs) | UIImageView | `ImageView` | Round the viewport. Fit or fill, zoom, pan the enlarged picture and reset without moving the frame. |
| [Scrolling tab bar](../playground/gallery/reading.rs) | UIScrollView, UITabBarController, UIScrollEdgeEffect | `ScrollView` · `ScrollingTabBar` · `ScrollEdgeEffect` | Scroll down to minimize. Reverse or activate the remaining tab to restore. Compare soft, hard and unfiltered edges. |

## Pickers

| Playground page | Reference or use | Public API | Try this |
| --- | --- | --- | --- |
| [Calendar](../playground/gallery/dates.rs) | UICalendarView | `CalendarView` · `CalendarEvent` | Try single dates, multiple dates, a range and month jumps. |
| [Date & time](../playground/gallery/dates.rs) | UIDatePicker and UIPickerView | `DatePicker` · `TimePicker` · `WheelPicker` | Adjust minutes, change clock format and drag a wheel. |
| [Color wells](../playground/gallery/colors.rs) | UIColorWell and UIColorPickerViewController | `ColorWell` · `ColorPicker` | Reserve the widest value label by the trigger. Paint hover and selection strokes without resizing cells. Edit RGBA or drag between wells. |
| [Font picker](../playground/gallery/typography.rs) | UIFontPickerViewController | `FontPicker` · `FontFamilies` | Filter families, preview with the arrows and commit. |
| [Image picker](../playground/gallery/imports.rs) | UIImagePickerController, photo selection | `ImagePicker` | Choose from host-provided thumbnails. Cancel retains the previous picture. |
| [Document picker](../playground/gallery/imports.rs) | UIDocumentPickerViewController | `DocumentPicker` · `PathField` · `PathFieldEvent` | Edit a path, drop one item or press F4 for recent folders. The separate Windows dialog reports a count. |
| [Pop-up & popover](../playground/gallery/selection.rs) | Pop-up buttons and UIPopoverPresentationController | `Picker` · `Choice` · `Popover` · `ProgressView::meter` | Select P99 with its Chinese hint. Open details. Compare a missing value with a measured one. |

## Text & input

| Playground page | Reference or use | Public API | Try this |
| --- | --- | --- | --- |
| [Search & tokens](../playground/gallery/editing.rs) | UISearchBar, UISearchTextField, UISearchToken | `SearchBar` · `SearchToken` | Combine text, scope and tokens. Backspace removes a token when the input is empty. |
| [Text fields](../playground/gallery/editing.rs) | UITextField, UITextView and credentials | `text_field` · `text_view` · `credential_fields` | Edit single and multiline text and try a masked sample field. |
| [Digit entry](../playground/gallery/editing.rs) | One-time code entry | `DigitEntry` | Type digits or paste a complete sample. Clear a cell with Backspace. |
| [Text formatting](../playground/gallery/format.rs) | UITextFormattingCoordinator | `FormattedText` · `FormattingBar` | Combine styles on a selection. Edit words and inspect the styled output. |
| [Paste control](../playground/gallery/paste.rs) | UIPasteControl | `PasteControl` · `PasteStyle` | Try local sample items before opting in to the system clipboard. |
| [Labels & boxes](../playground/gallery/labels.rs) | UILabel and grouped boxes | `Label` · `LabelStyle` · `GroupBox` | Change reading size and alignment. Limit the preview to one line. |
| [Onscreen keyboard](../playground/gallery/keypad.rs) | Keyboard layouts | `VirtualKeyboard` · `KeyboardLayout` | Keep highlights inside each keycap. Change text, URL, email, numeric, decimal and phone layouts in one input. |

## Lists & collections

| Playground page | Reference or use | Public API | Try this |
| --- | --- | --- | --- |
| [Grouped list](../playground/gallery/settings.rs) | Inset grouped tables and disclosure | `ListSection` · `ListRow` · `Checkbox` · `RadioGroup` · `Disclosure` | Use inset highlights clear of separators. Expand a setting and use a mixed checkbox to change the group. |
| [Swipe & reorder](../playground/gallery/editing_list.rs) | UISwipeActionsConfiguration and reordering | `EditableList` · `EditableRow` · `SwipeAction` | Keep outer corners on the visible ends during drag. Reveal row actions, open More, undo a deletion and reorder by handle or keyboard. |
| [Pull to refresh](../playground/gallery/refresh.rs) | UIRefreshControl | `RefreshControl` | Pull past the threshold or press F5. Release early to cancel. |
| [Collection view](../playground/gallery/browser.rs) | UICollectionView | `CollectionView` · `CollectionItem` · `Selection` | Select a range or toggle individual tiles. Reverse their order. |
| [Outline view](../playground/gallery/browser.rs) | Outlines | `OutlineView` · `OutlineItem` | Open folders with the arrows, then move into a child or back to its parent. |
| [Image wells](../playground/gallery/well.rs) | Image wells | `ImageWell` | Drag a sample between wells, replace it and clear the focused well. |

## Presentation

| Playground page | Reference or use | Public API | Try this |
| --- | --- | --- | --- |
| [Alerts & notices](../playground/gallery/panels.rs) | UIAlertController and feedback | `Dialog` · `Question` · `Notice` | Test the default and cancel buttons, tab order and transient notifications. |
| [Sheets](../playground/gallery/panels.rs) | UISheetPresentationController | `Sheet` · `Detent` | Jump to the last page and back with a fixed header. Drag between medium and large. Only Done commits the draft. |
| [Action sheets](../playground/gallery/sharing.rs) | Action sheets | `ActionSheet` · `SheetAction` | Compare ordinary, destructive and cancel actions. |
| [Share & activities](../playground/gallery/sharing.rs) | UIActivityViewController | `ActivityView` | Send a title to a local activity. Copy is an explicit command. |
| [Context menus](../playground/gallery/commands.rs) | UIContextMenuInteraction and UIMenu | `ContextMenu` · `MenuCommand` | Right-click or press Shift+F10, navigate a submenu and return with Escape. |
| [Edit menu](../playground/gallery/commands.rs) | UIEditMenuInteraction | `EditMenu` | Select All and inspect the available editing commands. |
| [Menu bar](../playground/gallery/bar.rs) | UIMenuSystem and menu bars | `MenuBar` · `MenuCommand` | Switch menus by hover or arrow key. Undo and Redo stay in place when unavailable. |
| [Inspector panel](../playground/gallery/inspection.rs) | Inspector panels | `Inspector` | Drag the panel, change the inspected selection or use Home to reset its position. |

## Layout

| Playground page | Reference or use | Public API | Try this |
| --- | --- | --- | --- |
| [Stack view](../playground/gallery/layout.rs) | UIStackView | `StackView` · `StackDistribution` · `StackAlignment` | Change axis, spacing and distribution. Add and remove arranged controls. |
| [Column view](../playground/gallery/browser.rs) | Column views | `ColumnView` | Move between columns, resize a divider and preserve selection when switching to an outline. |
| [Web view](../playground/gallery/help.rs) | WKWebView, WebKit | `WebView` · `WebStatus` | Read three embedded chapters. Open the optional WebView2 reader and return to native text. |
| [Image lockups](../playground/gallery/labels.rs) | Image lockups | `Lockup` | Move focus between covers. The art and caption lift without moving other items. |

## Materials

| Playground page | Reference or use | Public API | Try this |
| --- | --- | --- | --- |
| [Glass groups](../playground/gallery/effects.rs) | UIGlassEffect and UIGlassContainerEffect | `GlassGroup` · `Glass` | Change the separation and merge distance over the same scene. |
| [Visual effects](../playground/gallery/effects.rs) | UIVisualEffectView, UIBlurEffect, UIVibrancyEffect and UIColorEffect | `VisualEffectView` | Change the amount of blur, color and tint over a grid. |

## Accessibility

| Playground page | Reference or use | Public API | Try this |
| --- | --- | --- | --- |
| [Large content](../playground/gallery/viewer.rs) | UILargeContentViewerInteraction | `LargeContentViewer` | Hold a symbol or press F1 for a larger label. Slide and release to activate. |

## Community

| Playground page | Reference or use | Public API | Try this |
| --- | --- | --- | --- |
| [Ranked bars](../playground/gallery/community.rs) | Ranked counts | `ranked_bars` · `RankedItem` | Reverse the sort order. Inspect empty groups and a truncated name. |
| [Drop zone](../playground/gallery/community.rs) | UIDropInteraction | `drop_zone` · `DropContent` | Use file or image input, or drag a file into the target. The example counts the items. |
| [Histogram](../playground/gallery/community.rs) | Interval counts | `histogram` · `HistogramBin` | Select a zero count, tab past a missing bin and switch observation periods. |

## What is native to this platform

- **Rendering and motion.** GPUI owns drawing, text and input. The [D3D11 patch](../vendor/gpui_renderer_d3d11/README.md) handles glass, color adjustment, scroll edges and lens fusion. Shapes, spring constants, typography and optical parameters are independently tuned. Apple’s [Liquid Glass session](https://developer.apple.com/videos/play/wwdc2025/219/) and [UIKit walkthrough](https://developer.apple.com/videos/play/wwdc2025/284/) provide visual references. The icons come from GPUI Kit.
- **Window chrome and transient views.** The menu bar and floating [inspector](../src/controls/inspector.rs) belong to the application window. Only modal presentations trap focus. A context menu returns focus to its target. Text selection stays visible while the edit menu is open. A sheet exposes medium and large stops. It does not manage platform view controllers.
- **Content providers.** The [document picker](../src/controls/documents.rs) uses Windows dialogs. Image pickers display supplied content. Activities dispatch typed callbacks. Applications supply the photo library, export services, camera or account integration they need. Paste and drop affordances do not imply consent to read, upload or overwrite files.
- **Editing and accessibility.** GPUI Kit owns selections, IME and undo. The virtual keyboard supplies on-screen keys for a single input. The large-content viewer supports pointer dwell and F1. App-defined text scaling, keyboard focus, accessible roles, reduced motion and opaque fallback can be exercised here. Windows screen-reader compatibility still needs testing with real assistive technology.
- **Web documents.** WKWebView is part of WebKit. The [Windows reader](../src/controls/web.rs) displays trusted, embedded HTML with the installed [WebView2 Runtime](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution). It has no general browser or script bridge. It is an HWND child. Hide it with `.visible(false)` before displaying a GPUI overlay above it. GPUI backdrop sampling and screenshots exclude native child windows. Disable the `webview` feature for apps that do not use HTML.
- **Platform services.** SpringBoard quick actions, macOS Dock commands, system-wide menus, visionOS ornaments and gaze tracking, advertising attribution, system keyboards and proprietary frameworks remain OS services. The in-app menus, windows, controls and providers above run locally on Windows. Device-only gestures are mapped to mouse and keyboard interactions where appropriate.

## How to choose a control

For two to five adjacent values, try **Segmented controls**. For eleven metrics and their explanations, use **Pop-up & popover**. For repeatable commands use **Action menu**. For supplementary settings use **Inspector panel**. For changes that need explicit approval use **Sheets** or **Alerts & notices**.

[Picker implementation](../src/components/picker.rs) · [Live data example](../playground/gallery/selection.rs) · [Presentation checks](../playground/gallery/replay/controls/presentation.rs)
