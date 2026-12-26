//! Reusable planes. Text and hit targets are always ordinary GPUI elements.
use crate::{Glass, Palette, Tabs, components::*};
use gpui_kit::{
    assets::IconName,
    component::input::{Input, InputState},
    prelude::*,
    *,
};

/// Layout defaults in logical pixels. The optical profile tracks these radii.
pub mod metrics {
    pub const GUTTER: f32 = 20.;
    pub const GAP: f32 = 12.;
    pub const ROW: f32 = 36.;
    pub const CONTROL: f32 = 32.;
    /// Margin around a resting selection. The interactive plane may lift
    /// outside it without changing the target underneath.
    pub const SEGMENT_INSET: f32 = 4.;
    pub const TAB_INSET: f32 = 5.;
    pub const LIST_RADIUS: f32 = 19.;
    pub const PANE_RADIUS: f32 = 23.;
    pub const CARD_RADIUS: f32 = 28.;
}

/// Files from the shell or encoded image bytes pasted by the user.
/// The application chooses which items to accept and how to read them.
#[derive(Debug, PartialEq, Eq)]
pub enum DropContent {
    Paths(ExternalPaths),
    Image(Image),
}

impl DropContent {
    /// Extract the first nonempty file list or image from an explicit paste.
    /// Never reads the clipboard or promotes arbitrary text to a file path.
    pub fn from_clipboard(item: ClipboardItem) -> Option<Self> {
        item.into_entries().find_map(|entry| match entry {
            ClipboardEntry::ExternalPaths(paths) if !paths.paths().is_empty() => {
                Some(Self::Paths(paths))
            }
            ClipboardEntry::Image(image) if !image.bytes().is_empty() => Some(Self::Image(image)),
            _ => None,
        })
    }
}

/// A drop target with a stable border and a release-only callback. Supply its
/// contents with `.child(...)` and offer an equivalent button or keyboard action.
/// Call [DropContent::from_clipboard] from the view's paste handler.
pub fn drop_zone(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    p: Palette,
    accept: impl Fn(&DropContent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    col()
        .id(id)
        .role(Role::Group)
        .aria_label(label.into())
        .rounded(p.radius(10., 20.))
        .border_2()
        .border_color(rgba(0))
        .drag_over::<ExternalPaths>(move |s, _, _, _| {
            s.bg(tint(p.blue, if p.dark { 36 } else { 18 }))
                .border_color(rgb(p.blue))
        })
        // GPUI 0.3.0 suppresses hover after keyboard input, including for
        // platform file drags. Restore pointer modality once on entry. Remove
        // this guard when the pinned GPUI includes zed-industries/gpui#323.
        .on_drag_move::<ExternalPaths>(|drag, w, cx| {
            if w.last_input_was_keyboard() {
                let event = drag.event.clone();
                w.defer(cx, move |w, cx| {
                    if cx.has_active_drag() && w.last_input_was_keyboard() {
                        w.dispatch_event(PlatformInput::MouseMove(event), cx);
                    }
                });
            }
        })
        .on_drop(move |paths: &ExternalPaths, w, cx| {
            if !paths.paths().is_empty() {
                accept(&DropContent::Paths(paths.clone()), w, cx);
            }
        })
}

/// A compact group of navigation and toolbar actions.
pub fn toolbar(p: Palette) -> Div {
    row()
        .h(px(42.))
        .flex_shrink_0()
        .gap(px(3.))
        .px(px(5.))
        .glass_surface(p, Glass::Regular, p.radius(9., 21.), p.sheet_fill())
        .shadow(p.floating_shadow(false))
}

/// A sidebar should flank an opaque, readable document.
pub fn sidebar(p: Palette) -> Div {
    col()
        .flex_shrink_0()
        .p(px(10.))
        .gap(px(metrics::GAP))
        .glass_surface(
            p,
            Glass::Sidebar,
            p.radius(10., metrics::PANE_RADIUS),
            p.sheet_fill(),
        )
        .shadow(p.floating_shadow(true))
}

/// A quiet base for a transient form or a compact, high-density overlay.
pub fn panel(p: Palette) -> Div {
    col()
        .p(px(metrics::GUTTER))
        .gap(px(metrics::GAP))
        .glass_surface(
            p,
            Glass::Frosted,
            p.radius(12., metrics::CARD_RADIUS),
            p.sheet_fill(),
        )
        .shadow(p.floating_shadow(true))
}

/// A vertical rail with an animated, draggable selection. Pass a single active item.
pub fn navigation<T: 'static>(
    id: &'static str,
    p: Palette,
    items: impl IntoIterator<Item = (IconName, &'static str, bool, T)>,
    select: impl Fn(&T, &mut Window, &mut App) + 'static,
) -> Tabs {
    let select = std::rc::Rc::new(select);
    let mut rail = Tabs::new(id, col().w_full().gap(px(3.))).vertical();
    for (i, (glyph, label, active, action)) in items.into_iter().enumerate() {
        let select = select.clone();
        rail.item(
            active,
            crate::WindowShell::entry(("entry", i), p, glyph, label, active, 1.),
            move |_, w, cx| select(&action, w, cx),
        );
    }
    rail
}

/// Retain the input entity in the owning view so that IME, undo and caret survive repaints.
pub fn search_field(p: Palette, field: &Entity<InputState>) -> Input {
    Input::new(field)
        .cleanable(true)
        .appearance(false)
        .h(px(34.))
        .px(px(11.))
        .gap(px(8.))
        .text_size(px(13.))
        .rounded(p.radius(6., 17.))
        .bg(p.control())
        .prefix(icon(IconName::Search, 16., p.muted))
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Scene {
    #[default]
    Tide,
    Sunset,
    Alpine,
    Grid,
}
impl Scene {
    pub const ALL: [Self; 4] = [Self::Tide, Self::Sunset, Self::Alpine, Self::Grid];
    pub fn name(self) -> &'static str {
        match self {
            Self::Tide => "Tide",
            Self::Sunset => "Sunset",
            Self::Alpine => "Alpine",
            Self::Grid => "Grid",
        }
    }
    /// Chinese display labels for the built-in procedural backgrounds.
    pub fn chinese_name(self) -> &'static str {
        match self {
            Self::Tide => "潮汐",
            Self::Sunset => "晚霞",
            Self::Alpine => "雪山",
            Self::Grid => "网格",
        }
    }
    /// Paint a procedural field into a GPUI background. No network or external image.
    pub fn background(self, p: Palette) -> Background {
        #[cfg(windows)]
        if p.glass {
            return gpui_renderer_d3d11::glass::scene(self as u8);
        }
        let color = match self {
            Self::Tide => 0x416de5,
            Self::Sunset => 0xb6375a,
            Self::Alpine => 0x397cd9,
            Self::Grid => 0x192f57,
        };
        rgb(color).into()
    }
}

