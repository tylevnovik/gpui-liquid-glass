# Tuning notes

[Design rules](design.md) · [Renderer internals](../vendor/gpui_renderer_d3d11/README.md) · [Native checks](verification.md)

These are the settings and observations behind this implementation. The reference is an interaction style. All values are local design choices, with no claim about Apple's internal constants.

## Start with a grab and release

Drag slowly from anywhere on the thumb, reverse direction sharply, then release near the far end. The grab follows quickly. The return can overshoot. Labels stay fixed. Switching rails, lifting the finger between two paints and interrupting a return are useful failure cases.

[Liquid](../src/motion/liquid.rs) carries forward position and velocity. GPUI steps analytic damped springs. Short steps of up to 1/240 second couple acceleration into deformation. The number of steps follows elapsed time. With no motion pending, the control stops requesting frames.

| Mode | Stiffness | Damping | What to watch |
| --- | ---: | ---: | --- |
| Held | 6400 | 114 | Pointer tracking remains responsive even on a soft preset |
| Snap | 990 | 21 | The centre crosses its destination once clearly, then settles |
| Width | 1764 | 61 | Different label widths do not make the thumb wobble indefinitely |
| Lift | 980 | 17 | A quick click still raises the lens |
| Strain | 1444 | 19 | Length and cross-axis compression change together |
| Wave | 1089 | 17 | Braking reverses the bulge at the leading edge |
| Clarity | 625 | 50 | The thumb clears on press without blinking |

Mass is 1. The two public multipliers modify return and deformation modes. The tracking and clarity springs remain fixed. Stiffness affects natural frequency. Increasing damping at fixed stiffness reduces overshoot. Try **Jelly**, then return damping to 1× without changing stiffness. The **Animate** switch provides an immediate endpoint for reduced motion.

## Optical controls

| Slider | Range | Default | A good comparison |
| --- | --- | --- | --- |
| Refraction | 0–2× | 1× | Move the lens over the grid intersections |
| Blur | 0–10 logical px | 3 | Pause over the white type and inspect the counters of the letters |
| Highlights | 0–2× | 1× | Follow the nearest rim with the pointer |
| Dispersion | 0–2× | 1× | Inspect a bright edge against the dark grid |
| Stiffness | 0.40–2× | 1× | Compare return time over the same distance |
| Damping | 0.45–2× | 1× | Count crossings after release |

The inspector adjusts a common profile. Each material has its own scale and bound. The free lens uses a 1.46 index of refraction in its curved shoulder, an inverted lip, slight centre magnification and a symmetric 17-sample blur. Central radiance gets weight 4 and the sixteen surrounding taps get weight 1 each. A 32 physical pixel ray limit and a 10 pixel filter limit keep the sampling budget bounded at high DPI.

## Changes that came from looking at the result

**Cloudy white type.** A conventional filled shadow darkened the target before the lens copied it. Even a clear centre showed grey letters. Moving the shadow into the exterior of the lens shader kept the text white and left a short contact shadow under the rim.

**Flat spots at four sides.** An early halo put its padding in the corner radii. GPUI removes those radii from the interior of split rounded quads. The centre and strips reconstructed different silhouettes. The final version carries the halo in the material tag and uses one rectangular draw. The shader computes the silhouette.

**An over-bright patch on the card.** Repeating the background's radial light over a floating panel made it look like a spotlight painted across both planes. Prepaint now measures the panel. The background attenuates behind that silhouette and the card reflects a narrow highlight according to the local edge normal. Both see the same eased pointer.

**A menu that moves the page.** A long inline row changes the document's height. The [picker](../src/components/picker.rs) keeps the button in layout, measures the selected baseline, then grows a single surface over the document. Width, height and thickness use separate [spring modes](../src/motion/menu.rs). When a different row is chosen, the old list fades inside the returning contour. The caption resolves at the original button. The next opening aligns to the new row if there is room.

**An unreadable bottom row.** Aligning the current row unconditionally can expose only one item near a window edge. The layout keeps a useful number of rows visible, adjusts the pivot when necessary and reveals the selected row. The title bar reservation is explicit. A standard window has no fixed in-window header.

**A skipped first row in the file browser.** Centring the first virtual row produced a clipped item. Starting at `ScrollStrategy::Top` and using nearest-item scrolling for keyboard movement kept the first and last entry reachable.

**Text bleeding through autocomplete.** Reusing the document entrance fade briefly exposed the code behind an open suggestion list. Keep its text plane at full opacity. Move it six logical pixels away from the field over 210 ms, reversing the direction when the popup opens upwards. Inspect over text in both themes.

**A rail that jumps on collapse.** Adding a fixed width allowance only in the expanded state moved the edge before the spring started. Weight the allowance by `WindowShell::label_opacity`. Use the same sampled width to size the canvas and hit targets.

**Empty scroll probes.** GPUI puts child bounds on the tracked scroll handle. A regular children-prepaint listener receives an empty vector on those containers. Read the item bounds from the handle and add its offset once before dispatching an event.

**Joining three buttons.** Visual connection and activation have separate geometry. The [group](../src/controls/effects.rs) blends the surfaces as the distance falls below the threshold, but a click in the bridge must leave both buttons unchanged. The [replay](../playground/gallery/replay/controls/materials.rs) checks that click, then compares the pixels with fusion enabled and disabled. A solid fallback keeps the same targets.

**A blank first frame on the drop example.** The background illustration could still be decoding when the first frame was captured. Load it off the UI thread. Capture only after the decoded artwork is ready. A visible placeholder during normal startup still allows the native window to paint.

**Moving content under a tab bar.** The [scroll edge](../src/controls/scroll.rs) filters the content behind the controls. Keep the accessory and text outside that pass. Switching between hard, soft and disabled on the same scrolled rows makes the difference visible.

**A popup appeared to move its chart in optimized replay.** The original entrance animation sampled wall time while the input driver and menu stepped through a fixed frame clock. A fast build reached the popup with part of the page’s 240 ms entrance remaining. [Page and suggestion entries](../src/motion.rs) now use the same clock as the menu. Compare the exact duration before interpolation so the last frame rests at zero. The [layout assertion](../playground/gallery/replay/controls/selection.rs) still checks the entire chart rectangle before opening, after opening and after a selection.

## Repeat the observation

Use the [verification commands](verification.md) before changing a constant. Save the same light, grid, dragged, menu and compact states on both revisions. Compare the rim, the centre, the caption baseline and the final resting position separately. Check the live foreground window at your display's usual scale and refresh rate.
