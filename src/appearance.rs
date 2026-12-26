//! System theme, contrast, motion and material fallbacks. Preferences live in memory.
use gpui_kit::{
    component::{ActiveTheme as _, Theme, ThemeMode},
    *,
};

#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "lowercase")
)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    System,
    Light,
    Dark,
}

#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "lowercase")
)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Surface {
    #[default]
    Glass,
    Mica,
    Solid,
}

#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "lowercase")
)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Motion {
    #[default]
    System,
    Full,
    Reduced,
}

impl Motion {
    fn reduced(self, system_enabled: bool) -> bool {
        match self {
            Self::System => !system_enabled,
            Self::Full => false,
            Self::Reduced => true,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Desktop {
    pub mode: Mode,
    pub surface: Surface,
    pub motion: Motion,
    pub glass: bool,
    pub can_glass: bool,
    pub mica: bool,
    pub accent: u32,
    pub reason: Option<&'static str>,
    solid_only: bool,
}
impl Global for Desktop {}

pub fn current(cx: &App) -> Desktop {
    *cx.global::<Desktop>()
}

#[derive(Default, Clone, Copy, Debug)]
pub struct Settings {
    pub mode: Mode,
    pub surface: Surface,
    pub motion: Motion,
}

/// Call once after gpui_kit::init, when the first window is ready.
pub fn install(w: &mut Window, cx: &mut App, settings: Settings) {
    let solid_only = matches!(
        std::env::var("GPUI_DISABLE_DIRECT_COMPOSITION").as_deref(),
        Ok("1" | "true")
    );
    cx.set_global(Desktop {
        mode: settings.mode,
        surface: settings.surface,
        motion: settings.motion,
        glass: false,
        can_glass: false,
        mica: false,
        accent: 0x0067c0,
        reason: None,
        solid_only,
    });
    sync_motion(cx);
    refresh(w, cx);
    w.observe_window_appearance(refresh).detach();
}
pub fn sync_motion(cx: &mut App) {
    #[cfg(windows)]
    let enabled = windows::UI::ViewManagement::UISettings::new()
        .and_then(|ui| ui.AnimationsEnabled())
        .unwrap_or(true);
    #[cfg(not(windows))]
    let enabled = true;
    cx.set_reduce_motion(current(cx).motion.reduced(enabled));
}

pub fn set_motion(motion: Motion, w: &mut Window, cx: &mut App) {
    let d = cx.global_mut::<Desktop>();
    d.motion = motion;
    sync_motion(cx);
    w.refresh();
}

pub fn set_mode(mode: Mode, w: &mut Window, cx: &mut App) {
    cx.global_mut::<Desktop>().mode = mode;
    refresh(w, cx);
}
pub fn flip(w: &mut Window, cx: &mut App) {
    let next = if cx.theme().is_dark() {
        Mode::Light
    } else {
        Mode::Dark
    };
    set_mode(next, w, cx);
}
pub fn set_material(surface: Surface, w: &mut Window, cx: &mut App) {
    cx.global_mut::<Desktop>().surface = surface;
    refresh(w, cx);
}

pub fn interface_font(cx: &App) -> &'static str {
    static FAMILY: std::sync::OnceLock<&str> = std::sync::OnceLock::new();
    FAMILY.get_or_init(|| {
        let names = cx.text_system().all_font_names();
        [
            "Segoe UI Variable Text",
            "Segoe UI Variable",
            "Segoe UI",
            "Inter",
        ]
        .into_iter()
        .find(|family| names.iter().any(|name| name == family))
        .unwrap_or("Arial")
    })
}

fn refresh(w: &mut Window, cx: &mut App) {
    let mut desktop = current(cx);
    let mode = match desktop.mode {
        Mode::System => ThemeMode::from(w.appearance()),
        Mode::Light => ThemeMode::Light,
        Mode::Dark => ThemeMode::Dark,
    };
    let dark = mode == ThemeMode::Dark;
    let use_mica = desktop.surface == Surface::Mica && !desktop.solid_only;
    let (accent, reason, effects_enabled) = platform::configure(w, dark, use_mica);
    desktop.can_glass = !desktop.solid_only && effects_enabled;
    desktop.glass = desktop.surface == Surface::Glass && desktop.can_glass;
    desktop.reason = if desktop.solid_only {
        Some("DirectComposition is disabled")
    } else {
        reason
    };
    desktop.mica = use_mica && desktop.reason.is_none();
    desktop.accent = accessible_accent(accent, dark);
    cx.set_global(desktop);
    // Subpixel fringes move with a refracted glyph. Use a single coverage
    // channel for this surface, including when rendering to an offscreen target.
    cx.set_text_rendering_mode(if desktop.glass {
        TextRenderingMode::Grayscale
    } else {
        TextRenderingMode::PlatformDefault
    });
    let typeface = interface_font(cx);
    Theme::change(mode, Some(w), cx);
    Theme::update(cx, |theme| {
        theme.colors.primary = rgb(desktop.accent).into();
        theme.colors.primary_foreground = rgb(if dark { 0x081117 } else { 0xffffff }).into();
        theme.colors.ring = rgb(desktop.accent).into();
        theme.colors.input = rgb(if dark { 0x969ba6 } else { 0x777e88 }).into();
        theme.colors.muted_foreground = rgb(if dark { 0xcdd1d9 } else { 0x525964 }).into();
        theme.colors.background = rgb(if dark { 0x35373d } else { 0xfdfdfd }).into();
        theme.colors.popover = rgb(if dark { 0x303238 } else { 0xfcfcfc }).into();
        theme.colors.popover_foreground = rgb(if dark { 0xf4f4f4 } else { 0x1a1a1a }).into();
        theme.colors.foreground = rgb(if dark { 0xf3f3f3 } else { 0x1a1a1a }).into();
        theme.radius = px(if desktop.glass { 12. } else { 5. });
        if desktop.glass {
            theme.font_family = typeface.into();
            theme.colors.input = rgb(if dark { 0x4c4c51 } else { 0xd4d4da }).into();
            theme.colors.background = rgb(if dark { 0x29292d } else { 0xf9f9fb }).into();
            theme.colors.muted_foreground = rgb(if dark { 0xb0b0b8 } else { 0x6a6a72 }).into();
            theme.colors.ring = rgb(if dark { 0x58a8ff } else { 0x0073e6 }).into();
        }
    });
    #[cfg(feature = "capture")]
    println!(
        "window theme={mode:?} glass={} mica={} reason={:?} accent=#{:06x} motion={:?} reduced={}",
        desktop.glass,
        desktop.mica,
        desktop.reason,
        desktop.accent,
        desktop.motion,
        cx.reduce_motion()
    );
}

// System accents can be very pale or nearly black. Adjust only the lightness
// until both normal links and text on accent buttons have enough contrast.
fn luminance(color: u32) -> f64 {
    let linear = |shift: u32| {
        let c = f64::from((color >> shift) & 255) / 255.;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(16) + 0.7152 * linear(8) + 0.0722 * linear(0)
}
fn accessible_accent(color: Option<u32>, dark: bool) -> u32 {
    let mut rgb = color.unwrap_or(if dark { 0x60cdff } else { 0x0067c0 });
    let bg = luminance(if dark { 0x454851 } else { 0xdce0e6 });
    for _ in 0..40 {
        let fg = luminance(rgb);
        let ratio = if dark {
            (fg + 0.05) / (bg + 0.05)
        } else {
            (bg + 0.05) / (fg + 0.05)
        };
        if ratio >= 4.5 {
            return rgb;
        }
        let convert = |shift: u32| {
            let channel = (rgb >> shift) & 255;
            (if dark {
                channel + (255 - channel).div_ceil(12)
            } else {
                channel * 11 / 12
            }) << shift
        };
        rgb = convert(16) | convert(8) | convert(0);
    }
    if dark { 0x60cdff } else { 0x005fb8 }
}

#[cfg(target_os = "windows")]
mod platform {
    use gpui_kit::{Window, WindowBackgroundAppearance};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows::{
        UI::ViewManagement::{AccessibilitySettings, UIColorType, UISettings},
        Wdk::System::SystemServices::RtlGetVersion,
        Win32::{
            Foundation::HWND,
            Graphics::Dwm::{
                DWMSBT_MAINWINDOW, DWMSBT_NONE, DWMWA_SYSTEMBACKDROP_TYPE,
                DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWINDOWATTRIBUTE, DwmGetWindowAttribute,
                DwmSetWindowAttribute,
            },
            System::SystemInformation::OSVERSIONINFOW,
        },
    };
    fn hwnd(w: &Window) -> Option<HWND> {
        match HasWindowHandle::window_handle(w).ok()?.as_raw() {
            RawWindowHandle::Win32(raw) => Some(HWND(raw.hwnd.get() as *mut _)),
            _ => None,
        }
    }
    fn system_build() -> u32 {
        let mut info = OSVERSIONINFOW {
            dwOSVersionInfoSize: size_of::<OSVERSIONINFOW>() as u32,
            ..Default::default()
        };
        // SAFETY: the structure is initialized, sized and exclusively borrowed for this call.
        if unsafe { RtlGetVersion(&mut info) }.is_ok() {
            info.dwBuildNumber
        } else {
            0
        }
    }
    fn set(hwnd: HWND, key: DWMWINDOWATTRIBUTE, value: i32) -> bool {
        // SAFETY: both attributes used here take a single 32-bit value; hwnd is the live GPUI window.
        unsafe {
            DwmSetWindowAttribute(
                hwnd,
                key,
                std::ptr::from_ref(&value).cast(),
                size_of::<i32>() as u32,
            )
        }
        .is_ok()
    }
    fn read(hwnd: HWND, key: DWMWINDOWATTRIBUTE) -> Option<i32> {
        let mut value = 0i32;
        // SAFETY: the queried attribute writes an i32 into this local for the duration of the call.
        unsafe {
            DwmGetWindowAttribute(
                hwnd,
                key,
                std::ptr::from_mut(&mut value).cast(),
                size_of::<i32>() as u32,
            )
        }
        .ok()
        .map(|_| value)
    }
    pub(super) fn configure(
        w: &Window,
        dark: bool,
        wanted: bool,
    ) -> (Option<u32>, Option<&'static str>, bool) {
        let settings = UISettings::new().ok();
        let accent = settings
            .as_ref()
            .and_then(|ui| {
                ui.GetColorValue(if dark {
                    UIColorType::AccentLight2
                } else {
                    UIColorType::AccentDark1
                })
                .ok()
            })
            .map(|c| u32::from_be_bytes([0, c.R, c.G, c.B]));
        let Some(hwnd) = hwnd(w) else {
            return (accent, Some("Window unavailable"), false);
        };
        let build = system_build();
        if build >= 22000 {
            set(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, dark.into());
        }
        let system_block = if AccessibilitySettings::new()
            .and_then(|s| s.HighContrast())
            .unwrap_or(false)
        {
            Some("High contrast enabled")
        } else if settings
            .as_ref()
            .and_then(|ui| ui.AdvancedEffectsEnabled().ok())
            == Some(false)
        {
            Some("System transparency disabled")
        } else {
            None
        };
        // A missing DWM Mica backend does not disable in-window D3D11 glass.
        let reason = if !wanted || system_block.is_some() {
            system_block
        } else if build < 22621 {
            Some("Mica unavailable on this version of Windows")
        } else {
            w.set_background_appearance(WindowBackgroundAppearance::MicaBackdrop);
            let result = read(hwnd, DWMWA_SYSTEMBACKDROP_TYPE);
            // The GPUI setter returns no HRESULT. Some DWM versions do not
            // support query-back, so also accept an explicit successful set.
            let confirmed = match result {
                Some(v) => v == DWMSBT_MAINWINDOW.0,
                None => set(hwnd, DWMWA_SYSTEMBACKDROP_TYPE, DWMSBT_MAINWINDOW.0),
            };
            #[cfg(feature = "capture")]
            println!(
                "DWM build={build} backdrop={result:?} dark={:?}",
                read(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE)
            );
            (!confirmed).then_some("Mica unavailable")
        };
        if !wanted || reason.is_some() {
            if build >= 22621 {
                set(hwnd, DWMWA_SYSTEMBACKDROP_TYPE, DWMSBT_NONE.0);
            }
            w.set_background_appearance(WindowBackgroundAppearance::Opaque);
        }
        (accent, reason, system_block.is_none())
    }
}
#[cfg(not(target_os = "windows"))]
mod platform {
    pub(super) fn configure(
        _: &gpui_kit::Window,
        _: bool,
        _: bool,
    ) -> (Option<u32>, Option<&'static str>, bool) {
        (None, Some("Using solid fallback on this platform"), false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[::core::prelude::v1::test]
    fn only_system_motion_tracks_the_desktop() {
        for enabled in [true, false] {
            assert_eq!(Motion::System.reduced(enabled), !enabled);
            assert!(!Motion::Full.reduced(enabled));
            assert!(Motion::Reduced.reduced(enabled));
        }
    }
    #[::core::prelude::v1::test]
    fn solid_sheets_are_opaque_over_any_document() {
        use crate::components::Palette;
        for dark in [false, true] {
            let p = Palette::new(dark, false, accessible_accent(None, dark));
            assert_eq!(p.sheet_fill(), rgb(p.sheet));
            assert_eq!(
                rgb(0).blend(p.sheet_fill()),
                rgb(0xffffff).blend(p.sheet_fill())
            );
            let mica = Palette::new(dark, true, accessible_accent(None, dark));
            assert!(mica.sheet_fill().a < 1.);
        }
    }

    #[::core::prelude::v1::test]
    fn readable_across_window_materials() {
        use crate::components::Palette;
        for dark in [false, true] {
            let mut minimum: f64 = 21.;
            let check = |fg, bg: Rgba| {
                let a = luminance(fg);
                let b = luminance(u32::from(bg) >> 8);
                let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
                assert!(ratio >= 4.5, "#{fg:06x} on {bg:?}: {ratio}");
                ratio
            };
            for mica in [false, true] {
                let p = Palette::new(dark, mica, accessible_accent(None, dark));
                for under in [0, 0xffffff] {
                    let frame = rgb(under).blend(p.base());
                    let card = frame.blend(p.sheet_fill());
                    for bg in [
                        frame,
                        card,
                        card.blend(p.control()),
                        rgb(p.soft),
                        rgb(p.selected),
                        rgb(p.hover),
                    ] {
                        for label in [p.ink, p.muted, p.faint, p.blue, p.plus, p.minus, p.amber] {
                            minimum = minimum.min(check(label, bg));
                        }
                        minimum = minimum.min(check(p.on_accent(), bg.blend(p.accent_hover())));
                    }
                }
            }
            println!("dark={dark} minimum contrast {minimum:.2}");
        }
    }

    #[::core::prelude::v1::test]
    fn system_accent_is_readable_in_both_modes() {
        for color in [
            0, 0x010101, 0xffffff, 0xb9ddff, 0xff9900, 0x0067c0, 0x606060, 0x00ff00,
        ] {
            let light = luminance(accessible_accent(Some(color), false));
            let dark = luminance(accessible_accent(Some(color), true));
            assert!((luminance(0xdce0e6) + 0.05) / (light + 0.05) >= 4.5);
            assert!((dark + 0.05) / (luminance(0x454851) + 0.05) >= 4.5);
        }
    }
}