/// An independently sized optical surface. Add as the first child of a
/// relative container, then place sharp controls above it. Rounding and frost
/// range from zero to one. Refresh on pointer movement for live highlights.
pub fn lens(p: Palette, rounding: f32, frost: f32) -> impl IntoElement {
    elevated_lens(p, rounding, frost, 0.)
}

/// Free lens with an exterior shadow, in logical pixels. Conventional filled
/// box shadows darken the texture before refraction. The shader masks this
/// shadow to the exterior instead. Use 0 to 12 for the elevation.
pub fn elevated_lens(p: Palette, rounding: f32, frost: f32, elevation: f32) -> impl IntoElement {
    let padding = px(if elevation.is_finite() {
        4. * elevation.clamp(0., 12.)
    } else {
        0.
    });
    canvas(
        |_, _, _| (),
        move |bounds, _, w, _| {
            let half = bounds.size.width.min(bounds.size.height) * 0.5;
            let rounding = if rounding.is_finite() {
                rounding.clamp(0., 1.)
            } else {
                1.
            };
            let frost = if frost.is_finite() {
                frost.clamp(0., 1.)
            } else {
                0.
            };
            #[cfg(windows)]
            if p.glass {
                let at = w.mouse_position() - bounds.origin;
                let shape = Hsla {
                    h: rounding,
                    s: frost,
                    l: (at.x / bounds.size.width.max(px(1.))).clamp(0., 1.),
                    a: (at.y / bounds.size.height.max(px(1.))).clamp(0., 1.),
                };
                w.paint_quad(
                    // Let one rectangular quad carry both halo and lens. GPUI
                    // clears the corner radii of a split quad's interior.
                    fill(
                        bounds.dilate(padding),
                        gpui_renderer_d3d11::glass::lens(p.dark, padding.into()),
                    )
                    .border_color(shape),
                );
                return;
            }
            let _ = frost;
            w.paint_quad(fill(bounds, rgb(p.sheet)).corner_radii(half * rounding));
        },
    )
    .absolute()
    .inset_0()
}

#[cfg(test)]
mod tests {
    use super::DropContent;
    use gpui_kit::{ClipboardEntry, ClipboardItem, ExternalPaths, Image, ImageFormat};

    #[test]
    fn text_and_empty_payloads_are_not_file_imports() {
        let mut item = ClipboardItem::new_string("sample.png".into());
        item.entries
            .push(ClipboardEntry::ExternalPaths(ExternalPaths::default()));
        item.entries.push(ClipboardEntry::Image(Image::from_bytes(
            ImageFormat::Png,
            vec![],
        )));
        assert_eq!(DropContent::from_clipboard(item), None);
    }

    #[test]
    fn one_paste_selects_one_payload_without_losing_paths() {
        let paths = ExternalPaths(vec!["one.png".into(), "two.jpg".into()].into());
        let image = Image::from_bytes(ImageFormat::Png, vec![1, 2, 3]);
        let mut item = ClipboardItem::new_string("fallback".into());
        item.entries
            .push(ClipboardEntry::ExternalPaths(paths.clone()));
        item.entries.push(ClipboardEntry::Image(image.clone()));
        assert_eq!(
            DropContent::from_clipboard(item),
            Some(DropContent::Paths(paths))
        );
        assert_eq!(
            DropContent::from_clipboard(ClipboardItem::new_image(&image)),
            Some(DropContent::Image(image))
        );
    }
}
