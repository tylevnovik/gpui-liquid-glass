mod histogram;
pub mod light;
pub mod menu;
pub mod picker;
mod ranking;
use gpui_kit as gpui;
use gpui_kit::{
    assets::IconName as Glyph,
    component::{ActiveTheme as _, tooltip::Tooltip},
    prelude::*,
    *,
};
pub use histogram::{HistogramBin, histogram};
pub use ranking::{RankedItem, ranked_bars};

#[cfg(windows)]
pub use gpui_renderer_d3d11::glass::Material as Glass;
#[cfg(not(windows))]
pub enum Glass {
    Welcome,
    Regular,
    Sidebar,
    Lift,
    ScrollEdge,
    SignIn,
    Contact,
    Frosted,
    Menu,
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub glass: bool,
    pub dark: bool,
    pub mica: bool,
    pub canvas: u32,
    pub sheet: u32,
    pub soft: u32,
    pub border: u32,
    pub divider: u32,
    pub ink: u32,
    pub muted: u32,
    pub faint: u32,
    pub blue: u32,
    pub plus: u32,
    pub minus: u32,
    pub amber: u32,
    pub hover: u32,
    pub selected: u32,
    pub card: [u32; 4],
}

impl Palette {
    pub fn get(cx: &App) -> Self {
        let desktop = crate::appearance::current(cx);
        let mut p = Self::new(cx.theme().is_dark(), desktop.mica, desktop.accent);
        if desktop.glass {
            p.glass = true;
            if p.dark {
                p.canvas = 0x131315;
                p.sheet = 0x212123;
                p.soft = 0x29292c;
                p.ink = 0xf5f5f7;
                p.muted = 0xb7b7bf;
                p.faint = 0xa1a1aa;
                p.blue = 0x64b4ff;
                p.selected = 0x293e57;
                p.hover = 0x343437;
                p.divider = 0x39393d;
                p.border = 0x49494e;
                p.card = [0x53c8cb, 0x46a3ff, 0xffb553, 0xc1a0ff];
                p.plus = 0x53d49b;
                p.minus = 0xff827e;
                p.amber = 0xffb553;
            } else {
                p.canvas = 0xf6f6f8;
                p.ink = 0x1d1d1f;
                p.muted = 0x64646b;
                p.faint = 0x717178;
                p.blue = 0x0066ce;
                p.soft = 0xf5f5f7;
                p.selected = 0xe1efff;
                p.hover = 0xededf0;
                p.divider = 0xe9e9ec;
                p.border = 0xd6d6db;
                p.card = [0x008586, 0x0076ed, 0xb96800, 0x8960d5];
                p.plus = 0x087b54;
                p.minus = 0xca3241;
                p.amber = 0x996105;
            }
        }
        p
    }
    pub(super) fn new(dark: bool, mica: bool, accent: u32) -> Self {
        if dark {
            Self {
                dark: true,
                glass: false,
                mica,
                canvas: 0x202227,
                sheet: 0x303238,
                soft: 0x27292e,
                border: 0x51545b,
                divider: 0x464950,
                ink: 0xfafafa,
                muted: 0xd4d7df,
                faint: 0xbec3cd,
                blue: accent,
                plus: 0x72e5af,
                minus: 0xffa4b5,
                amber: 0xffca6a,
                hover: 0x40434a,
                selected: 0x383e47,
                card: [0x62d7fa, 0xbca9ff, 0xffc56a, 0x6ee2a5],
            }
        } else {
            Self {
                dark: false,
                glass: false,
                mica,
                canvas: 0xf3f5f9,
                sheet: 0xffffff,
                soft: 0xf7f7f7,
                border: 0xdcdcdc,
                divider: 0xe8e8e8,
                ink: 0x1a1a1a,
                muted: 0x474e5a,
                faint: 0x555d69,
                blue: accent,
                plus: 0x00623c,
                minus: 0xa32344,
                amber: 0x844700,
                hover: 0xf2f2f2,
                selected: 0xe4ebf4,
                card: [0x00728c, 0x6943c5, 0x955300, 0x00794d],
            }
        }
    }
    pub fn material(self, role: Glass, fallback: Rgba) -> Background {
        #[cfg(windows)]
        if self.glass {
            return role.background(self.dark);
        }
        #[cfg(not(windows))]
        let _ = role;
        fallback.into()
    }
    pub fn lit(self, role: Glass, light: [f32; 2], fallback: Rgba) -> Background {
        #[cfg(windows)]
        if self.glass {
            return role.lit_background(self.dark, light);
        }
        #[cfg(not(windows))]
        let _ = (role, light);
        fallback.into()
    }
    pub fn signed_color(&self, value: Option<f64>) -> u32 {
        match value {
            Some(s) if s > 0. => self.plus,
            Some(s) if s < 0. => self.minus,
            Some(_) => self.ink,
            _ => self.faint,
        }
    }
    pub fn radius(self, normal: f32, glass: f32) -> Pixels {
        px(if self.glass { glass } else { normal })
    }
    pub fn panel(self) -> Background {
        if self.glass {
            rgb(self.sheet).into()
        } else {
            self.sheet_fill().into()
        }
    }
    pub fn floating_shadow(self, large: bool) -> Vec<BoxShadow> {
        let alpha = if self.dark {
            64
        } else if large {
            17
        } else {
            14
        };
        vec![
            BoxShadow::new(px(0.), px(1.), tint(0x000000, alpha / 2).into()).blur_radius(px(3.)),
            BoxShadow::new(
                px(0.),
                px(if large { 6. } else { 3. }),
                tint(0x11111e, alpha).into(),
            )
            .blur_radius(px(if large { 17. } else { 10. })),
        ]
    }
    pub fn action_fill(self) -> Rgba {
        if self.glass {
            rgb(if self.dark { 0x0071e3 } else { 0x006ee0 })
        } else {
            rgb(self.blue)
        }
    }
    pub fn feedback(self) -> Feedback {
        Feedback::new(self.radius(5., 100.), self.shade(14), self.shade(22)).glass(self, false)
    }

