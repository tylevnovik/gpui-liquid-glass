# Designing with glass

Use one moving plane for the control the pointer is manipulating. Keep its target stationary in layout. Let the selected plane cast a short contact shadow and a broader ambient shadow. Place text after that plane so small type stays sharp.

## Working dimensions

| Element | Logical pixels | Treatment |
| --- | --- | --- |
| Content gutter | 20 | Keep a common vertical edge through the document |
| Between groups | 12 | Group related actions more tightly, 4–8 |
| Sidebar row | 36 | 17 icon, 13.5 label and 9 gap |
| Toolbar | 42 | Group 31–32 high controls inside a single plane |
| Popup | 30 per row, 7 inset | At most 12 visible rows. Reserve an edge margin and scroll |
| Sidebar / overlay | 23 / 28 radius | Keep content inset from the rim |
| Body / heading | 13–14 / 20–26 | Use the host typeface and semibold headings |

Get colors from `Palette::get(cx)`. Use `ink` for primary text, `muted` for supporting details, `blue` for actions and active controls, `divider` for separators. Use `p.base()` at the window root, `p.panel()` for a document and `p.control()` for small resting controls. Use `p.on_accent()` for text on an accent fill. The accent adapts to system contrast.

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
