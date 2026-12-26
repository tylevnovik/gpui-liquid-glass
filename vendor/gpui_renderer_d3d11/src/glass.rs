//! GPUI Liquid Glass — bounded, same-window D3D11 backdrop reads for GPUI 0.3.0.
//! No desktop capture, staging texture or CPU readback in this path.
use gpui::{Background, ColorSpace, Hsla, Quad, solid_background};
#[cfg(feature = "test-support")]
pub mod profile;
use windows::Win32::{
    Foundation::{HWND, POINT},
    Graphics::{
        Direct3D11::*,
        Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC},
        Gdi::ScreenToClient,
    },
    UI::{HiDpi::GetDpiForWindow, WindowsAndMessaging::GetCursorPos},
};

/// Values encoded in the solid's saturation for glass.hlsl. All colors remain
/// valid HSLA, so ordinary GPUI painters show a legible fallback. A color space
/// on a solid is otherwise unused (only gradients interpolate). Reserving this
/// combination keeps opacity, clipping and GPUI's public scene ABI intact.
#[repr(u8)]
#[derive(Clone, Copy)]
pub enum Material {
    Welcome = 0,
    Regular = 1,
    Sidebar = 2,
    Lift = 3,
    ScrollEdge = 4,
    SignIn = 5,
    Contact = 6,
    Frosted = 7,
    Menu = 8,
}
const HUE: f32 = 0.59375;
impl Material {
    pub fn background(self, dark: bool) -> Background {
        self.fill(dark, [0., 0.])
    }

    /// GPUI resets the corner radii on the interior of a rounded quad. The
    /// background survives on all five pieces. For non-directional surfaces
    /// carry the logical radius in the unused x channel, reserving zero for
    /// the original material default. No change to the scene or buffer ABI.
    pub fn rounded_background(self, dark: bool, radius: f32) -> Background {
        if matches!(self, Self::Regular | Self::Sidebar | Self::Frosted) && radius.is_finite() {
            self.fill(dark, [(1. + radius.clamp(0., 128.)) / 129., 0.])
        } else {
            self.background(dark)
        }
    }

    /// Post-process the button label, using the menu's x channel for blur.
    /// Lightness 0.5 is outside both pointer ranges. Keep the quad almost
    /// transparent if the renderer can't sample the current frame.
    pub fn menu_label_blur(softness: f32) -> Background {
        solid_background(Hsla {
            h: HUE,
            s: 1. - 0.05 * softness.clamp(0., 1.),
            l: 0.5,
            a: 1. / 255.,
        })
        .color_space(ColorSpace::Oklab)
    }

    /// Encode the window-local light in the unused fraction of the material
    /// tag. Both panes see the same eased pointer, including in hidden windows.
    /// The saturation stays within 0.4 of the integer when multiplied by 8.
    pub fn lit_background(self, dark: bool, light: [f32; 2]) -> Background {
        debug_assert!(matches!(
            self,
            Self::Welcome | Self::SignIn | Self::Lift | Self::Contact | Self::Menu
        ));
        self.fill(dark, light)
    }

    fn fill(self, dark: bool, light: [f32; 2]) -> Background {
        solid_background(Hsla {
            h: HUE,
            // Menu occupies the top of the saturation range. Store its
            // horizontal coordinate towards zero so the tag stays in gamut.
            s: self as u8 as f32 / 8.
                + if matches!(self, Self::Menu) {
                    -0.05
                } else {
                    0.05
                } * light[0].clamp(0., 1.),
            l: (if dark { 0.16 } else { 0.95 }) - 0.1 * light[1].clamp(0., 1.),
            a: 1.,
        })
        .color_space(ColorSpace::Oklab)
    }
}
// Optical multipliers for the current process. One coherent snapshot per
// frame, never per primitive. The 16 bytes match glass_optics in shaders.hlsl.
static OPTICS: parking_lot::RwLock<[f32; 4]> = parking_lot::RwLock::new([1., 3., 1., 1.]);

pub fn set_optics(mut values: [f32; 4]) {
    for (v, (limit, default)) in values
        .iter_mut()
        .zip([(2., 1.), (10., 3.), (2., 1.), (2., 1.)])
    {
        *v = if v.is_finite() {
            v.clamp(0., limit)
        } else {
            default
        };
    }
    *OPTICS.write() = values;
}
pub(crate) fn optics() -> [f32; 4] {
    *OPTICS.read()
}

