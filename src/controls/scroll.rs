//! A scrollable reading surface. Keep its handle on the host to integrate
//! navigation, pull-to-refresh, scroll minimization and programmatic jumps.
use super::*;
use gpui::component::scroll::Scrollbar;

#[derive(gpui::IntoElement)]
pub struct ScrollView {
    id: &'static str,
    label: SharedString,
    handle: ScrollHandle,
    content: AnyElement,
    radius: Pixels,
}
impl ScrollView {
    pub fn new(
        id: &'static str,
        label: impl Into<SharedString>,
        handle: &ScrollHandle,
        content: impl IntoElement,
    ) -> Self {
        Self {
            id,
            label: label.into(),
            handle: handle.clone(),
            content: content.into_any_element(),
            radius: px(0.),
        }
    }
    /// Match the focus ring to a rounded host. Inset scrollable row content
    /// separately, as the GPUI scroll mask itself is rectangular.
    pub fn radius(mut self, radius: Pixels) -> Self {
        self.radius = radius.max(px(0.));
        self
    }
}
impl RenderOnce for ScrollView {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            label,
            handle,
            content,
            radius,
        } = self;
        let state = w.use_keyed_state(id, cx, |_, _| motion::Glide::default());
        state.update(cx, |s, cx| s.tick(&handle, w, cx));
        let wheel = handle.clone();
        let keyboard = handle.clone();
        let p = Palette::get(cx);
        let viewport = div()
            .size_full()
            .rounded(radius)
            .id(id)
            .overflow_y_scroll()
            .track_scroll(&handle)
            .role(Role::Group)
            .aria_label(label)
            .focusable()
            .tab_stop(true)
            .focus_visible(move |s| s.shadow(focus_ring(p.blue)))
            .on_key_down(w.listener_for(&state, move |s, e: &KeyDownEvent, w, cx| {
                if e.keystroke.modifiers.modified() {
                    return;
                }
                let y = keyboard.offset().y;
                let page = (keyboard.bounds().size.height - px(42.)).max(px(32.));
                let next = match e.keystroke.key.as_str() {
                    "home" => px(0.),
                    "end" => -keyboard.max_offset().y,
                    "pageup" => y + page,
                    "pagedown" => y - page,
                    "up" => y + px(36.),
                    "down" => y - px(36.),
                    _ => return,
                };
                s.scroll_to(&keyboard, next, cx);
                cx.notify();
                cx.stop_propagation();
                w.prevent_default()
            }))
            .child(
                div()
                    .min_h_full()
                    .w_full()
                    .child(content)
                    .on_scroll(w.listener_for(&state, move |s, e, w, cx| {
                        s.wheel(e, &wheel, cx);
                        w.refresh();
                    })),
            );
        targets(
            id,
            div()
                .size_full()
                .relative()
                .overflow_hidden()
                .child(viewport)
                .child(Scrollbar::vertical(&handle)),
        )
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EdgeStyle {
    /// Increase blur continuously towards the edge.
    #[default]
    Soft,
    /// Keep a defined boundary and consistent tint under the toolbar.
    Hard,
}

/// Place after the scrolling content, before the controls over it. Extent
/// is measured from the chosen edge. There is no hit target.
#[derive(gpui::IntoElement)]
pub struct ScrollEdgeEffect {
    edge: u8,
    extent: f32,
    style: EdgeStyle,
    tint: Option<Rgba>,
    strength: f32,
    radius: Pixels,
}
impl ScrollEdgeEffect {
    fn new(edge: u8, extent: f32) -> Self {
        Self {
            edge,
            extent: if extent.is_finite() {
                extent.max(0.)
            } else {
                0.
            },
            style: EdgeStyle::Soft,
            tint: None,
            strength: 1.,
            radius: px(0.),
        }
    }
    pub fn top(extent: f32) -> Self {
        Self::new(0, extent)
    }
    pub fn bottom(extent: f32) -> Self {
        Self::new(1, extent)
    }
    pub fn left(extent: f32) -> Self {
        Self::new(2, extent)
    }
    pub fn right(extent: f32) -> Self {
        Self::new(3, extent)
    }
    pub fn style(mut self, style: EdgeStyle) -> Self {
        self.style = style;
        self
    }
    pub fn tint(mut self, tint: Rgba) -> Self {
        self.tint = Some(tint);
        self
    }
    pub fn strength(mut self, value: f32) -> Self {
        self.strength = fraction(value);
        self
    }
    /// Round just the two corners that meet the outer edge.
    pub fn radius(mut self, radius: Pixels) -> Self {
        self.radius = radius.max(px(0.));
        self
    }
}
impl RenderOnce for ScrollEdgeEffect {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::get(cx);
        let wash = self.tint.unwrap_or_else(|| tint(p.sheet, 153));
        let extent = px(self.extent);
        let layer = canvas(
            |_, _, _| (),
            move |bounds, _, w, _| {
                if self.strength == 0. {
                    return;
                }
                let r = self.radius;
                let corners = Corners {
                    top_left: if matches!(self.edge, 0 | 2) {
                        r
                    } else {
                        px(0.)
                    },
                    top_right: if matches!(self.edge, 0 | 3) {
                        r
                    } else {
                        px(0.)
                    },
                    bottom_left: if matches!(self.edge, 1 | 2) {
                        r
                    } else {
                        px(0.)
                    },
                    bottom_right: if matches!(self.edge, 1 | 3) {
                        r
                    } else {
                        px(0.)
                    },
                }
                .clamp_radii_for_quad_size(bounds.size);
                #[cfg(windows)]
                if p.glass {
                    let bg = gpui_renderer_d3d11::glass::scroll_edge(
                        self.edge,
                        self.style == EdgeStyle::Hard,
                    )
                    .opacity(self.strength);
                    w.paint_quad(fill(bounds, bg).border_color(wash).corner_radii(corners));
                    return;
                }
                let _ = self.style;
                w.paint_quad(
                    fill(
                        bounds,
                        Rgba {
                            a: self.strength,
                            ..wash
                        },
                    )
                    .corner_radii(corners),
                );
            },
        )
        .absolute();
        match self.edge {
            0 => layer.top_0().left_0().right_0().h(extent),
            1 => layer.bottom_0().left_0().right_0().h(extent),
            2 => layer.top_0().bottom_0().left_0().w(extent),
            _ => layer.top_0().bottom_0().right_0().w(extent),
        }
    }
}
