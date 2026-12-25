//! GPUI Liquid Glass — bounded, same-window D3D11 backdrop reads for GPUI 0.3.0.
//! No desktop capture, staging texture or CPU readback in this path.
use gpui::{Background, ColorSpace, Hsla, Quad, solid_background};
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
pub fn scroll_edge(side:u8, hard:bool)->Background{
    solid_background(Hsla{
        h:HUE,s:0.5+0.0125*side.min(3)as f32,
        l:if hard{0.55}else{0.45},a:1.,
    }).color_space(ColorSpace::Oklab)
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

pub(crate) fn is_material(q: &Quad) -> bool {
    q.background.as_solid().is_some_and(|c| {
        c.h == HUE && q.background == solid_background(c).color_space(ColorSpace::Oklab)
    })
}
pub(crate) fn is_lens(q: &Quad) -> bool {
    // The welcome field and contact highlight are procedural. Neither
    // samples the scene, so they never need a backdrop copy.
    is_material(q)
        && q.background
            .as_solid()
            .is_some_and(|c| (0.0625..0.6875).contains(&c.s) || c.s >= 0.8125)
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

    pub(crate) fn capture(
        &self,
        context: &ID3D11DeviceContext,
        source: &ID3D11Texture2D,
        q: &Quad,
    ) -> Option<&Option<ID3D11ShaderResourceView>> {
        let Self::Ready {
            texture,
            view,
            width,
            height,
        } = self
        else {
            return None;
        };
        let b = q.bounds.intersect(&q.content_mask.bounds);
        if b.size.width.0 <= 0. || b.size.height.0 <= 0. {
            return None;
        }
        // The loupe is allowed a 32px optical displacement, 10px filter and
        // 3px channel split. All other materials keep their original footprint.
        let halo = if q
            .background
            .as_solid()
            .is_some_and(|c| c.s == 0.375 && (0.4..0.6).contains(&c.l))
        {
            48.
        } else {
            24.
        };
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
        Some(view)
    }
}
