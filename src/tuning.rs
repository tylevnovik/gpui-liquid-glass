//! The public tuning contract, in logical units at 1× DPI.
//! Invalid inputs normalize to the reference tuning. Limits also bound texture reads.
use gpui_kit::{App, Global, SpringConfig};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Optics {
    /// 0–2× edge travel. Zero leaves the ray at the sampling position.
    pub refraction: f32,
    /// Radius in logical pixels, 0–10. Capped in device pixels in the shader.
    pub blur: f32,
    /// 0–2× reflection strength.
    pub highlights: f32,
    /// 0–2× red/blue separation.
    pub dispersion: f32,
}

impl Default for Optics {
    fn default() -> Self {
        Self {
            refraction: 1.,
            blur: 3.,
            highlights: 1.,
            dispersion: 1.,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dynamics {
    /// Multiplier on the reference stiffness (0.4–2).
    pub stiffness: f32,
    /// Multiplier on the reference damping (0.45–2).
    pub damping: f32,
}

impl Default for Dynamics {
    fn default() -> Self {
        Self {
            stiffness: 1.,
            damping: 1.,
        }
    }
}

fn limit(value: f32, min: f32, max: f32, default: f32) -> f32 {
    if value.is_finite() {
        value.clamp(min, max)
    } else {
        default
    }
}
impl Dynamics {
    pub fn spring(self, base: SpringConfig) -> SpringConfig {
        let k = limit(self.stiffness, 0.4, 2., 1.);
        let c = limit(self.damping, 0.45, 2., 1.);
        SpringConfig::new(base.stiffness * k, base.damping * c, base.mass)
    }
}
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Tuning {
    pub optics: Optics,
    pub dynamics: Dynamics,
}
impl Global for Tuning {}

impl Tuning {
    pub fn current(cx: &App) -> Self {
        cx.try_global::<Self>().copied().unwrap_or_default()
    }
    pub fn normalized(self) -> Self {
        let o = self.optics;
        let d = self.dynamics;
        Self {
            optics: Optics {
                refraction: limit(o.refraction, 0., 2., 1.),
                blur: limit(o.blur, 0., 10., 3.),
                highlights: limit(o.highlights, 0., 2., 1.),
                dispersion: limit(o.dispersion, 0., 2., 1.),
            },
            dynamics: Dynamics {
                stiffness: limit(d.stiffness, 0.4, 2., 1.),
                damping: limit(d.damping, 0.45, 2., 1.),
            },
        }
    }

    /// Apply to all controls in the app. The renderer snapshots the values
    /// once per frame, before any quads are drawn.
    pub fn apply(self, cx: &mut App) {
        let t = self.normalized();
        #[cfg(windows)]
        {
            let o = t.optics;
            gpui_renderer_d3d11::glass::set_optics([
                o.refraction,
                o.blur,
                o.highlights,
                o.dispersion,
            ]);
        }
        cx.set_global(t);
        cx.refresh_windows();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_settings_do_not_reach_the_shader() {
        let input = Tuning {
            optics: Optics {
                blur: f32::NAN,
                refraction: f32::INFINITY,
                dispersion: 8.,
                highlights: -5.,
            },
            dynamics: Dynamics {
                stiffness: -1.,
                damping: f32::NAN,
            },
        };
        let t = input.normalized();
        assert_eq!(
            t.optics,
            Optics {
                refraction: 1.,
                blur: 3.,
                dispersion: 2.,
                highlights: 0.
            }
        );
        assert_eq!(
            t.dynamics,
            Dynamics {
                stiffness: 0.4,
                damping: 1.
            }
        );
        assert_eq!(t.normalized(), t);
    }
}