    pub fn primary_feedback(self) -> Feedback {
        Feedback::new(
            self.radius(5., 100.),
            self.accent_hover(),
            if self.dark && !self.glass {
                tint(0xffffff, 70)
            } else {
                tint(0x041330, 84)
            },
        )
        .glass(self, true)
    }

    pub fn row_feedback(self) -> Feedback {
        Feedback::new(self.radius(4., 9.), self.shade(12), tint(self.blue, 21))
    }

    pub fn segment(self) -> Rgba {
        if self.glass {
            rgb(if self.dark { 0x555559 } else { 0xffffff })
        } else {
            self.control()
        }
    }
    pub fn base(self) -> Rgba {
        // A bounded tint still lets DWM contribute without relying on a particular
        // wallpaper, transparent capture background, or remote session backdrop.
        if self.mica {
            tint(self.canvas, if self.dark { 222 } else { 237 })
        } else {
            rgb(self.canvas)
        }
    }
    pub fn sheet_fill(self) -> Rgba {
        // Solid also covers the system transparency and high-contrast fallbacks.
        // A translucent sheet here would expose text behind an overlaid sidebar.
        if self.glass || self.mica {
            tint(self.sheet, if self.dark { 238 } else { 228 })
        } else {
            rgb(self.sheet)
        }
    }
    pub fn control(self) -> Rgba {
        if self.dark {
            tint(0x3c3e44, 243)
        } else {
            tint(0xffffff, 222)
        }
    }
    pub fn stroke(self) -> Rgba {
        if self.glass {
            self.shade(if self.dark { 15 } else { 10 })
        } else if self.dark {
            tint(0xffffff, 30)
        } else {
            tint(0x000000, 25)
        }
    }
    pub fn shade(self, alpha: u8) -> Rgba {
        tint(if self.dark { 0xffffff } else { 0x000000 }, alpha)
    }
    pub fn on_accent(self) -> u32 {
        if self.dark && !self.glass {
            0x081117
        } else {
            0xffffff
        }
    }
    pub fn accent_hover(self) -> Rgba {
        if self.glass {
            rgb(0x005ec5)
        } else {
            tint(self.blue, 242)
        }
    }
}

