//! Host-supplied image content, with optional controlled zoom and local panning.
//! Decoding, caching and animation use GPUI's image pipeline.
use super::*;

#[derive(gpui::IntoElement)]
pub struct ImageView {
    id: &'static str,
    description: SharedString,
    source: ImageSource,
    fit: ObjectFit,
    zoom: f32,
    change: Option<Handler<f32>>,
    radius: f32,
}
impl ImageView {
    /// Give the parent a definite size. The image fills this area.
    pub fn new(
        id: &'static str,
        description: impl Into<SharedString>,
        source: impl Into<ImageSource>,
    ) -> Self {
        Self {
            id,
            description: description.into(),
            source: source.into(),
            fit: ObjectFit::Contain,
            zoom: 1.,
            change: None,
            radius: 16.,
        }
    }
    pub fn cover(mut self) -> Self {
        self.fit = ObjectFit::Cover;
        self
    }
    pub fn radius(mut self, value: f32) -> Self {
        self.radius = value.clamp(0., 100.);
        self
    }
    pub fn zoom(
        mut self,
        value: f32,
        change: impl Fn(&f32, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.zoom = scale(value);
        self.change = Some(Rc::new(change));
        self
    }
}
fn scale(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(1., 5.)
    } else {
        1.
    }
}

#[derive(Default)]
struct Pan {
    offset: Point<Pixels>,
    drag: Option<(Point<Pixels>, Point<Pixels>)>,
    size: Size<Pixels>,
    zoom: Slide,
}

impl Pan {
    fn offset(&self, zoom: f32) -> Point<Pixels> {
        let keep = |n: Pixels, d: Pixels| {
            let bound = d * ((zoom - 1.) * 0.5);
            n.clamp(-bound, bound)
        };
        point(
            keep(self.offset.x, self.size.width),
            keep(self.offset.y, self.size.height),
        )
    }
    fn cancel(&mut self, cx: &mut Context<Self>) {
        if let Some((_, prev)) = self.drag.take() {
            self.offset = prev;
            cx.notify()
        }
    }
}
impl RenderOnce for ImageView {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::get(cx);
        let state = w.use_keyed_state(self.id, cx, |w, cx: &mut Context<Pan>| {
            cx.observe_window_activation(w, |s, w, cx| {
                if !w.is_window_active() {
                    s.cancel(cx)
                }
            })
            .detach();
            Pan::default()
        });
        let (offset, zoom) = state.update(cx, |s, cx| {
            s.offset = s.offset(self.zoom);
            if self.zoom == 1. {
                s.drag = None;
            }
            let z = scale(s.zoom.width(self.zoom * 100., w, cx) * 0.01);
            (s.offset(z), z)
        });
        let blank = move || {
            row()
                .size_full()
                .justify_center()
                .bg(p.shade(12))
                .child(icon(Symbol::ImageOff, 26., p.muted))
                .into_any_element()
        };
        let measure = state.clone();
        let viewport = div()
            .size_full()
            .relative()
            .rounded(px(self.radius))
            .overflow_hidden()
            .on_children_prepainted(move |b, _, cx| {
                measure.update(cx, |s, _| s.size = b[0].size);
                #[cfg(feature = "capture")]
                crate::capture::record(self.id, &b[..1], cx)
            })
            .child(div().absolute().inset_0())
            .child(
                div()
                    .absolute()
                    .size(relative(zoom))
                    .left(relative((1. - zoom) * 0.5))
                    .top(relative((1. - zoom) * 0.5))
                    .child(
                        img(self.source)
                            .object_fit(self.fit)
                            .relative()
                            .left(offset.x)
                            .top(offset.y)
                            .size_full()
                            .with_loading(|| {
                                row()
                                    .size_full()
                                    .justify_center()
                                    .child(ActivityIndicator::new())
                                    .into_any_element()
                            })
                            .with_fallback(blank),
                    ),
            )
            .id(self.id)
            .role(Role::Image)
            .aria_label(self.description);
        let Some(change) = self.change else {
            return viewport;
        };
        let target = self.zoom;
        let click = change.clone();
        let pinch = change.clone();
        viewport
            .focusable()
            .tab_stop(true)
            .focus_visible(move |s| s.shadow(focus_ring(p.blue)))
            .aria_value(format!("{:.0}%", target * 100.))
            .when_else(target > 1., |d| d.cursor_grab(), |d| d.cursor_pointer())
            .on_click(move |e, w, cx| {
                if e.click_count() == 2 || matches!(e, ClickEvent::Keyboard(_)) {
                    click(&if target > 1. { 1. } else { 2. }, w, cx);
                }
            })
            .on_pinch(move |e, w, cx| {
                pinch(&scale(target * (1. + e.delta)), w, cx);
                cx.stop_propagation()
            })
            .on_key_down(w.listener_for(&state, move |s, e: &KeyDownEvent, w, cx| {
                let next = match e.keystroke.key.as_str() {
                    "escape" if s.drag.is_some() => {
                        s.cancel(cx);
                        cx.stop_propagation();
                        return;
                    }
                    "escape" | "0" => 1.,
                    "+" | "=" => scale(target + 0.5),
                    "-" => scale(target - 0.5),
                    _ => return,
                };
                change(&next, w, cx);
                w.prevent_default();
                cx.stop_propagation()
            }))
            .when(target > 1., |d| {
                d.on_mouse_down(
                    MouseButton::Left,
                    w.listener_for(&state, |s, e: &MouseDownEvent, _, _| {
                        s.drag = Some((e.position, s.offset))
                    }),
                )
                .on_mouse_move(w.listener_for(&state, move |s, e: &MouseMoveEvent, _, cx| {
                    if let Some((start, was)) = s.drag
                        && e.pressed_button == Some(MouseButton::Left)
                    {
                        s.offset = was + (e.position - start);
                        s.offset = s.offset(target);
                        cx.notify();
                    }
                }))
                .on_mouse_up(
                    MouseButton::Left,
                    w.listener_for(&state, |s, _, _, _| s.drag = None),
                )
                .on_mouse_up_out(
                    MouseButton::Left,
                    w.listener_for(&state, |s, _, _, cx| s.cancel(cx)),
                )
                .on_mouse_exit(w.listener_for(&state, |s, _, _, cx| s.cancel(cx)))
            })
    }
}
