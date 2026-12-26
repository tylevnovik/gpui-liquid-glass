//! Coordinate the width of a floating tab bar with a bottom accessory.
//! Position changes smaller than a deliberate scroll do not toggle the bar.
use super::*;

#[derive(Default)]
struct Tracking {
    last: f32,
    travel: f32,
    small: bool,
    slide: Slide,
}
impl Tracking {
    fn observe(&mut self, position: f32) {
        let delta = position - self.last;
        self.last = position;
        if position <= 0.5 {
            self.expand();
            return;
        }
        if delta * self.travel < 0. {
            self.travel = 0.
        }
        self.travel += delta;
        if self.travel >= 24. {
            self.small = true;
            self.travel = 0.
        }
        if self.travel <= -14. {
            self.expand()
        }
    }
    fn expand(&mut self) {
        self.travel = 0.;
        self.small = false
    }
}
/// A tab bar and optional bottom accessory sharing one animated layout.
/// Overlay it at the foot of a scroll view. Allow 128 pt bottom padding on
/// content so that a stationary expanded bar never hides the final row.
#[derive(gpui::IntoElement)]
pub struct ScrollingTabBar<T: 'static> {
    bar: TabBar<T>,
    scroll: ScrollHandle,
    width: f32,
    accessory: Option<AnyElement>,
    edge: Option<(EdgeStyle, f32, f32)>,
    radius: Pixels,
    change: Handler<T>,
}
impl<T: 'static> TabBar<T> {
    /// Collapse to the active tab on downward scroll. Reverse direction or
    /// activate the remaining button to show all destinations again.
    pub fn minimize_on_scroll(
        self,
        scroll: &ScrollHandle,
        width: f32,
        choose: impl Fn(&T, &mut Window, &mut App) + 'static,
    ) -> ScrollingTabBar<T> {
        ScrollingTabBar {
            bar: self,
            scroll: scroll.clone(),
            width: width.max(196.),
            accessory: None,
            edge: None,
            radius: px(0.),
            change: Rc::new(choose),
        }
    }
}
impl<T: 'static> ScrollingTabBar<T> {
    /// Soften content behind the bar. Provide the distance from the
    /// bar to the sides and bottom of its scroll view.
    pub fn scroll_edge(mut self, style: EdgeStyle, sides: f32, bottom: f32) -> Self {
        self.edge = Some((style, sides.max(0.), bottom.max(0.)));
        self
    }
    /// Match the bottom two corners of the enclosing scroll view.
    pub fn edge_radius(mut self, radius: Pixels) -> Self {
        self.radius = radius;
        self
    }
    /// The content is laid out inside a 52 pt tall, material-backed capsule.
    pub fn accessory(mut self, view: impl IntoElement) -> Self {
        self.accessory = Some(view.into_any_element());
        self
    }
}
fn ease(t: f32) -> f32 {
    let t = fraction(t);
    t * t * (3. - 2. * t)
}
impl<T: 'static> RenderOnce for ScrollingTabBar<T> {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            bar,
            scroll,
            width,
            accessory,
            edge,
            radius,
            change,
        } = self;
        let id = bar.id;
        let p = Palette::get(cx);
        let Some(current) = bar.items.get(bar.active) else {
            return div();
        };
        let state = w.use_keyed_state((ElementId::from(id), "minimize"), cx, |_, _| {
            Tracking::default()
        });
        let position = state.update(cx, |s, cx| {
            s.observe(f32::from(-scroll.offset().y));
            s.slide.width(if s.small { 100. } else { 0. }, w, cx) * 0.01
        });
        let t = fraction(position);
        let full_height = bar.height();
        let inset = bar.inset();
        let mini = 56.;
        let size = width - (width - mini) * ease(t * 1.2);
        let height = full_height + (mini - full_height) * t;
        let elastic = 4. * (position - t);
        let mut surface = row()
            .absolute()
            .left_0()
            .bottom_0()
            .w(px(size + elastic))
            .h(px(height))
            .glass_surface(
                p,
                Glass::Regular,
                p.radius(6. + inset, height * 0.5),
                p.sheet_fill(),
            )
            .shadow(p.floating_shadow(true));
        let name = current.title.clone();
        let glyph = current.icon;
        let mini_alpha = fraction(t * 3.);
        let wide_alpha = fraction(1. - t * 1.8);
        // Opacity alone leaves hitboxes active. Give the more visible layer
        // the only click and keyboard target during the crossfade.
        let mini_active = mini_alpha >= wide_alpha;
        if mini_alpha > 0. {
            let x =
                inset + (width - 2. * inset) * (bar.active as f32 + 0.5) / bar.items.len() as f32;
            let left = (x - 0.5 * mini).max(0.) * (1. - ease((t * 1.45).min(1.)));
            let sym = icon(glyph, 23. + 2. * t, p.blue);
            let button = if mini_active {
                tap((ElementId::from(id), "expand"))
                    .aria_label(name)
                    .aria_expanded(false)
                    .rounded_full()
                    .with_feedback(p.feedback())
                    .on_click(w.listener_for(&state, |s, _, _, cx| {
                        s.expand();
                        cx.notify()
                    }))
            } else {
                row().id((ElementId::from(id), "symbol")).rounded_full()
            };
            let button = button
                .absolute()
                .left(px(left))
                .bottom(px((height - mini) * 0.5))
                .size(px(mini))
                .justify_center()
                .opacity(mini_alpha)
                .child(sym);
            #[cfg(feature = "capture")]
            let button = button.when(mini_active, |d| {
                d.child(
                    canvas(
                        move |b, _, cx| crate::capture::record(&format!("{id}-expand"), &[b], cx),
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .inset_0(),
                )
            });
            surface = surface.child(button);
        }
        if wide_alpha > 0. {
            let wide = bar.build_content(p, change, false).passive(mini_active);
            surface = surface.child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded_full()
                    .overflow_hidden()
                    .child(div().w(px(width)).opacity(wide_alpha).child(wide)),
            );
        }
        let mut frame = div()
            .relative()
            .w(px(width))
            .h(px(full_height + if accessory.is_some() { 62. } else { 0. }));
        let mut occupied = height;
        if let Some(view) = accessory {
            let left = (mini + 9.) * ease(t * 1.18);
            let up = (full_height + 9.) * (1. - ease((t - 0.4) / 0.6));
            occupied = occupied.max(52. + up + 2. * t);
            frame = frame.child(
                row()
                    .absolute()
                    .left(px(left))
                    .right_0()
                    .bottom(px(up + 2. * t))
                    .h(px(52.))
                    .px(px(13.))
                    .glass_surface(p, Glass::Regular, p.radius(12., 26.), p.sheet_fill())
                    .shadow(p.floating_shadow(false))
                    .child(view),
            );
        }
        let frame = frame.child(surface);
        #[cfg(feature = "capture")]
        let frame = frame.on_children_prepainted(move |b, _, cx| {
            crate::capture::record(&format!("{id}-dock"), &b, cx)
        });

        div()
            .relative()
            .when_some(edge, |d, (style, side, bottom)| {
                let extra = if style == EdgeStyle::Soft { 44. } else { 6. };
                let shadow = ScrollEdgeEffect::bottom(occupied + bottom + extra)
                    .style(style)
                    .radius(radius);
                d.child(
                    div()
                        .absolute()
                        .top_0()
                        .left(px(-side))
                        .right(px(-side))
                        .bottom(px(-bottom))
                        .child(shadow),
                )
            })
            .child(frame)
    }
}
#[cfg(test)]
mod tests {
    use super::Tracking;
    #[test]
    fn jitter_does_not_toggle_but_reverse_scroll_and_top_restore() {
        let mut s = Tracking::default();
        for y in [8., 3., 21., 15., 22.] {
            s.observe(y);
            assert!(!s.small)
        }
        s.observe(65.);
        assert!(s.small);
        s.observe(58.);
        s.observe(59.);
        assert!(s.small);
        s.observe(42.);
        assert!(!s.small);
        s.observe(81.);
        assert!(s.small);
        s.observe(0.);
        assert!(!s.small);
    }
}