pub fn empty(icon_name: Glyph, title: &str, desc: &str, p: Palette) -> Div {
    col()
        .flex_1()
        .size_full()
        .items_center()
        .justify_center()
        .gap(px(9.))
        .p(px(20.))
        .child(
            row()
                .size(px(48.))
                .justify_center()
                .rounded(p.radius(13., 24.))
                .bg(if p.glass {
                    tint(p.blue, 24)
                } else {
                    rgb(p.selected)
                })
                .child(icon(icon_name, 24., p.blue)),
        )
        .child(bold(title.to_owned(), 16., p.ink))
        .child(
            text(desc.to_owned(), 13., p.muted)
                .text_center()
                .max_w(px(440.))
                .line_height(px(21.)),
        )
}

pub fn tab_mark(color: u32) -> Div {
    row()
        .absolute()
        .bottom_0()
        .left_0()
        .w_full()
        .justify_center()
        .child(div().w(px(17.)).h(px(2.5)).rounded_full().bg(rgb(color)))
}

pub fn shortcut(label: &'static str, p: Palette) -> Div {
    row()
        .h(px(18.))
        .px(px(5.))
        .border_1()
        .rounded(px(3.))
        .border_color(if p.glass { p.shade(0) } else { p.stroke() })
        .child(
            text(label, 10.5, p.faint)
                .font_family("Segoe UI")
                .whitespace_nowrap(),
        )
}

pub fn row() -> Div {
    div().flex().flex_row().items_center().min_w_0()
}
pub fn col() -> Div {
    div().flex().flex_col().min_w_0().min_h_0()
}
pub fn rule(p: Palette) -> Div {
    div().h(px(18.)).w(px(1.)).flex_shrink_0().bg(rgb(p.border))
}
pub fn hairline(p: Palette) -> Div {
    div().w_full().h(px(1.)).flex_shrink_0().bg(rgb(p.divider))
}
pub fn gap() -> Div {
    div().flex_1()
}
pub fn icon(glyph: Glyph, size: f32, color: u32) -> Svg {
    svg()
        .path(glyph.path())
        .size(px(size))
        .flex_shrink_0()
        .text_color(rgb(color))
}
pub fn tint(color: u32, alpha: u8) -> Rgba {
    rgba((color << 8) | alpha as u32)
}
pub fn dot(color: u32) -> Div {
    div()
        .size(px(7.))
        .flex_shrink_0()
        .rounded_full()
        .bg(rgb(color))
}
pub fn text(value: impl Into<SharedString>, size: f32, color: u32) -> Div {
    div()
        .min_w_0()
        .text_size(px(size))
        .text_color(rgb(color))
        .child(value.into())
}
pub fn bold(value: impl Into<SharedString>, size: f32, color: u32) -> Div {
    text(value, size, color).font_weight(FontWeight::SEMIBOLD)
}
pub fn badge(label: impl Into<SharedString>, color: u32) -> Div {
    row()
        .h(px(22.))
        .px(px(8.))
        .rounded_full()
        .bg(tint(color, 22))
        .child(text(label, 11.5, color).whitespace_nowrap())
}
// The parent owns the hit target and its click action. Only this absolute
// child animates, leaving labels, popup anchors and table geometry fixed.
// Ordinary buttons need no backdrop read or full-window animation timer.
#[derive(Default)]
struct Interaction {
    over: bool,
    down: bool,
    contact: Point<Pixels>,
    hover: crate::motion::Slide,
    press: crate::motion::Slide,
}

#[derive(gpui::IntoElement)]
pub struct Feedback {
    corners: Corners<AbsoluteLength>,
    confined: bool,
    inset: Pixels,
    hover: Rgba,
    down: Rgba,
    outline: Option<Rgba>,
    glass: Option<Palette>,
    base: Option<Rgba>,
}
impl Feedback {
    pub fn new(radius: Pixels, hover: Rgba, down: Rgba) -> Self {
        Self {
            corners: Corners::all(radius).map(|&r| r.into()),
            confined: false,
            inset: px(0.),
            hover,
            down,
            outline: None,
            glass: None,
            base: None,
        }
    }