/// Lightness in the range 0.41–0.45 or 0.55–0.59 distinguishes a free
/// lens from the moving selection thumb and carries its shadow padding.
pub fn lens(dark: bool, padding: f32) -> Background {
    let shadow = padding.clamp(0., 48.) / 1200.;
    solid_background(Hsla {
        h: HUE,
        s: 0.375,
        l: if dark { 0.45 - shadow } else { 0.55 + shadow },
        a: 1.,
    })
    .color_space(ColorSpace::Oklab)
}
/// Local blur in logical points, plus a luminance-preserving chroma gain.
/// These intermediate lightness values never identify a standard pane.
pub fn effect(radius: f32, saturation: f32) -> Background {
    solid_background(Hsla {
        h: HUE,
        s: 0.125 + 0.05 * radius.clamp(0., 20.) / 20.,
        l: 0.425 + 0.075 * saturation.clamp(0., 2.),
        a: 1.,
    })
    .color_space(ColorSpace::Oklab)
}

/// Directional scroll edge. 0..=3 stand for top, bottom, left and right.
/// The optional hard edge keeps the same blur up to its boundary.
pub fn scroll_edge(side: u8, hard: bool) -> Background {
    solid_background(Hsla {
        h: HUE,
        s: 0.5 + 0.0125 * side.min(3) as f32,
        l: if hard { 0.55 } else { 0.45 },
        a: 1.,
    })
    .color_space(ColorSpace::Oklab)
}

/// Merged circular controls. Position and count travel on a borderless quad.
pub fn group(dark: bool, spacing: f32) -> Background {
    solid_background(Hsla {
        h: HUE,
        s: 0.25 + 0.05 * spacing.clamp(0., 40.) / 40.,
        l: if dark { 0.45 } else { 0.55 },
        a: 1.,
    })
    .color_space(ColorSpace::Oklab)
}

/// A continuous hue wheel on a single, non-sampling quad. The contact
/// material uses L = 0.06–0.16 or 0.85–0.95, leaving 0.5 for this ring.
pub fn hue_ring() -> Background {
    solid_background(Hsla {
        h: HUE,
        s: 0.75,
        l: 0.5,
        a: 1.,
    })
    .color_space(ColorSpace::Oklab)
}

/// A non-sampling scene behind the glass, with local coordinates for thumbnails.
pub fn scene(index: u8) -> Background {
    solid_background(Hsla {
        h: HUE,
        s: f32::from(index.min(3)) * 0.0125,
        l: 0.5,
        a: 1.,
    })
    .color_space(ColorSpace::Oklab)
}

/// None is an ordinary quad, zero is a procedural field with no scene read.
/// Limits are per axis in device pixels, including bilinear filtering.
pub(crate) fn margin(q: &Quad) -> Option<f32> {
    let c = q.background.as_solid()?;
    if c.h != HUE || q.background != solid_background(c).color_space(ColorSpace::Oklab) {
        return None;
    }
    let special = c.l > 0.4 && c.l < 0.6;
    Some(match (c.s * 8.).round_ties_even() as u8 {
        0 | 6 => 0.,            // scene, welcome, hue ring or contact
        1 if special => 22.,    // local disk, radius <= 20
        2 if special => 21.,    // group, 15 + 4
        1 | 2 | 5 => 20.,       // regular, sidebar or sign-in, 14 + 4
        3 if special => 48.,    // free lens, 32 + 10
        4 => 10.,               // scroll edge, 5.36 * 1.38
        8 if c.l == 0.5 => 11., // defocused caption, 2 * 4.5
        _ => 24.,               // thumb, frosted panel or menu
    })
}

pub(crate) enum Pass {
    Plain,
    Procedural,
    Sampled,
}

pub(crate) fn pass(quads: &[Quad]) -> Pass {
    let mut pass = Pass::Plain;
    for margin in quads.iter().filter_map(margin) {
        if margin > 0. {
            return Pass::Sampled;
        }
        pass = Pass::Procedural;
    }
    pass
}

