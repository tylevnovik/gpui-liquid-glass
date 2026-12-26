//! Transient, continuous slider for a discrete one-based page editor.
use super::*;

const PAD: f32 = 15.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seek {
    Preview(usize),
    Cancel,
    Commit(usize),
}

type Action = Rc<dyn Fn(&Seek, &mut Window, &mut App)>;

#[derive(gpui::IntoElement)]
pub(crate) struct Scrubber {
    pub id: &'static str,
    pub label: &'static str,
    pub page: usize,
    pub last: usize,
    pub width: f32,
    pub seek: Action,
}

#[derive(Default)]
struct State {
    bounds: Bounds<Pixels>,
    contact: Option<(f32, usize)>,
    grip: Grip<usize>,
    motion: Liquid,
    hover: Slide,
    over: bool,
}

fn page_at(x: f32, width: f32, last: usize) -> usize {
    let ratio = ((x - PAD) / (width - 2. * PAD).max(1.)).clamp(0., 1.);
    let end = last.saturating_sub(1);
    1usize
        .saturating_add((ratio as f64 * end as f64).round() as usize)
        .min(last.max(1))
}

fn center(page: usize, width: f32, last: usize) -> f32 {
    PAD + (width - 2. * PAD) * (page - 1) as f32 / last.saturating_sub(1).max(1) as f32
}

impl State {
    fn sample(&self, at: Point<Pixels>, last: usize) -> (f32, usize) {
        let width = self.bounds.size.width.into();
        let (x, page) = self.grip.sample(f32::from(at.x - self.bounds.left()), |x| {
            page_at(x, width, last)
        });
        (x, page.min(last.max(1)))
    }

    fn preview(&mut self, at: Point<Pixels>, last: usize, cx: &mut Context<Self>) -> Option<Seek> {
        let (x, page) = self.sample(at, last);
        let previous = self.contact.replace((x, page));
        cx.notify();
        previous
            .is_none_or(|(_, p)| p != page)
            .then_some(Seek::Preview(page))
    }

    fn finish(
        &mut self,
        at: Option<Point<Pixels>>,
        last: usize,
        cx: &mut Context<Self>,
    ) -> Option<Seek> {
        self.contact.take()?;
        cx.notify();
        Some(match at {
            Some(at) => {
                let (x, page) = self.sample(at, last);
                let width: f32 = self.bounds.size.width.into();
                self.motion.release(x.clamp(PAD - 12., width - PAD + 12.));
                Seek::Commit(page)
            }
            None => Seek::Cancel,
        })
    }
}