    /// Keep a joined cell or an already filled key inside its own outline.
    /// Pressure still drives the light, tint and release spring.
    pub fn confined(mut self) -> Self {
        self.confined = true;
        self.base = None;
        self
    }

    /// Leave a quiet margin between an inset highlight and a separator.
    /// Only the painted plane shrinks. The whole row stays interactive.
    pub fn inset(mut self, margin: Pixels) -> Self {
        self.inset = margin.max(px(0.));
        self.confined()
    }

    /// A data mark must keep its area and encoded colour. Move a thin
    /// outline over it instead of scaling the point or tinting the value.
    pub fn outline(radius: Pixels, color: u32) -> Self {
        Self {
            outline: Some(rgb(color)),
            ..Self::new(radius, rgba(0), rgba(0))
        }
    }

    fn glass(mut self, p: Palette, primary: bool) -> Self {
        self.glass = p.glass.then_some(p);
        self.base = (p.glass && primary).then(|| p.action_fill());
        self
    }
}

/// Set the host's corners before attaching feedback and add the label last.
/// GPUI clips descendants to a rectangle, even for a rounded parent.
pub trait ControlStyle: Styled + ParentElement {
    /// Use one radius for the fill, its glass rim, shadows and keyboard focus.
    /// Regular, Sidebar and Frosted surfaces support custom corner radii.
    fn glass_surface(self, p: Palette, role: Glass, radius: Pixels, fallback: Rgba) -> Self {
        #[cfg(windows)]
        let fill = if p.glass {
            role.rounded_background(p.dark, radius.into())
        } else {
            fallback.into()
        };
        #[cfg(not(windows))]
        let fill = p.material(role, fallback);
        self.rounded(radius).bg(fill)
    }

    /// Copy all four host corners, including square seams of joined controls.
    /// Without an explicit shape the feedback keeps its standalone default.
    fn with_feedback(mut self, mut feedback: Feedback) -> Self {
        let c = &self.style().corner_radii;
        if c.top_left.is_some()
            || c.top_right.is_some()
            || c.bottom_right.is_some()
            || c.bottom_left.is_some()
        {
            feedback.corners = Corners {
                top_left: c.top_left.unwrap_or_default(),
                top_right: c.top_right.unwrap_or_default(),
                bottom_right: c.bottom_right.unwrap_or_default(),
                bottom_left: c.bottom_left.unwrap_or_default(),
            };
        }
        self.child(feedback)
    }
}
impl<T: Styled + ParentElement> ControlStyle for T {}