/// A copy can move ahead of unsubmitted quads only if none can write a
/// pixel it will read. Round outwards for fractional masks. Bound the scan
/// on large batches, falling back to an earlier flush rather than guessing.
pub(crate) fn independent(pending: &[Quad], read: &D3D11_BOX) -> bool {
    pending.len() <= 64
        && pending.iter().all(|q| {
            let b = q.bounds.intersect(&q.content_mask.bounds);
            b.right().0.ceil() <= read.left as f32
                || b.bottom().0.ceil() <= read.top as f32
                || b.left().0.floor() >= read.right as f32
                || b.top().0.floor() >= read.bottom as f32
        })
}

pub(crate) fn params(hwnd: HWND, enabled: bool) -> [f32; 4] {
    if !enabled {
        return [0.; 4];
    }
    let mut p = POINT::default();
    // SAFETY: hwnd is the window whose target is currently being painted. Query
    // only at draw time; pointer motion never starts an animation loop here.
    unsafe {
        if GetCursorPos(&mut p).is_err() || !ScreenToClient(hwnd, &mut p).as_bool() {
            p = POINT { x: -4096, y: -4096 };
        }
        [
            p.x as f32,
            p.y as f32,
            (GetDpiForWindow(hwnd) as f32 / 96.).clamp(1., 4.),
            1.,
        ]
    }
}

#[derive(Default)]
pub(crate) enum Backdrop {
    #[default]
    Empty,
    Unavailable,
    Ready {
        texture: ID3D11Texture2D,
        view: Option<ID3D11ShaderResourceView>,
        width: u32,
        height: u32,
    },
}

impl Backdrop {
    pub(crate) fn prepare(&mut self, device: &ID3D11Device, width: u32, height: u32) -> bool {
        if matches!(self, Self::Empty) {
            *self = Self::new(device, width, height).unwrap_or_else(|error| {
                log::warn!("Using solid GPUI fills until resize: {error}");
                Self::Unavailable
            });
        }
        matches!(self, Self::Ready { .. })
    }
    fn new(device: &ID3D11Device, width: u32, height: u32) -> anyhow::Result<Self> {
        let desc = D3D11_TEXTURE2D_DESC {
            Width: width,
            Height: height,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
            ..Default::default()
        };
        let mut texture = None;
        let mut view = None;
        // SAFETY: both resources use the target's device, BGRA format and size.
        unsafe {
            device.CreateTexture2D(&desc, None, Some(&mut texture))?;
            let texture = texture.ok_or_else(|| anyhow::anyhow!("missing lens texture"))?;
            device.CreateShaderResourceView(&texture, None, Some(&mut view))?;
            anyhow::ensure!(view.is_some(), "missing lens view");
            Ok(Self::Ready {
                texture,
                view,
                width,
                height,
            })
        }
    }

    pub(crate) fn region(&self, q: &Quad, halo: f32) -> Option<D3D11_BOX> {
        let Self::Ready { width, height, .. } = self else {
            return None;
        };
        let b = q.bounds.intersect(&q.content_mask.bounds);
        if b.size.width.0 <= 0.
            || b.size.height.0 <= 0.
            || b.right().0 <= 0.
            || b.bottom().0 <= 0.
            || b.left().0 >= *width as f32
            || b.top().0 >= *height as f32
        {
            return None;
        }
        let region = D3D11_BOX {
            left: (b.origin.x.0.floor() - halo).max(0.) as u32,
            top: (b.origin.y.0.floor() - halo).max(0.) as u32,
            right: ((b.right().0.ceil() + halo) as u32).min(*width),
            bottom: ((b.bottom().0.ceil() + halo) as u32).min(*height),
            front: 0,
            back: 1,
        };
        if region.left >= region.right || region.top >= region.bottom {
            return None;
        }
        Some(region)
    }

    pub(crate) fn capture(
        &self,
        context: &ID3D11DeviceContext,
        source: &ID3D11Texture2D,
        region: D3D11_BOX,
    ) -> anyhow::Result<&Option<ID3D11ShaderResourceView>> {
        let Self::Ready { texture, view, .. } = self else {
            anyhow::bail!("unprepared glass backdrop")
        };
        #[cfg(feature = "test-support")]
        profile::copy(&region);
        // SAFETY: same device, size and format, separate resources, checked
        // non-empty region. draw_range_with_texture unbinds the SRV after use.
        unsafe {
            context.CopySubresourceRegion(
                texture,
                0,
                region.left,
                region.top,
                0,
                source,
                0,
                Some(&region),
            );
        }
        Ok(view)
    }
}
