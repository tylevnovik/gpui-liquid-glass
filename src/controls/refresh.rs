//! Pull to refresh a scrollable view. The application owns request lifetime.
use super::*;

const TRIGGER: f32 = 76.;
const REST: f32 = 52.;

fn distance(y: f32) -> f32 {
    let t = y.max(0.) / TRIGGER;
    // A stiffening spring beyond the activation threshold.
    REST * (if t <= 1. {
        t
    } else {
        1. + (t - 1.) / (1. + 1.85 * (t - 1.))
    })
}
#[derive(Default)]
struct Pull {
    start: Option<Point<Pixels>>,
    offset: f32,
    slide: Slide,
}
impl Pull {
    fn track(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        if let Some(start) = self.start {
            let delta = at - start;
            let dy = f32::from(delta.y);
            if self.offset < 2. && (dy < -4. || f32::from(delta.x).abs() > dy.max(6.)) {
                self.cancel(cx);
                return;
            }
            self.offset = distance(dy);
            self.slide.snap(self.offset);
            cx.notify();
        }
    }
    fn cancel(&mut self, cx: &mut Context<Self>) {
        if self.start.take().is_some() {
            self.offset = 0.;
            cx.notify();
        }
    }
}

/// Wrap a fixed-height viewport. `track_scroll` prevents pulling when the
/// content is not at its leading edge. F5 also invokes the action when focused.
#[derive(gpui::IntoElement)]
pub struct RefreshControl {
    id: &'static str,
    titles: [SharedString; 3],
    refreshing: bool,
    content: AnyElement,
    scroll: Option<ScrollHandle>,
    run: Handler<()>,
}
impl RefreshControl {
    pub fn new(
        id: &'static str,
        refreshing: bool,
        content: impl IntoElement,
        run: impl Fn(&(), &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            refreshing,
            content: content.into_any_element(),
            scroll: None,
            run: Rc::new(run),
            titles: [
                "Pull to refresh".into(),
                "Release to refresh".into(),
                "Refreshing".into(),
            ],
        }
    }
    pub fn labels(mut self, titles: [SharedString; 3]) -> Self {
        self.titles = titles;
        self
    }
    pub fn track_scroll(mut self, scroll: &ScrollHandle) -> Self {
        self.scroll = Some(scroll.clone());
        self
    }
}
impl RenderOnce for RefreshControl {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            refreshing,
            content,
            scroll,
            run,
            titles,
        } = self;
        let p = Palette::get(cx);
        let state = w.use_keyed_state(id, cx, |w, cx: &mut Context<Pull>| {
            cx.observe_window_activation(w, |s, w, cx| {
                if !w.is_window_active() {
                    s.cancel(cx)
                }
            })
            .detach();
            Pull::default()
        });
        let top = move || scroll.as_ref().is_none_or(|h| h.offset().y >= px(-0.5));
        let (dy, ready) = state.update(cx, |s, cx| {
            if refreshing || !top() {
                s.start = None;
                s.offset = 0.;
            }
            let target = if refreshing { REST } else { 0. };
            let delta = if s.start.is_some() {
                s.offset
            } else {
                s.slide.width(target, w, cx)
            };
            (delta, s.offset >= REST)
        });
        let label = titles[if refreshing { 2 } else { usize::from(ready) }].clone();
        let release = run.clone();
        let up = top.clone();
        let show = refreshing || dy > 0.5;
        let header = row()
            .absolute()
            .top(px(dy - REST))
            .w_full()
            .h(px(REST))
            .justify_center()
            .gap(px(8.))
            .opacity((dy / (REST * 0.7)).clamp(0., 1.))
            .when_else(
                refreshing,
                |d| d.child(ActivityIndicator::new().size(20.)),
                |d| {
                    d.child(icon(Symbol::ArrowDown, 18., p.muted).with_transformation(
                        Transformation::rotate(radians(if cx.reduce_motion() {
                            0.
                        } else {
                            std::f32::consts::PI * (dy / REST).clamp(0., 1.)
                        })),
                    ))
                },
            )
            .child(text(label.clone(), 13., p.muted));
        targets(
            id,
            div()
                .size_full()
                .relative()
                .overflow_hidden()
                .child(div().size_full().relative().top(px(dy)).child(content))
                .when(show, |d| d.child(header)),
        )
        .id(id)
        .focusable()
        .tab_stop(true)
        .role(Role::Group)
        .aria_label(label)
        .aria_keyshortcuts("F5")
        .focus_visible(move |s| s.rounded(p.radius(9., 19.)).shadow(focus_ring(p.blue)))
        .on_mouse_down(
            MouseButton::Left,
            w.listener_for(&state, move |s, e: &MouseDownEvent, _, cx| {
                if !refreshing && top() {
                    s.start = Some(e.position);
                    s.offset = 0.;
                    cx.notify()
                }
            }),
        )
        .on_mouse_move(w.listener_for(&state, |s, e: &MouseMoveEvent, _, cx| {
            if e.pressed_button == Some(MouseButton::Left) {
                s.track(e.position, cx)
            } else {
                s.cancel(cx)
            }
        }))
        .on_mouse_up(
            MouseButton::Left,
            w.listener_for(&state, move |s, e: &MouseUpEvent, w, cx| {
                if s.start.is_some() {
                    s.track(e.position, cx);
                    let fire = s.offset >= REST && !refreshing && up();
                    s.cancel(cx);
                    if fire {
                        release(&(), w, cx);
                        cx.stop_propagation();
                    }
                }
            }),
        )
        .on_mouse_up_out(
            MouseButton::Left,
            w.listener_for(&state, |s, _, _, cx| s.cancel(cx)),
        )
        .on_mouse_exit(w.listener_for(&state, |s, _, _, cx| s.cancel(cx)))
        .on_key_down(w.listener_for(&state, move |s, e: &KeyDownEvent, w, cx| {
            match e.keystroke.key.as_str() {
                "f5" if !refreshing && !e.is_held => {
                    s.cancel(cx);
                    run(&(), w, cx)
                }
                "escape" if s.start.is_some() => s.cancel(cx),
                _ => return,
            }
            w.prevent_default();
            cx.stop_propagation()
        }))
    }
}
#[cfg(test)]
mod tests {
    use super::{REST, TRIGGER, distance};
    #[test]
    fn release_threshold_and_resistance() {
        assert_eq!(distance(-30.), 0.);
        assert_eq!(distance(TRIGGER), REST);
        assert!(distance(TRIGGER - 0.1) < REST);
        assert!(distance(TRIGGER + 0.1) > REST);
        assert!(distance(100000.) < REST * 1.6);
    }
}
