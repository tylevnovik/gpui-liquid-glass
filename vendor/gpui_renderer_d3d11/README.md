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
| [glass/profile.rs](src/glass/profile.rs) | Test-only counters and same-scene pixel comparison under `test-support`. |
| [directx_renderer.rs](src/directx_renderer.rs) | Orders glass draws with previously painted content, unbinds the shader resource and rebuilds size-dependent resources when needed. |
| [shaders.hlsl](src/shaders.hlsl) | Adds glass parameters to `GlobalParams` and dispatches marked quads. |
| [glass.hlsl](src/glass.hlsl) | Layer materials, the two-surface light, menu optics, moving thumbs and local caption defocus. |
| [effects.hlsl](src/effects.hlsl) | Local blur, chroma and tint, and one refracting contour for a group of circular controls. |
| [loupe.hlsl](src/loupe.hlsl) | Four procedural scenes, an elevated lens with exterior-only shadow, refraction, dispersion and a symmetric blur kernel. |

## Frame order

GPUI stores solids and gradients in the same background structure. A solid carries an unused interpolation space. The combination of Oklab and a reserved hue (0.59375) identifies these materials. The saturation bucket carries the role. Fractional saturation and lightness can carry a normalized pointer. Opacity still goes through the regular pipeline. Borderless quads can carry extra shape data in the border color.

The frame classifier distinguishes ordinary GPUI, procedural-only and sampling passes. Preserve painter order when a frame contains glass so a future opaque quad cannot appear beneath an earlier lens. A scene, welcome field or contact glow alone needs no allocation. The first sampling pass creates a reusable BGRA8 texture of roughly `4 × width × height` bytes per window in physical pixels. It stays available when switching pages until resize or resource teardown. Ordinary painting keeps all reads on the GPU.

Copy only the visible part of a lens plus the sampling margin. Within one GPUI quad batch, keep draws in their original order. A later copy can happen before pending draws only if its entire read rectangle misses every pending clipped write, including ordinary quads. Round bounds outwards. Flush before any dependency or after the pending scan limit of 64 quads. A single draw can then use the shared texture for independent lenses and ordinary content. Release its binding before the next copy. Skip fully clipped lenses. Never cross a GPUI batch boundary.

GPUI can split one rounded shape into an interior and four masked strips. Adjacent disjoint pieces with identical geometry, background and shape data sample the same image. A free lens uses a single rectangle and its own signed distance field. Its elevation is encoded in lightness because the interior of a split quad loses the corner radii. The shadow is composited only outside the contour.

## Sampling limits

### Rounded surfaces and control feedback

GPUI retains a split quad's background on all pieces. `Material::rounded_background` encodes a radius in logical pixels as `(1 + clamp(radius, 0, 128)) / 129` in the unused horizontal coordinate of Regular, Sidebar and Frosted. The shader decodes it before clamping to half the shorter side. Zero retains the legacy profile. No buffer or scene layout changes. The contact glow and scroll edge use each quad's actual corner radii, including square seams. Their inner strips need no curved mask.

The hue ring shares the procedural Contact bucket (6) with lightness 0.5. It draws an antialiased annulus on one quad without a backdrop read. Pointer-driven contact uses the existing light and dark ranges. These changes preserve the sampling limits below.

### Footprints

- Each per-axis margin includes bilinear filtering in physical pixels. Regular, sidebar and sign-in surfaces use 20 for up to 14 pixels of travel plus 4 pixels of blur. Caption defocus uses 11 for a 9 pixel reach.
- The menu, selection thumb and frosted panel use 24. The menu limits travel to 13 pixels and the most distant blur tap to 8.91. The selection thumb limits travel to 21 and splits channels by at most 1.5. The frosted panel limits travel to 14 and its outer tap to 8.37.
- Scroll edges use a 10 pixel margin. The 7 × 7 weights reach at most 7.4 pixels from the sample on each axis. A side index and a hard/soft bit select orientation and falloff.
- The local effect uses 22 for a 20 pixel disk. Joined groups use 21 for 15 pixels of travel plus 4 for blur. Chromatic taps are at most 1.5 pixels from the original ray. The two effects use otherwise unused lightness bands (0.4 to 0.6) of tags 1 and 2. The group's 12-point exterior is part of the quad and does not increase the sampling distance.
- The large free lens gets a 48 pixel margin. Travel is capped at 32, filter offsets at 10 and dispersion at 3. The channel taps use the original ray. The glass effect stays within the copied region even at maximum tuning.
- Scenes, the welcome background and the contact glow need no copy. When texture allocation fails, GPUI can draw the fallback colors. The app also honors the user's transparency and contrast preferences before drawing glass.
- The renderer takes a single optical snapshot per frame. Keep the last 16 bytes of the HLSL and Rust global buffers in identical order. See [Tuning](../../src/tuning.rs).

Run the [native checks](../../docs/verification.md) after editing either side. For a GPUI upgrade, compare against the new upstream renderer, revisit the quad splitting rules, update the exact dependency pins and rebuild the shaders together.

Use [the cost probe](../../docs/performance.md) and set `GLASS_CHECK_BACKDROP=1` during a capture run to render each saved scene twice with the same pointer. The reference draws each lens separately and copies at least 24 pixels of margin (48 for the free lens). Every RGBA byte must match. The counter report covers sampled copy bytes and quad draws only. Clear the variable before timing.
