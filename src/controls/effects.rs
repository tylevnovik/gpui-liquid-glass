//! Window-local background effects. Children are painted normally *after* the
//! sample so text and controls remain sharp and independently accessible.
use super::*;

fn bounded(x: f32, low: f32, high: f32, default: f32) -> f32 {
    if x.is_finite() {
        x.clamp(low, high)
    } else {
        default
    }
}

/// A bounded backdrop filter, without a lens edge. The foreground remains
/// outside the effect. Use the normal palette on opaque fallback surfaces.
#[derive(gpui::IntoElement)]
pub struct VisualEffectView {
    content: AnyElement,
    blur: f32,
    saturation: f32,
    tint: Option<Rgba>,
    radius: f32,
}
impl VisualEffectView {
    /// Fills its parent. Give the parent a definite size.
    pub fn new(content: impl IntoElement) -> Self {
        Self {
            content: content.into_any_element(),
            blur: 10.,
            saturation: 1.3,
            tint: None,
            radius: 20.,
        }
    }
    /// In logical pixels. Device-space taps are limited to 20 pixels.
    pub fn blur(mut self, radius: f32) -> Self {
        self.blur = bounded(radius, 0., 20., 10.);
        self
    }
    /// Backdrop chroma gain, from monochrome (0) to double saturation (2).
    pub fn saturation(mut self, gain: f32) -> Self {
        self.saturation = bounded(gain, 0., 2., 1.);
        self
    }
    pub fn tint(mut self, tint: Rgba) -> Self {
        self.tint = Some(tint);
        self
    }
    pub fn corner_radius(mut self, radius: f32) -> Self {
        self.radius = bounded(radius, 0., 256., 20.);
        self
    }
}
impl RenderOnce for VisualEffectView {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::get(cx);
        let wash = self.tint.unwrap_or_else(|| tint(p.sheet, 154));
        let layer = canvas(
            |_, _, _| (),
            move |bounds, _, w, _| {
                let radius = px(self.radius).min(bounds.size.width.min(bounds.size.height) * 0.5);
                #[cfg(windows)]
                if p.glass {
                    let bg = gpui_renderer_d3d11::glass::effect(self.blur, self.saturation);
                    w.paint_quad(fill(bounds, bg).corner_radii(radius).border_color(wash));
                    return;
                }
                let _ = (self.blur, self.saturation, wash);
                w.paint_quad(fill(bounds, rgb(p.sheet)).corner_radii(radius));
            },
        )
        .absolute()
        .inset_0();
        div()
            .size_full()
            .relative()
            .child(layer)
            .child(self.content)
    }
}

#[derive(Default)]
struct Contact {
    spacing: Slide,
    gap: Slide,
    lift: Slide,
    down: bool,
}
impl Contact {
    fn set(&mut self, down: bool, cx: &mut Context<Self>) {
        if self.down != down {
            self.down = down;
            if down {
                self.lift.press();
            }
            cx.notify()
        }
    }
}