impl RenderOnce for Feedback {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = w.use_keyed_state("control-feedback", cx, |_, _| Interaction::default());
        let elastic = self.glass.is_some() && !cx.reduce_motion();
        let (hover, pressure, at) = state.update(cx, |s, cx| {
            let pressure = if elastic {
                s.press.pressure(s.down, w, cx)
            } else {
                s.press.level(s.down, w, cx)
            };
            (s.hover.level(s.over, w, cx), pressure, s.contact)
        });
        let down = pressure.clamp(0., 1.);
        let inset = if self.confined || self.glass.is_some() {
            0.
        } else {
            1.4 * down
        };
        let expansion = if elastic && !self.confined {
            pressure + 0.22 * hover * (1. - down)
        } else {
            0.
        };
        let dx = self.inset + px(inset - expansion * if self.base.is_some() { 3.4 } else { 1.3 });
        let dy = self.inset + px(inset - expansion * if self.base.is_some() { 1.8 } else { 0.8 });
        let c = self
            .corners
            .to_pixels(w.rem_size())
            .map(|&r| (r - dy.max(px(0.))).max(px(0.)));
        let shape = || {
            div()
                .absolute()
                .left(dx)
                .right(dx)
                .top(dy)
                .bottom(dy)
                .rounded_tl(c.top_left)
                .rounded_tr(c.top_right)
                .rounded_bl(c.bottom_left)
                .rounded_br(c.bottom_right)
        };
        div()
            .absolute()
            .inset_0()
            .id("pointer-response")
            .on_hover(w.listener_for(&state, |s, over: &bool, _, cx| {
                s.over = *over;
                if !s.over {
                    s.down = false;
                }
                cx.notify();
            }))
            .on_mouse_down(
                MouseButton::Left,
                w.listener_for(&state, |s, e: &MouseDownEvent, _, cx| {
                    s.down = true;
                    s.contact = e.position;
                    s.press.press();
                    cx.notify();
                }),
            )
            .when(self.glass.is_some(), |d| {
                d.on_mouse_move(w.listener_for(&state, |s, e: &MouseMoveEvent, _, cx| {
                    if s.down && s.contact != e.position {
                        s.contact = e.position;
                        cx.notify();
                    }
                }))
            })
            .on_mouse_up(
                MouseButton::Left,
                w.listener_for(&state, |s, _, _, cx| {
                    if s.down {
                        s.down = false;
                        cx.notify();
                    }
                }),
            )
            .when(down > 0., |d| {
                d.on_mouse_up_out(
                    MouseButton::Left,
                    w.listener_for(&state, |s, _, _, cx| {
                        if s.down {
                            s.down = false;
                            s.over = false;
                            cx.notify();
                        }
                    }),
                )
            })
            .on_mouse_exit(w.listener_for(&state, |s, _, _, cx| {
                if s.down || s.over {
                    s.down = false;
                    s.over = false;
                    cx.notify();
                }
            }))
            .when_some(self.base, |d, base| d.child(shape().bg(base)))
            .when_some(
                self.outline.filter(|_| hover.max(down) > 0.001),
                |d, color| {
                    d.child(
                        shape()
                            .border_2()
                            .border_color(color.opacity(0.78 * hover + (1. - 0.78 * hover) * down)),
                    )
                },
            )
            .when(self.outline.is_none() && hover > 0.001, |d| {
                d.child(shape().bg(self.hover.opacity(hover * (1. - down))))
            })
            .when(self.outline.is_none() && down > 0.001, |d| {
                d.child(shape().bg(self.down.opacity(down)))
            })
            .when_some(self.glass.filter(|_| down > 0.001), |d, p| {
                d.child(
                    shape().opacity(down).child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, _, w, _| {
                                let at = at - bounds.origin;
                                let light = [
                                    (at.x / bounds.size.width.max(px(1.))).clamp(0., 1.),
                                    (at.y / bounds.size.height.max(px(1.))).clamp(0., 1.),
                                ];
                                w.paint_quad(
                                    fill(bounds, p.lit(Glass::Contact, light, tint(0xffffff, 18)))
                                        .corner_radii(c.clamp_radii_for_quad_size(bounds.size)),
                                );
                            },
                        )
                        .absolute()
                        .inset_0(),
                    ),
                )
            })
    }
}

/// Keep the centre of a translucent control clear. An outer GPUI shadow
/// also paints behind its owner, tinting the full surface if it isn't opaque.
pub fn focus_ring(color: u32) -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.), px(0.), tint(0xffffff, 167).into())
            .spread_radius(px(3.))
            .inset(),
        BoxShadow::new(px(0.), px(0.), tint(color, 238).into())
            .spread_radius(px(2.))
            .inset(),
    ]
}

pub fn tap(id: impl Into<ElementId>) -> Stateful<Div> {
    row()
        .id(id)
        .role(Role::Button)
        .cursor_pointer()
        .focusable()
        .tab_stop(true)
        .focus_visible(|s| s.shadow(focus_ring(0x147be8)))
}

