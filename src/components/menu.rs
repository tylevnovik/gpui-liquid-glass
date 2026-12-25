//! One material for the source and the expanded menu. Drop shadows stay in
//! GPUI's shadow pass. Transmitted light is read from the current D3D target.
use super::*;
use crate::motion::menu::Frame;

pub(crate) fn shadow(p: Palette, f: Frame) -> Vec<BoxShadow> {
    let lift = (f.depth + f.speed.abs() * 0.22).min(1.12);
    let contact = if p.dark { 61. } else { 25. };
    let ambient = if p.dark { 105. } else { 36. };
    vec![
        BoxShadow::new(
            px(0.),
            px(0.6 + lift),
            tint(0x0b0e18, (contact * (0.22 + lift * 0.78)) as u8).into(),
        )
        .blur_radius(px(2. + 4. * lift)),
        BoxShadow::new(
            px(0.),
            px(1. + 8. * lift),
            tint(0x111628, (ambient * lift) as u8).into(),
        )
        .blur_radius(px(5. + 22. * lift)),
    ]
}

pub(crate) fn radius(f: Frame) -> Pixels {
    px(15.5 + f.depth * 6.5 + f.speed.abs() * 13.)
}

/// Painted after the returning caption, inside the bevel. Only the few
/// frames where the caption is coming into focus need this extra pass.
#[cfg(windows)]
pub(crate) fn label_blur(softness: f32) -> Div {
    div()
        .absolute()
        .left(px(7.))
        .right(px(7.))
        .top(px(4.))
        .bottom(px(4.))
        .bg(Glass::menu_label_blur(softness))
}

pub(crate) fn surface(p: Palette, f: Frame, pressure: f32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, w, _cx| {
            let at = w.mouse_position();
            let size = w.viewport_size();
            let light = [
                at.x / size.width.max(px(1.)),
                at.y / size.height.max(px(1.)),
            ];
            // This borderless quad carries the modal state once for the
            // entire surface. GPUI may split it into several clipped strips.
            let optics = Hsla {
                h: f.depth,
                s: 0.5 + 0.5 * f.speed,
                l: 0.5 + 0.5 * f.strain,
                a: pressure.clamp(0., 1.),
            };
            let material = p.lit(Glass::Menu, light, p.control());
            w.paint_quad(
                fill(bounds, material)
                    .corner_radii(radius(f).min(bounds.size.height * 0.5))
                    .border_color(optics),
            );
            #[cfg(feature = "capture")]
            if _cx.has_global::<crate::capture::Preview>()
                && (f.speed != 0. || f.depth > 0. || f.height != 0.)
            {
                _cx.global_mut::<crate::capture::Preview>().menu = Some((bounds, f));
            }
        },
    )
    .absolute()
    .inset_0()
}