/// A row of circular commands sharing a sampled contour. Each button keeps
/// its own focus, accessible name and hit target. The optical bridge never
/// becomes a button. Up to 32 controls share a lens.
#[derive(gpui::IntoElement)]
pub struct GlassGroup<T: 'static> {
    id: &'static str,
    items: Vec<BarAction<T>>,
    run: Handler<T>,
    diameter: f32,
    gap: f32,
    spacing: f32,
}
impl<T: 'static> GlassGroup<T> {
    pub fn new(
        id: &'static str,
        items: impl IntoIterator<Item = BarAction<T>>,
        run: impl Fn(&T, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            items: items.into_iter().collect(),
            run: Rc::new(run),
            diameter: 48.,
            gap: 5.,
            spacing: 18.,
        }
    }
    pub fn diameter(mut self, size: f32) -> Self {
        self.diameter = bounded(size, 32., 88., 48.);
        self
    }
    /// Actual distance between the button hit areas. Animates on change.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = bounded(gap, 0., 128., 5.);
        self
    }
    /// Gap at which neighbouring contours touch. Capped at 48% of the
    /// diameter to preserve circles on the outer ends.
    pub fn spacing(mut self, gap: f32) -> Self {
        self.spacing = bounded(gap, 0., 40., 18.);
        self
    }
}
impl<T: 'static> RenderOnce for GlassGroup<T> {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            items,
            run,
            diameter,
            gap,
            spacing,
        } = self;
        let p = Palette::get(cx);
        let count = items.len();
        if count == 0 {
            return div().into_any_element();
        }
        let joined = cfg!(windows) && p.glass && count <= 32;
        let state = w.use_keyed_state(id, cx, |w, cx: &mut Context<Contact>| {
            cx.observe_window_activation(w, |s, w, cx| {
                if !w.is_window_active() {
                    s.set(false, cx)
                }
            })
            .detach();
            Contact::default()
        });
        let (gap, spacing, press) = state.update(cx, |s, cx| {
            (
                s.gap.width(gap, w, cx).max(0.),
                s.spacing.width(spacing.min(diameter * 0.48), w, cx).max(0.),
                s.lift.pressure(s.down, w, cx),
            )
        });
        let controls = items.into_iter().map(|item| {
            let invoke = run.clone();
            let button = if item.disabled {
                row().id(item.key).role(Role::Button).opacity(0.45)
            } else {
                tap(item.key)
                    .with_feedback(p.feedback())
                    .on_mouse_down(
                        MouseButton::Left,
                        w.listener_for(&state, |s, _, _, cx| s.set(true, cx)),
                    )
                    .on_click(move |_, w, cx| invoke(&item.action, w, cx))
            };
            button
                .relative()
                .size(px(diameter))
                .rounded_full()
                .justify_center()
                .flex_shrink_0()
                .aria_label(item.title)
                .when(!joined, |d| {
                    d.bg(rgb(p.sheet)).border_1().border_color(p.shade(35))
                })
                .when(item.selected, |d| {
                    d.aria_selected(true).bg(tint(p.blue, 42))
                })
                .child(icon(
                    item.icon,
                    diameter * 0.436,
                    if item.selected { p.blue } else { p.ink },
                ))
                .tooltip(move |w, cx| {
                    gpui::component::tooltip::Tooltip::new(item.title).build(w, cx)
                })
                .a11y_disabled(item.disabled)
        });
        let group = targets(id, row().gap(px(gap)).children(controls));
        let surface = canvas(
            |_, _, _| (),
            move |bounds, _, w, _| {
                #[cfg(windows)]
                if joined {
                    let at = w.mouse_position();
                    let screen = w.viewport_size();
                    let properties = Hsla {
                        h: (count as f32 - 1.) / 31.,
                        s: fraction(press),
                        l: (at.x / screen.width.max(px(1.))).clamp(0., 1.),
                        a: (at.y / screen.height.max(px(1.))).clamp(0., 1.),
                    };
                    w.paint_quad(
                        fill(bounds, gpui_renderer_d3d11::glass::group(p.dark, spacing))
                            .border_color(properties),
                    );
                }
                let _ = (bounds, spacing, press, w);
            },
        )
        .absolute()
        .inset(px(-12.));
        row()
            .relative()
            .flex_shrink_0()
            .id(id)
            .role(Role::Group)
            .child(surface)
            .child(group)
            .on_mouse_up(
                MouseButton::Left,
                w.listener_for(&state, |s, _, _, cx| s.set(false, cx)),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                w.listener_for(&state, |s, _, _, cx| s.set(false, cx)),
            )
            .on_mouse_exit(w.listener_for(&state, |s, _, _, cx| s.set(false, cx)))
            .when(joined, |d| d.on_mouse_move(|_, w, _| w.refresh()))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::bounded;
    #[test]
    fn optical_limits_are_finite() {
        assert_eq!(bounded(-1., 0., 20., 10.), 0.);
        assert_eq!(bounded(100., 0., 20., 10.), 20.);
        assert_eq!(bounded(f32::NAN, 0., 20., 10.), 10.);
    }
}