pub fn button(
    id: &'static str,
    glyph: Glyph,
    label: &str,
    primary: bool,
    cx: &App,
) -> Stateful<Div> {
    let p = Palette::get(cx);
    let fg = if primary { p.on_accent() } else { p.ink };
    tap(id)
        .aria_label(label.to_owned())
        .h(px(31.))
        .px(px(10.))
        .flex_shrink_0()
        .gap(px(6.))
        .rounded(p.radius(5., 16.))
        .border_1()
        .border_color(if primary { p.shade(4) } else { p.stroke() })
        .bg(if primary {
            p.action_fill()
        } else {
            p.control()
        })
        .relative()
        .with_feedback(if primary {
            p.primary_feedback()
        } else {
            p.feedback()
        })
        .when(p.glass, |d| d.border_0().bg(rgba(0)))
        .child(icon(
            glyph,
            if p.glass { 16. } else { 15. },
            if primary || p.glass { fg } else { p.muted },
        ))
        .when(!label.is_empty(), |d| {
            d.child(text(label.to_string(), 13., fg).whitespace_nowrap())
        })
}
pub fn tool(
    id: impl Into<ElementId>,
    glyph: Glyph,
    tip: &'static str,
    active: bool,
    cx: &App,
) -> Stateful<Div> {
    let p = Palette::get(cx);
    tap(id)
        .aria_label(tip)
        .size(px(31.))
        .justify_center()
        .rounded(p.radius(5., 16.))
        .border_1()
        .border_color(p.stroke())
        .bg(if active {
            tint(p.blue, 28)
        } else {
            p.control()
        })
        .relative()
        .with_feedback(p.feedback())
        .when(p.glass, |d| d.border_0().when(!active, |d| d.bg(rgba(0))))
        .child(icon(glyph, 16., if active { p.blue } else { p.muted }))
        .tooltip(move |window, cx| Tooltip::new(tip).build(window, cx))
}
#[cfg(windows)]
pub fn captions(zoomed: bool, p: Palette) -> Div {
    caption_controls(zoomed, p, Labels::default())
}
#[cfg(windows)]
pub fn caption_controls(zoomed: bool, p: Palette, labels: Labels) -> Div {
    let mut controls = row().h_full().items_start().flex_shrink_0();
    for (id, area, glyph, label) in [
        (
            "window-min",
            WindowControlArea::Min,
            "\u{e921}",
            labels.minimize,
        ),
        (
            "window-max",
            WindowControlArea::Max,
            if zoomed { "\u{e923}" } else { "\u{e922}" },
            if zoomed {
                labels.restore
            } else {
                labels.maximize
            },
        ),
        (
            "window-close",
            WindowControlArea::Close,
            "\u{e8bb}",
            labels.close,
        ),
    ] {
        let close = id == "window-close";
        let key = div()
            .id(id)
            .role(Role::Button)
            .aria_label(label)
            .flex()
            .items_center()
            .justify_center()
            .w(px(46.))
            .h(px(32.))
            .text_size(px(10.))
            .font_family("Segoe MDL2 Assets")
            .text_color(rgb(p.ink))
            .hover(move |s| {
                if close {
                    s.text_color(rgb(0xffffff)).bg(rgb(0xc42b1c))
                } else {
                    s.bg(p.shade(15))
                }
            })
            .active(move |s| s.bg(if close { rgb(0xac2520) } else { p.shade(25) }))
            .occlude()
            .window_control_area(area)
            .child(glyph);
        controls = controls.child(key);
    }
    controls
}

/// Short labels shared by the built-in chrome. Applications may install their
/// own translation once using App::set_global before building the first view.
#[derive(Clone, Copy)]
pub struct Labels {
    pub minimize: &'static str,
    pub maximize: &'static str,
    pub restore: &'static str,
    pub close: &'static str,
    pub cancel: &'static str,
    pub dismiss: &'static str,
    pub appearance: &'static str,
}
impl Global for Labels {}
impl Default for Labels {
    fn default() -> Self {
        Self {
            minimize: "Minimize",
            maximize: "Maximize",
            restore: "Restore",
            close: "Close",
            cancel: "Cancel",
            dismiss: "Dismiss notification",
            appearance: "Appearance, materials and motion",
        }
    }
}
impl Labels {
    /// Install with `cx.set_global(Labels::chinese())` before building a Chinese UI.
    pub const fn chinese() -> Self {
        Self {
            minimize: "最小化",
            maximize: "最大化",
            restore: "还原",
            close: "关闭",
            cancel: "取消",
            dismiss: "关闭通知",
            appearance: "外观、材质与动效",
        }
    }

    pub fn get(cx: &App) -> Self {
        cx.try_global::<Self>().copied().unwrap_or_default()
    }
}
