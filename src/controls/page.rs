//! A short sequence of pages. Scrubbing previews immediately. The host can
//! omit slide transitions during a preview, then commit once on release.
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageChange {
    Preview(usize),
    Select(usize),
    Cancel,
}

#[derive(gpui::IntoElement)]
pub struct PageControl {
    id: &'static str,
    label: SharedString,
    count: usize,
    selected: usize,
    change: Handler<PageChange>,
    hide_for_single: bool,
}

impl PageControl {
    /// Page numbers are zero-based. Long sequences display a moving window.
    pub fn new(
        id: &'static str,
        label: impl Into<SharedString>,
        count: usize,
        selected: usize,
        change: impl Fn(&PageChange, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            label: label.into(),
            count,
            selected: selected.min(count.saturating_sub(1)),
            change: Rc::new(change),
            hide_for_single: true,
        }
    }
    pub fn show_single(mut self) -> Self {
        self.hide_for_single = false;
        self
    }
}

const DOTS: usize = 9;
const PITCH: f32 = 19.;
const PAD: f32 = 10.;

#[derive(Default)]
struct Contact {
    lefts: Vec<Pixels>,
    preview: Option<usize>,
    start: usize,
    lift: Slide,
    action: Option<Handler<PageChange>>,
}

impl Contact {
    fn visible(&self, selected: usize, count: usize) -> std::ops::Range<usize> {
        // Scrubbing moves the highlight, not the pages under the pointer.
        let first = if self.preview.is_some() {
            self.start
        } else {
            selected.saturating_sub(DOTS / 2)
        };
        let start = first.min(count.saturating_sub(DOTS));
        start..start + count.min(DOTS)
    }

    fn index(&self, x: Pixels) -> Option<usize> {
        // Adjacent cells share a boundary. Its first pixel belongs to the
        // cell on the right. Padding selects the nearest *visible* page.
        let slot = self
            .lefts
            .partition_point(|&left| left <= x)
            .saturating_sub(1);
        self.lefts.get(slot).map(|_| self.start + slot)
    }

    fn track(&mut self, point: Point<Pixels>, w: &mut Window, cx: &mut Context<Self>) {
        let Some(next) = self.index(point.x) else {
            return;
        };
        if self.preview != Some(next) {
            self.preview = Some(next);
            if let Some(action) = &self.action {
                (action)(&PageChange::Preview(next), w, cx)
            }
            cx.notify();
        }
    }
    fn finish(&mut self, commit: bool, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(i) = self.preview.take() {
            if let Some(action) = &self.action {
                (action)(
                    &if commit {
                        PageChange::Select(i)
                    } else {
                        PageChange::Cancel
                    },
                    w,
                    cx,
                );
            }
            cx.notify()
        }
    }
}

