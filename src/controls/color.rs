//! RGBA controls. Choosing a swatch or editing the spectrum preserves alpha.
//! The picker works inline or attached to a draggable color well.
use super::*;

fn byte(v: f32) -> u8 {
    (fraction(v) * 255.).round() as u8
}
fn hex(c: Rgba) -> String {
    format!("#{:02X}{:02X}{:02X}", byte(c.r), byte(c.g), byte(c.b))
}
fn rgb_value(c: Rgba) -> u32 {
    u32::from_be_bytes([0, byte(c.r), byte(c.g), byte(c.b)])
}
fn hue(t: f32) -> Rgba {
    hsla(t.rem_euclid(1.), 1., 0.5, 1.).into()
}
fn sample(x: f32, y: f32, a: f32) -> Rgba {
    hsla(fraction(x), 1., 1. - fraction(y), fraction(a)).into()
}
fn palette(row: usize, col: usize) -> Rgba {
    if row == 0 {
        return hsla(0., 0., 1. - col as f32 / 11., 1.).into();
    }
    let t = (col as f32 + 6.) / 12.;
    hsla(
        t.fract(),
        0.83,
        [0., 0.21, 0.34, 0.46, 0.58, 0.70, 0.82, 0.92][row],
        1.,
    )
    .into()
}

const FIELD_RADIUS: f32 = 10.;
const FIELD_HEIGHT: f32 = 190.;
const FIELD_WIDTH: f32 = 288.;

// The opaque field would cover an inset focus ring. Outset strokes also
// keep the highlighted cell or marker fully visible at an endpoint.
fn field_focus(ink: u32) -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.), px(0.), rgb(ink).into()).spread_radius(px(3.)),
        BoxShadow::new(px(0.), px(0.), rgb(0xffffff).into()).spread_radius(px(1.)),
    ]
}

// Reuse the 96 sRGB swatches for painting and keyboard hit testing.
static GRID: std::sync::LazyLock<[Rgba; 96]> =
    std::sync::LazyLock::new(|| std::array::from_fn(|i| palette(i / 12, i % 12)));

fn next_cell(i: usize, key: &str) -> Option<usize> {
    let col = i % 12;
    Some(match key {
        "left" => i - usize::from(col > 0),
        "right" => i + usize::from(col < 11),
        "up" => i.saturating_sub(12).max(col),
        "down" => (i + 12).min(84 + col),
        "home" => 0,
        "end" => 95,
        _ => return None,
    })
}

// A border on a flex cell changes the widths of all twelve columns in its row.
// Inset strokes are paint only. A check distinguishes a choice from a hover.
fn swatch_ring(chosen: bool) -> Vec<BoxShadow> {
    let stroke = if chosen { 2. } else { 1. };
    vec![
        BoxShadow::new(px(0.), px(0.), tint(0x101014, 128).into())
            .spread_radius(px(stroke + 1.))
            .inset(),
        BoxShadow::new(
            px(0.),
            px(0.),
            tint(0xffffff, if chosen { 255 } else { 204 }).into(),
        )
        .spread_radius(px(stroke))
        .inset(),
    ]
}

fn swatch(value: Rgba, size: f32, p: Palette) -> Div {
    row()
        .size(px(size))
        .relative()
        .rounded_full()
        .justify_center()
        .bg(rgb(0xffffff))
        .child(
            div()
                .absolute()
                .inset_0()
                .rounded_full()
                .bg(linear_gradient(
                    135.,
                    linear_color_stop(rgb(0xffffff), 0.5),
                    linear_color_stop(rgb(0x98989d), 0.5),
                )),
        )
        .child(
            div()
                .absolute()
                .inset_0()
                .rounded_full()
                .bg(value)
                .border_1()
                .border_color(p.stroke()),
        )
}

