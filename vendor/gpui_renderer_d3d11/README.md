# Direct3D 11 renderer patch

This directory is a source patch to [gpui_renderer_d3d11 0.3.0](https://crates.io/crates/gpui_renderer_d3d11/0.3.0) from [Zed Industries](https://github.com/zed-industries/gpui/tree/531fd5df2f7fb9c6f8406f885c5254dfa5755ba9/crates/gpui_renderer_d3d11). The SHA-256 of the published crate is `45d177a9bb51b2ce8ec40209b89bee463d9571e4cb6844546ee8455512e07447`. See [the upstream license](LICENSE-APACHE).

## Upstream fixes on the 0.3.0 ABI

- [GPUI #707](https://github.com/zed-industries/gpui/pull/707) releases bound resources and flushes on renderer shutdown. The local port uses the published HWND target, including the glass backdrop. Each draw restores its rasterizer on the shared context.
- [GPUI #812](https://github.com/zed-industries/gpui/pull/812) fixes linear gradient direction on rectangular surfaces and coincident color stops. Only the D3D11 shader changes apply here.

GPUI Kit 1.1.0 still requires GPUI 0.3.0. Keep the GPUI core, platform and renderer at the same published version. The newer atlas ownership and headless renderer interfaces span several crates. Reconcile both backports before upgrading the base.

## Local changes

| File | Purpose |
| --- | --- |
| [Cargo.toml](Cargo.toml) and [build.rs](build.rs) | The `liquid-glass` feature identifies this renderer and its optical constant buffer to Cargo. It separates the shader build cache from other 0.3.0 patches. The shader build tracks all three added includes. The build checks the FXC reflection data in `quad_ps.cso` for `glass_optics`. A custom `GPUI_SHADERS_DIR` must hold unstripped shaders compiled from this revision. |
| [gpui_renderer_d3d11.rs](src/gpui_renderer_d3d11.rs) | Exports the new `glass` module. |
| [glass.rs](src/glass.rs) | Material encoding, optical tuning, texture lifetime and bounded copies. |
| [directx_renderer.rs](src/directx_renderer.rs) | Orders glass draws with previously painted content, unbinds the shader resource and rebuilds size-dependent resources when needed. |
| [shaders.hlsl](src/shaders.hlsl) | Adds glass parameters to `GlobalParams` and dispatches marked quads. |
| [glass.hlsl](src/glass.hlsl) | Layer materials, the two-surface light, menu optics, moving thumbs and local caption defocus. |
| [effects.hlsl](src/effects.hlsl) | Local blur, chroma and tint, and one refracting contour for a group of circular controls. |
| [loupe.hlsl](src/loupe.hlsl) | Four procedural scenes, an elevated lens with exterior-only shadow, refraction, dispersion and a symmetric blur kernel. |

## Frame order

GPUI stores solids and gradients in the same background structure. A solid carries an unused interpolation space. The combination of Oklab and a reserved hue (0.59375) identifies these materials. The saturation bucket carries the role. Fractional saturation and lightness can carry a normalized pointer. Opacity still goes through the regular pipeline. Borderless quads can carry extra shape data in the border color.

When a frame contains glass, preserve painter order so a later opaque quad cannot appear beneath an earlier lens. Draw the preceding range first. Copy only the current visible region plus the sampling margin from the window's render target into a reusable BGRA8 shader texture. Bind it for this draw and release the binding before the next copy. One texture costs roughly `4 × width × height` bytes per window in physical pixels. No CPU readback is part of ordinary painting.

GPUI can split one rounded shape into an interior and four masked strips. Adjacent disjoint pieces with identical geometry, background and shape data sample the same image. A free lens uses a single rectangle and its own signed distance field. Its elevation is encoded in lightness because the interior of a split quad loses the corner radii. The shadow is composited only outside the contour.

## Sampling limits

- Ordinary glass reads use a 24 physical pixel margin. The menu limits ray travel to 13 pixels and the most distant blur tap to 8.91. The selection thumb limits travel to 21 pixels and splits channels by at most 1.5. The frosted panel limits travel to 14 and its outer tap to 8.37. Each bound includes slack for bilinear filtering.
- Directional scroll edges use the middle lightness band of tag 4. The original top edge keeps its sampling and falloff. A side index and a hard/soft bit select orientation and falloff. The 7 × 7 separable weights reach at most 7.4 pixels from the sample on each axis.
- The local effect uses an ordinary material copy. Its rotationally symmetric tap disk is limited to a 20 pixel radius. The joined group caps ray travel at 15 pixels. Each of its four blur taps reaches at most 4 pixels further, and each chromatic tap is at most 1.5 pixels from the original ray. Both fit in the 24 pixel margin including the bilinear footprint. The two effects use otherwise unused lightness bands (0.4 to 0.6) of tags 1 and 2. The group's 12-point exterior is part of the quad and does not increase the sampling distance.
- The large free lens gets a 48 pixel margin. Travel is capped at 32, filter offsets at 10 and dispersion at 3. The channel taps use the original ray. The glass effect stays within the copied region even at maximum tuning.
- Scenes, the welcome background and the contact glow need no copy. When texture allocation fails, GPUI can draw the fallback colors. The app also honors the user's transparency and contrast preferences before drawing glass.
- The renderer takes a single optical snapshot per frame. Keep the last 16 bytes of the HLSL and Rust global buffers in identical order. See [Tuning](../../src/tuning.rs).

Run the [native checks](../../docs/verification.md) after editing either side. For a GPUI upgrade, compare against the new upstream renderer, revisit the quad splitting rules, update the exact dependency pins and rebuild the shaders together.