impl RenderOnce for PageControl {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            label,
            count,
            selected,
            change,
            hide_for_single,
        } = self;
        if count == 0 || (count == 1 && hide_for_single) {
            return div().into_any_element();
        }
        let p = Palette::get(cx);
        let contact = w.use_keyed_state(id, cx, |w, cx: &mut Context<Contact>| {
            cx.observe_window_activation(w, |s, w, cx| {
                if !w.is_window_active() {
                    s.finish(false, w, cx)
                }
            })
            .detach();
            Contact::default()
        });
        let (preview, range, lift) = contact.update(cx, |s, cx| {
            s.action = Some(change.clone());
            if s.preview.is_some_and(|i| i >= count) {
                s.preview = None;
            }
            (
                s.preview,
                s.visible(selected, count),
                s.lift.pressure(s.preview.is_some(), w, cx),
            )
        });
        let current = preview.unwrap_or(selected);
        let first = range.start;
        let dots = range.clone().map(|i| {
            let far = (i == range.start && i != 0) || (i + 1 == range.end && i + 1 < count);
            let on = i == current;
            let r = if on {
                8. + 2. * lift
            } else if far {
                4.
            } else {
                6.8
            };
            row()
                .id(("page", i))
                .w(px(PITCH))
                .h(px(32.))
                .justify_center()
                .child(
                    div()
                        .size(px(r))
                        .rounded_full()
                        .bg(tint(p.ink, if on { 244 } else { 79 })),
                )
        });
        let measure = contact.clone();
        let darken = lift.clamp(0., 1.);
        row()
            .relative()
            .h(px(36.))
            .px(px(PAD))
            .flex_shrink_0()
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .glass_surface(p, Glass::Regular, px(18.), p.sheet_fill())
                    .shadow(p.floating_shadow(false))
                    .when(darken > 0., |d| {
                        d.child(
                            div()
                                .absolute()
                                .inset(px(-2. * darken))
                                .rounded_full()
                                .bg(p.material(Glass::Contact, tint(p.blue, 32)))
                                .opacity(darken),
                        )
                    }),
            )
            .children(dots)
            .on_children_prepainted(move |b, _, cx| {
                // The background is child zero. Use actual device-snapped
                // cell positions instead of adding an unsnapped pitch.
                measure.update(cx, |s, _| {
                    s.start = first;
                    s.lefts.clear();
                    s.lefts.extend(b[1..].iter().map(|cell| cell.left()));
                });
                #[cfg(feature = "capture")]
                crate::capture::record(id, &b[1..], cx);
            })
            .id(id)
            .cursor_pointer()
            .rounded_full()
            .role(Role::Slider)
            .aria_label(label)
            .aria_value(format!("{} / {count}", current + 1))
            .aria_min_numeric_value(1.)
            .aria_max_numeric_value(count as f64)
            .aria_numeric_value((current + 1) as f64)
            .focusable()
            .tab_stop(true)
            .focus_visible(move |s| s.shadow(focus_ring(p.blue)))
            .on_mouse_down(
                MouseButton::Left,
                w.listener_for(&contact, |s, e: &MouseDownEvent, w, cx| {
                    s.lift.press();
                    s.track(e.position, w, cx);
                }),
            )
            .on_mouse_move(w.listener_for(&contact, |s, e: &MouseMoveEvent, w, cx| {
                if s.preview.is_some() && e.pressed_button == Some(MouseButton::Left) {
                    s.track(e.position, w, cx);
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                w.listener_for(&contact, |s, e: &MouseUpEvent, w, cx| {
                    if s.preview.is_some() {
                        s.track(e.position, w, cx);
                        s.finish(true, w, cx);
                    }
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                w.listener_for(&contact, |s, _, w, cx| s.finish(false, w, cx)),
            )
            .on_mouse_exit(w.listener_for(&contact, |s, _, w, cx| s.finish(false, w, cx)))
            .on_key_down(w.listener_for(&contact, move |s, e: &KeyDownEvent, w, cx| {
                let next = match e.keystroke.key.as_str() {
                    "left" | "up" => selected.saturating_sub(1),
                    "right" | "down" => (selected + 1).min(count - 1),
                    "home" => 0,
                    "end" => count - 1,
                    "escape" if s.preview.is_some() => {
                        s.finish(false, w, cx);
                        cx.stop_propagation();
                        return;
                    }
                    _ => return,
                };
                if next != selected {
                    change(&PageChange::Select(next), w, cx);
                }
                w.prevent_default();
                cx.stop_propagation()
            }))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{Contact, DOTS, px};
    #[test]
    fn page_windows_and_edges() {
        let s = Contact::default();
        assert_eq!(s.visible(0, 0), 0..0);
        assert_eq!(s.visible(0, 3), 0..3);
        assert_eq!(s.visible(12, 25), 8..17);
        assert_eq!(s.visible(24, 25), 16..25);
        assert_eq!(s.index(px(0.)), None);
    }

    #[test]
    fn scrubbing_keeps_the_same_nine_pages_until_commit_or_cancel() {
        let mut s = Contact {
            lefts: (0..DOTS).map(|i| px(10. + 19. * i as f32)).collect(),
            ..Default::default()
        };
        let original = s.visible(9, 20);
        assert_eq!(original, 5..14);
        s.start = original.start;
        for (slot, page) in [(8, 13), (0, 5), (7, 12), (8, 13)] {
            let x = s.lefts[slot] + px(9.);
            s.preview = s.index(x);
            assert_eq!(s.preview, Some(page));
            let shown = s.visible(page, 20);
            assert_eq!(shown, original);
            assert_eq!(shown.start + slot, s.index(x).unwrap());
        }
        let committed = s.preview.take().unwrap();
        assert_eq!(s.visible(committed, 20), 9..18);
        assert_eq!(s.visible(9, 20), original);
    }

    #[test]
    fn snapped_slot_edges_and_padding_never_select_hidden_pages() {
        // 150% scale, 28 device pixels per slot rather than 19 * 1.5.
        let dip = |x: usize| px(x as f32 / 1.5);
        let s = Contact {
            start: 5,
            lefts: (0..DOTS).map(|i| dip(115 + i * 28)).collect(),
            ..Default::default()
        };
        for slot in 0..DOTS {
            let left = 115 + slot * 28;
            assert_eq!(s.index(dip(left)), Some(5 + slot));
            assert_eq!(s.index(dip(left + 27)), Some(5 + slot));
        }
        assert_eq!(s.index(dip(100)), Some(5));
        assert_eq!(s.index(dip(115 + DOTS * 28 + 10)), Some(13));
    }
}