#[derive(Default)]
struct Spectrum {
    bounds: Bounds<Pixels>,
    original: Option<Rgba>,
    change: Option<Handler<Rgba>>,
    // White, black and both red endpoints lose their horizontal coordinate in RGB.
    hue: Option<f32>,
    original_hue: Option<f32>,
}
impl Spectrum {
    fn marker(&self, hsl: Hsla) -> f32 {
        match self.hue {
            Some(x) if hsl.s == 0. || (hsl.h == 0. && x == 1.) => x,
            _ => hsl.h,
        }
    }
    fn at(&mut self, at: Point<Pixels>, w: &mut Window, cx: &mut App) {
        let b = self.bounds;
        if let (Some(c), Some(apply)) = (self.original, &self.change) {
            let x = (at.x - b.left()) / b.size.width.max(px(1.));
            let y = (at.y - b.top()) / b.size.height.max(px(1.));
            self.hue = Some(fraction(x));
            apply(&sample(x, y, c.a), w, cx)
        }
    }
    fn cancel(&mut self, w: &mut Window, cx: &mut App) {
        if let (Some(v), Some(change)) = (self.original.take(), &self.change) {
            self.hue = self.original_hue;
            change(&v, w, cx);
        }
    }
}

#[derive(gpui::IntoElement)]
pub struct ColorPicker {
    id: &'static str,
    value: Rgba,
    change: Handler<Rgba>,
    labels: [&'static str; 4],
}
impl ColorPicker {
    pub fn new(
        id: &'static str,
        value: Rgba,
        change: impl Fn(&Rgba, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            value,
            change: Rc::new(change),
            labels: ["Grid", "Spectrum", "Sliders", "Opacity"],
        }
    }
    pub fn labels(mut self, labels: [&'static str; 4]) -> Self {
        self.labels = labels;
        self
    }
    fn grid(&self, p: Palette, w: &mut Window, cx: &mut App) -> Div {
        let id = self.id;
        let value = self.value;
        let chosen = rgb_value(value);
        let focus = w
            .use_keyed_state((id, 4usize), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let select = self.change.clone();
        let mut surface = col().w_full().h(px(FIELD_HEIGHT)).rounded(px(FIELD_RADIUS));
        for y in 0..8 {
            let mut line = row().w_full().flex_1();
            for x in 0..12 {
                let i = 12 * y + x;
                let c = GRID[i];
                let on = rgb_value(c) == chosen;
                let focus = focus.clone();
                let choose = select.clone();
                line = line.child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .relative()
                        .cursor_pointer()
                        .bg(c)
                        .when(y == 0 && x == 0, |d| d.rounded_tl(px(FIELD_RADIUS)))
                        .when(y == 0 && x == 11, |d| d.rounded_tr(px(FIELD_RADIUS)))
                        .when(y == 7 && x == 0, |d| d.rounded_bl(px(FIELD_RADIUS)))
                        .when(y == 7 && x == 11, |d| d.rounded_br(px(FIELD_RADIUS)))
                        .id(("swatch", i))
                        .role(Role::GridCell)
                        .aria_label(hex(c))
                        .aria_selected(on)
                        .when_else(
                            on,
                            |d| {
                                let bright = c.r * 0.299 + c.g * 0.587 + c.b * 0.114 > 0.56;
                                d.shadow(swatch_ring(true)).child(
                                    row().absolute().inset_0().justify_center().child(icon(
                                        Symbol::Check,
                                        15.,
                                        if bright { 0x151517 } else { 0xffffff },
                                    )),
                                )
                            },
                            |d| d.hover(|s| s.shadow(swatch_ring(false))),
                        )
                        .on_click(move |_, w, cx| {
                            w.focus(&focus, cx);
                            choose(&Rgba { a: value.a, ..c }, w, cx)
                        }),
                );
            }
            #[cfg(feature = "capture")]
            let line = line.on_children_prepainted(move |b, _, cx| {
                crate::capture::record(&format!("{id}-palette-{y}"), &b, cx)
            });
            surface = surface.child(line);
        }
        div().child(
            surface
                .id((id, 7usize))
                .role(Role::Grid)
                .aria_label(self.labels[0])
                .track_focus(&focus)
                .tab_stop(true)
                .focus_visible(|s| s.shadow(field_focus(p.blue)))
                .on_key_down(move |e, w, cx| {
                    // A free-form RGB value may not match any swatch. Find
                    // the nearest one only on a key event, never per frame.
                    let nearest = GRID
                        .iter()
                        .enumerate()
                        .map(|(i, c)| {
                            let d = (value.r - c.r).powi(2)
                                + (value.g - c.g).powi(2)
                                + (value.b - c.b).powi(2);
                            (i, d)
                        })
                        .min_by(|a, b| a.1.total_cmp(&b.1))
                        .unwrap()
                        .0;
                    let Some(next) = next_cell(nearest, e.keystroke.key.as_str()) else {
                        return;
                    };
                    if next != nearest || rgb_value(GRID[next]) != chosen {
                        select(
                            &Rgba {
                                a: value.a,
                                ..GRID[next]
                            },
                            w,
                            cx,
                        );
                    }
                    cx.stop_propagation();
                    w.prevent_default()
                }),
        )
    }

    fn spectrum(&self, p: Palette, w: &mut Window, cx: &mut App) -> Div {
        let id = self.id;
        let state = w.use_keyed_state((id, 8usize), cx, |w, cx: &mut Context<Spectrum>| {
            cx.observe_window_activation(w, |s, w, cx| {
                if !w.is_window_active() {
                    s.cancel(w, cx)
                }
            })
            .detach();
            Spectrum::default()
        });
        state.update(cx, |s, _| s.change = Some(self.change.clone()));
        let measure = state.clone();
        let value = self.value;
        let hsl = Hsla::from(value);
        let x = state.read(cx).marker(hsl);
        let bands = row()
            .absolute()
            .inset_0()
            .children((0..6).map(|i| {
                div()
                    .flex_1()
                    .h_full()
                    .when(i == 0, |d| d.rounded_l(px(FIELD_RADIUS)))
                    .when(i == 5, |d| d.rounded_r(px(FIELD_RADIUS)))
                    .bg(linear_gradient(
                        90.,
                        linear_color_stop(hue(i as f32 / 6.), 0.),
                        linear_color_stop(hue((i + 1) as f32 / 6.), 1.),
                    ))
            }))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .bottom(relative(0.5))
                    .rounded_t(px(FIELD_RADIUS))
                    .bg(linear_gradient(
                        180.,
                        linear_color_stop(rgb(0xffffff), 0.),
                        linear_color_stop(rgba(0xffffff00), 1.),
                    )),
            )
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .top(relative(0.5))
                    .rounded_b(px(FIELD_RADIUS))
                    .bg(linear_gradient(
                        180.,
                        linear_color_stop(rgba(0), 0.),
                        linear_color_stop(rgb(0), 1.),
                    )),
            );
        let point = div()
            .absolute()
            .left(relative(x))
            .top(relative(1. - hsl.l))
            .ml(px(-9.))
            .mt(px(-9.))
            .size(px(18.))
            .border_2()
            .border_color(rgb(0xffffff))
            .rounded_full()
            .bg(rgb(rgb_value(value)))
            .shadow_md();
        let change = self.change.clone();
        div().child(
            div()
                .relative()
                .h(px(FIELD_HEIGHT))
                .w_full()
                .child(bands)
                .child(point)
                .on_children_prepainted(move |b, _, cx| {
                    measure.update(cx, |s, _| s.bounds = b[0]);
                    #[cfg(feature = "capture")]
                    crate::capture::record(&format!("{id}-spectrum"), &b, cx);
                })
                .id((id, 9usize))
                .role(Role::Group)
                .aria_label(self.labels[1])
                .aria_value(hex(value))
                .focusable()
                .tab_stop(true)
                .rounded(px(FIELD_RADIUS))
                .cursor_crosshair()
                .focus_visible(|s| s.shadow(field_focus(p.blue)))
                .on_mouse_down(
                    MouseButton::Left,
                    w.listener_for(&state, move |s, e: &MouseDownEvent, w, cx| {
                        s.original = Some(value);
                        s.original_hue = s.hue;
                        s.at(e.position, w, cx);
                    }),
                )
                .on_mouse_move(w.listener_for(&state, |s, e: &MouseMoveEvent, w, cx| {
                    if e.pressed_button == Some(MouseButton::Left) {
                        s.at(e.position, w, cx)
                    }
                }))
                .on_mouse_up(
                    MouseButton::Left,
                    w.listener_for(&state, |s, e: &MouseUpEvent, w, cx| {
                        s.at(e.position, w, cx);
                        s.original = None;
                    }),
                )
                .on_mouse_up_out(
                    MouseButton::Left,
                    w.listener_for(&state, |s, _, w, cx| s.cancel(w, cx)),
                )
                .on_mouse_exit(w.listener_for(&state, |s, _, w, cx| s.cancel(w, cx)))
                .on_key_down(w.listener_for(&state, move |s, e: &KeyDownEvent, w, cx| {
                    let (dx, dy) = match e.keystroke.key.as_str() {
                        "left" => (-0.01, 0.),
                        "right" => (0.01, 0.),
                        "up" => (0., -0.01),
                        "down" => (0., 0.01),
                        "escape" if s.original.is_some() => {
                            s.cancel(w, cx);
                            cx.stop_propagation();
                            return;
                        }
                        _ => return,
                    };
                    let x = fraction(x + dx);
                    s.hue = Some(x);
                    change(&sample(x, 1. - hsl.l + dy, value.a), w, cx);
                    w.prevent_default();
                    cx.stop_propagation();
                })),
        )
    }
    fn sliders(&self, p: Palette) -> Div {
        let c = self.value;
        let channels = [
            ("color-red", "R", c.r, 0xee4444),
            ("color-green", "G", c.g, 0x25b55b),
            ("color-blue", "B", c.b, 0x007aff),
        ];
        col()
            .h(px(FIELD_HEIGHT))
            .justify_around()
            .children(
                channels
                    .into_iter()
                    .enumerate()
                    .map(|(i, (id, name, v, tone))| {
                        let select = self.change.clone();
                        row()
                            .gap(px(6.))
                            .child(bold(name, 14., p.ink).w(px(16.)))
                            .child(
                                crate::Slider::new(id, name, v, move |&x, w, cx| {
                                    let mut next = c;
                                    match i {
                                        0 => next.r = x,
                                        1 => next.g = x,
                                        _ => next.b = x,
                                    }
                                    select(&next, w, cx)
                                })
                                .width(222.)
                                .color(tone)
                                .step(1. / 255.),
                            )
                            .child(
                                text(byte(v).to_string(), 13., p.ink)
                                    .w(px(32.))
                                    .text_right(),
                            )
                    }),
            )
    }
}
impl RenderOnce for ColorPicker {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let p = Palette::get(cx);
        let panel = w.use_keyed_state((id, 0usize), cx, |_, _| 0usize);
        let mode = *panel.read(cx);
        let head = Tabs::labels(
            "color-mode",
            p,
            self.labels[..3]
                .iter()
                .copied()
                .enumerate()
                .map(|(i, l)| (l, i == mode, i)),
            false,
            w.listener_for(&panel, |s, &i, _, cx| {
                *s = i;
                cx.notify()
            }),
        );
        let main = match mode {
            0 => self.grid(p, w, cx),
            1 => self.spectrum(p, w, cx),
            _ => self.sliders(p),
        };
        let c = self.value;
        let select = self.change;
        let slider = crate::Slider::new("color-opacity", self.labels[3], c.a, move |&v, w, cx| {
            select(&Rgba { a: v, ..c }, w, cx)
        })
        .width(FIELD_WIDTH)
        .color(rgb_value(c));
        col()
            .w(px(FIELD_WIDTH))
            .gap(px(12.))
            .child(row().justify_center().child(head))
            .child(main)
            .child(
                row()
                    .gap(px(9.))
                    .child(swatch(c, 26., p))
                    .child(bold(hex(c), 13., p.ink))
                    .child(crate::components::gap())
                    .child(text(self.labels[3], 13., p.muted))
                    .child(
                        bold(format!("{:.0}%", c.a * 100.), 13., p.ink)
                            .w(px(37.))
                            .text_right(),
                    ),
            )
            .child(slider)
            .id((id, 1usize))
    }
}