impl RenderOnce for Scrubber {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::get(cx);
        let Self {
            id,
            label,
            page,
            last,
            width,
            seek,
        } = self;
        let width = f32::from(w.pixel_snap(px(width)));
        let cancel = seek.clone();
        let state = w.use_keyed_state((id, 12usize), cx, |w, cx: &mut Context<State>| {
            cx.observe_window_activation(w, move |s, w, cx| {
                if !w.is_window_active()
                    && let Some(event) = s.finish(None, last, cx)
                {
                    cancel(&event, w, cx);
                }
            })
            .detach();
            State::default()
        });
        let (body, hover, held) = state.update(cx, |s, cx| {
            let held = s.contact.is_some();
            let x = s
                .contact
                .map_or_else(|| center(page, width, last), |(x, _)| x);
            let dy = f32::from(w.mouse_position().y - s.bounds.center().y);
            let body = s.motion.frame(
                Target {
                    center: x.clamp(PAD - 12., width - PAD + 12.),
                    length: 26.,
                    sideways: if held {
                        (dy * 0.26).clamp(-3.5, 3.5)
                    } else {
                        0.
                    },
                    held,
                },
                w,
                cx,
            );
            (body, s.hover.level(s.over, w, cx), held)
        });
        let clear = if p.glass { body.glass } else { 0. };
        let lift = body.lift * if p.glass { 1. } else { 0.24 };
        let x = resist(body.center, PAD, width - PAD, 7.);
        let length = (body.length + hover * (1. - clear) + lift * 16.) * (1. + body.strain);
        let height = (18. + hover * (1. - clear) + lift * 11.) / (1. + body.strain * 0.76);
        let progress = x.clamp(PAD, width - PAD);
        let rail = div()
            .relative()
            .size_full()
            .child(
                div()
                    .absolute()
                    .left(px(3.))
                    .right(px(3.))
                    .top(px(13.))
                    .h(px(6.))
                    .rounded_full()
                    .bg(p.shade(if p.dark { 65 } else { 39 }))
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .w(px(progress - 3.))
                            .h_full()
                            .rounded_full()
                            .bg(p.action_fill()),
                    ),
            )
            .child(knob(
                p,
                body,
                clear,
                lift,
                point(px(x), px(16.)),
                size(px(length), px(height)),
            ));

        let measure = state.clone();
        let start = seek.clone();
        let release = seek.clone();
        let cancel = seek.clone();
        div()
            .relative()
            .w(px(width))
            .h(px(32.))
            .flex_shrink_0()
            .cursor_pointer()
            .on_children_prepainted(move |b, _, cx| {
                #[cfg(feature = "capture")]
                crate::capture::record("page-slider", &b[..1], cx);
                measure.update(cx, |s, _| s.bounds = b[0]);
            })
            .id((id, 12usize))
            .role(Role::Slider)
            .aria_label(label)
            .aria_value(format!("{page} / {last}"))
            .on_hover(w.listener_for(&state, |s, over: &bool, _, cx| {
                s.over = *over;
                cx.notify();
            }))
            .on_mouse_down(
                MouseButton::Left,
                w.listener_for(&state, move |s, e: &MouseDownEvent, w, cx| {
                    w.prevent_default();
                    s.motion.press();
                    s.grip = Grip::new(
                        f32::from(e.position.x - s.bounds.left()),
                        center(page, s.bounds.size.width.into(), last),
                        page,
                    );
                    if let Some(event) = s.preview(e.position, last, cx) {
                        start(&event, w, cx);
                    }
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                w.listener_for(&state, move |s, e: &MouseUpEvent, w, cx| {
                    if let Some(event) = s.finish(Some(e.position), last, cx) {
                        cx.stop_propagation();
                        release(&event, w, cx);
                    }
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                w.listener_for(&state, move |s, _, w, cx| {
                    if let Some(event) = s.finish(None, last, cx) {
                        cancel(&event, w, cx);
                    }
                }),
            )
            .child(rail)
            .when(held, |d| {
                d.child(drag_events(move |at, w, cx| {
                    let event = state.update(cx, |s, cx| {
                        s.contact?;
                        match at {
                            Some(at) => s.preview(at, last, cx),
                            None => s.finish(None, last, cx),
                        }
                    });
                    if let Some(event) = event {
                        seek(&event, w, cx);
                    }
                }))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::{Grip, center, page_at};

    #[test]
    fn picking_up_the_thumb_off_center_keeps_the_page_and_both_ends_reachable() {
        let x = center(103, 224., 3425);
        for at in [x - 12., x, x + 12.] {
            let grip = Grip::new(at, x, 103);
            let page = |at| grip.sample(at, |x| page_at(x, 224., 3425)).1;
            assert_eq!(page(at), 103);
            assert_eq!(page(0.), 1);
            assert_eq!(page(224.), 3425);
        }
        assert_eq!(Grip::new(100., x, 103).sample(100., |_| 0), (100., 0));
    }
    #[test]
    fn press_and_release_on_a_fractional_rail_cannot_change_the_page() {
        let width = 279. / 1.25;
        assert_eq!(page_at(center(1713, 223., 3425), width, 3425), 1711);
        for (page, last) in [(1713, 3425), (17_000_011, 100_000_000)] {
            let x = center(page, width, last);
            for at in [x - 9., x, x + 9.] {
                let grip = Grip::new(at, x, page);
                assert_eq!(grip.sample(at, |x| page_at(x, width, last)).1, page);
                assert!(grip.sample(at + 2., |x| page_at(x, width, last)).1 > page);
            }
        }
    }
    #[test]
    fn rail_is_one_based_and_rounds_to_the_nearest_page() {
        for width in [108., 224.] {
            for last in [1, 2, 15, 3425] {
                assert_eq!(page_at(-10., width, last), 1);
                assert_eq!(page_at(width + 10., width, last), last);
                for page in 1..=last {
                    assert_eq!(page_at(center(page, width, last), width, last), page);
                }
            }
        }
    }
}
