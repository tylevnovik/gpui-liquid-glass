# Designing with glass

Use one moving plane for the control the pointer is manipulating. Keep its target stationary in layout. Let the selected plane cast a short contact shadow and a broader ambient shadow. Place text after that plane so small type stays sharp.

## Working dimensions

| Element | Logical pixels | Treatment |
| --- | --- | --- |
| Content gutter | 20 | Keep a common vertical edge through the document |
| Between groups | 12 | Group related actions more tightly, 4–8 |
| Sidebar row | 36 | 17 icon, 13.5 label and 9 gap |
| Toolbar | 42 | Group 31–32 high controls inside a single plane |
| Text or icon segments | 28 or 35 high, plus 4 on each side | Cells share a width. Inside an existing toolbar use `Tabs::segments(...).in_toolbar()` |
| Tab bar | 65 high, inset 5 | The inline bar is 48 high with inset 4 |
| Grouped list | 19 radius in glass, 9 in solid | Use square internal seams for joined rows or inset the highlight by 4 |
| Popup | 30 per row, 7 inset | At most 12 visible rows. Reserve an edge margin and scroll |
| Sidebar / overlay | 23 / 28 radius | Keep content inset from the rim |
| Body / heading | 13–14 / 20–26 | Use the host typeface and semibold headings |

Get colors from `Palette::get(cx)`. Use `ink` for primary text, `muted` for supporting details, `blue` for actions and active controls, `divider` for separators. Use `p.base()` at the window root, `p.panel()` for a document and `p.control()` for small resting controls. Use `p.on_accent()` for text on an accent fill. The accent adapts to system contrast.

## One set of rules for every control

Apply the same checks to system-inspired components, application widgets and contributions. Choose the role before the shape.

| Role | Surface | Selection and motion |
| --- | --- | --- |
| Navigation and transient tools | One floating material per group | Keep the targets still. Give the active destination one moving plane. |
| Content, metrics and tables | A quiet panel shared by related records | Tint a selection once. Place a separator only between records. Keep an expanded detail with its parent. |
| Independent actions | A capsule for a prominent action or a rounded rectangle in a dense layout | Match the host outline. Allow lift if there is room around it. |
| Joined parts, keys and swatches | A shared silhouette or a keycap with fixed bounds | Keep contact and selection inside. Square edges meet at a seam. Use a stroke and checkmark for a color choice. |
| Progress and meters | A stationary track | Preserve the measured length even below one cap diameter. Check both ends as an indeterminate band enters and leaves. |
| Photographs and scrolling content | A fixed viewport | Zoom the content within the viewport. Round the exposed ends of the edge effect. |

In Apple's [design overview](https://developer.apple.com/videos/play/wwdc2025/356/?time=229), a capsule uses half its height as its radius. Nested curves can share a center by subtracting the inset from the outer radius. [Materials](https://developer.apple.com/design/human-interface-guidelines/materials) separates navigation from content. The dimensions above are library defaults for Windows. The [stepper](https://developer.apple.com/design/human-interface-guidelines/steppers) here uses horizontal minus and plus buttons with a straight shared edge. Apple's desktop [slider example](https://developer.apple.com/design/human-interface-guidelines/sliders) shows a vertical stepper.

### Check the contour in code

1. Give the host a size, position and corners. Import `ControlStyle`. For regular, sidebar and frosted glass use `.glass_surface(p, role, radius, fallback)` to pass one radius to GPUI and the renderer.
2. Attach `.with_feedback(...)` **after** the final corner modifiers. Add text and icons last. For an attached half or an already filled key use `.confined()`. Use `.inset(px(4.))` on a grouped row when the highlight needs space beside a rule. These methods keep the entire target interactive.
3. A rounded parent with `overflow_hidden()` still has a rectangular child mask in GPUI. Give painted children their own matching corners. For an outer radius of 19 and a 4 inset the inner radius is 15. At a joined seam it is zero. For a moving row use its current position. Allow the active lens to lift clear of its rail during a gesture.
4. Keep borders, focus and hover independent of layout. Use painted strokes or reserve their width from the start. Allow enough space for the longest changing value beside a centered popover trigger. Verify first and last items, hover, press, keyboard focus, cancellation and release in [native replay](verification.md#control-geometry).

## Layers and movement

1. Start with the document or a procedural scene. Put opaque content behind dense text. Use sidebars for navigation and a shared toolbar for related commands.
2. Place a single selection lens under its labels. Preserve the grab point on press and track motion until release. The glass sees only pixels already painted in this window.
3. Keep choice menus anchored. Confirm at the clicked row, fade the list, then sharpen the new button caption. An interrupted cancellation may reverse direction immediately.
4. Float brief feedback near the bottom. A dialog owns focus, blocks the background and returns focus on dismissal. Reserve a destructive action color for real consequences.
5. Under reduced motion keep the same endpoint and semantics with no spring travel. With transparency disabled render ordinary readable controls. Never use the color of a reflection as the only state cue.

## Decide what stays on screen

| User intent | Surface | Behavior |
| --- | --- | --- |
| Change one value | Segmented control or pop-up button | Keep short adjacent choices visible. Show a menu for many values or annotations. |
| Run a command | Toolbar, More, menu or context menu | Keep the trigger label stable. Group related commands. Preserve priorities on resize. |
| Understand an item | Popover or inspector | Anchor a brief explanation. Leave the document usable while inspecting several items. |
| Commit a draft | Sheet | Allow changes at either detent. Apply once on Done. Restore the draft on cancel. |
| Confirm an irreversible change | Alert | Keep the safe choice reachable by keyboard and restore focus to the source. |

Try each case in the [control index](uikit.md). Check long labels, short windows, large type, keyboard order and solid material together with the optical preview.