#[derive(Clone)]
struct DragColor(Rgba);
impl Render for DragColor {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::get(cx);
        swatch(self.0, 36., p).shadow(p.floating_shadow(true))
    }
}

/// A color well can exchange RGBA colors with another well in the application.
/// Click or activate it to open a picker. Each change is applied immediately.
#[derive(gpui::IntoElement)]
pub struct ColorWell {
    id: &'static str,
    label: SharedString,
    color: Rgba,
    change: Handler<Rgba>,
    scroll: Option<ScrollHandle>,
    inset: f32,
}
impl ColorWell {
    pub fn new(
        id: &'static str,
        label: impl Into<SharedString>,
        color: Rgba,
        change: impl Fn(&Rgba, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            label: label.into(),
            color,
            change: Rc::new(change),
            scroll: None,
            inset: 0.,
        }
    }
    pub fn track_scroll(mut self, scroll: &ScrollHandle) -> Self {
        self.scroll = Some(scroll.clone());
        self
    }
    pub fn top_inset(mut self, top: f32) -> Self {
        self.inset = top;
        self
    }
}
impl RenderOnce for ColorWell {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::get(cx);
        let id = self.id;
        let state = w.use_keyed_state((id, 10usize), cx, |_, _| false);
        let select = self.change;
        let color = self.color;
        let set = select.clone();
        let picker = ColorPicker::new(id, color, move |c, w, cx| select(c, w, cx));
        let spectrum = canvas(
            |_, _, _| (),
            move |b, _, w, _| {
                #[cfg(windows)]
                if p.glass {
                    w.paint_quad(fill(b, gpui_renderer_d3d11::glass::hue_ring()));
                    return;
                }
                for i in 0..72 {
                    let angle = i as f32 * std::f32::consts::TAU / 72.;
                    let center = b.center() + point(px(angle.cos() * 16.), px(angle.sin() * 16.));
                    w.paint_quad(
                        fill(
                            Bounds::new(center - point(px(1.8), px(1.8)), size(px(3.6), px(3.6))),
                            hue(i as f32 / 72.),
                        )
                        .corner_radii(px(1.8)),
                    );
                }
            },
        )
        .absolute()
        .inset_0();
        let trigger = row()
            .relative()
            .size(px(40.))
            .justify_center()
            .rounded_full()
            .when(*state.read(cx), |d| d.shadow(focus_ring(p.blue)))
            .child(spectrum)
            .child(swatch(color, 25., p));
        let mut panel = Popover::new(
            id,
            format!("{} · {}", self.label, hex(color)),
            *state.read(cx),
            picker,
            w.listener_for(&state, |s, &v, _, cx| {
                *s = v;
                cx.notify()
            }),
        )
        .trigger(trigger)
        .width(FIELD_WIDTH + if p.glass { 32. } else { 34. })
        .top_inset(self.inset);
        if let Some(scroll) = self.scroll {
            panel = panel.track_scroll(&scroll);
        }
        row()
            .child(panel)
            .id((id, 11usize))
            .rounded_full()
            .on_drag(DragColor(color), |c, _, _, cx| cx.new(|_| c.clone()))
            .drag_over::<DragColor>(move |s, _, _, _| s.shadow(focus_ring(p.blue)))
            .on_drop(move |c: &DragColor, w, cx| set(&c.0, w, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::{byte, hex, next_cell, palette, sample};
    #[test]
    fn arrows_stay_in_the_same_row_or_column_at_all_four_edges() {
        for i in 0..96 {
            for key in ["left", "right"] {
                let j = next_cell(i, key).unwrap();
                assert_eq!(i / 12, j / 12);
                assert!(i.abs_diff(j) <= 1);
            }
            for key in ["up", "down"] {
                let j = next_cell(i, key).unwrap();
                assert_eq!(i % 12, j % 12);
                assert!(j < 96 && i.abs_diff(j) <= 12);
            }
        }
    }

    #[test]
    fn grid_and_spectrum_preserve_their_limits() {
        assert_eq!(hex(palette(0, 0)), "#FFFFFF");
        assert_eq!(hex(palette(0, 11)), "#000000");
        assert_eq!(hex(sample(0., 0.5, 1.)), "#FF0000");
        assert_eq!(byte(sample(0.6, 0.5, 0.25).a), 64);
    }
}
