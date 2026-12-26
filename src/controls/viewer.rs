//! A compact icon strip with one large, temporary, noninteractive label.
use super::*;

#[derive(Clone, Copy)]
struct Hold {
    origin: &'static str,
    since: Instant,
    threshold: Duration,
}
impl Hold {
    fn expanded(self, now: Instant) -> bool {
        now.saturating_duration_since(self.since) >= self.threshold
    }
    fn release(self, now: Instant, over: &str) -> bool {
        self.origin == over || self.expanded(now)
    }
}
#[derive(Default)]
struct State {
    down: Option<Hold>,
    wake: Option<Task<()>>,
    highlight: Option<&'static str>,
    last: Option<(&'static str, Symbol)>,
    key: bool,
    bounds: Vec<Bounds<Pixels>>,
    motion: motion::menu::Motion,
}
impl State {
    fn cancel(&mut self, cx: &mut Context<Self>) {
        if self.highlight.take().is_some() || self.down.is_some() || self.key {
            self.down = None;
            self.wake = None;
            self.key = false;
            cx.notify();
        }
    }
    fn hit<T>(&self, at: Point<Pixels>, items: &[BarAction<T>]) -> Option<usize> {
        let i = self.bounds.iter().position(|b| b.contains(&at))?;
        (!items.get(i)?.disabled).then_some(i)
    }
    fn show<T>(
        &mut self,
        items: &[BarAction<T>],
        w: &Window,
        cx: &App,
    ) -> Option<(&'static str, Symbol, motion::menu::Frame)> {
        let pending = self.down.is_some_and(|h| !h.expanded(motion::now()));
        let over = items
            .iter()
            .find(|item| !item.disabled && Some(item.key) == self.highlight);
        let active = over.filter(|_| self.key || self.down.is_some() && !pending);
        if let Some(item) = active {
            self.last = Some((item.title, item.icon));
        }
        self.motion.toward(active.is_some());
        let frame = self.motion.draw(w, cx)?;
        let (title, icon) = self.last?;
        Some((title, icon, frame))
    }
}

/// Hold an icon to see its enlarged symbol and title. While the label is
/// visible, slide across adjacent items to explore, release to run one,
/// or leave the strip to cancel. F1 previews a focused item without acting.
#[derive(gpui::IntoElement)]
pub struct LargeContentViewer<T: 'static> {
    id: &'static str,
    items: Vec<BarAction<T>>,
    run: Handler<T>,
    delay: Duration,
}
impl<T: 'static> LargeContentViewer<T> {
    pub fn new(
        id: &'static str,
        items: impl IntoIterator<Item = BarAction<T>>,
        run: impl Fn(&T, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            items: items.into_iter().collect(),
            run: Rc::new(run),
            delay: Duration::from_millis(420),
        }
    }
    pub fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay.clamp(Duration::from_millis(150), Duration::from_secs(2));
        self
    }
}
impl<T: 'static> RenderOnce for LargeContentViewer<T> {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            items,
            run,
            delay,
        } = self;
        let p = Palette::get(cx);
        let state = w.use_keyed_state(id, cx, |w, cx: &mut Context<State>| {
            cx.observe_window_activation(w, |s, w, cx| {
                if !w.is_window_active() {
                    s.cancel(cx)
                }
            })
            .detach();
            State::default()
        });
        let hud = state.update(cx, |s, cx| s.show(&items, w, cx));
        let items = Rc::new(items);
        let mut strip = crate::surfaces::toolbar(p)
            .relative()
            .h(px(54.))
            .rounded_full();
        for (i, item) in items.iter().enumerate() {
            let key = item.key;
            let hot = state.read(cx).highlight == Some(key);
            let all = items.clone();
            let invoke = run.clone();
            let button = if item.disabled {
                row().id(key).role(Role::Button).opacity(0.42)
            } else {
                tap(key)
                    .relative()
                    .with_feedback(p.feedback())
                    .on_click(move |e, w, cx| {
                        if !matches!(e, ClickEvent::Mouse(_)) {
                            invoke(&all[i].action, w, cx)
                        }
                    })
                    .on_mouse_down(
                        MouseButton::Left,
                        w.listener_for(&state, move |s, _, _, cx| {
                            s.key = false;
                            s.down = Some(Hold {
                                origin: key,
                                since: motion::now(),
                                threshold: delay,
                            });
                            // A hold has no intermediate animation. Wake once at
                            // the deadline. Cancelling the hold drops this task.
                            let deadline = Instant::now() + delay;
                            s.wake = Some(cx.spawn(async move |state, cx| {
                                // A platform timer can round down to a millisecond.
                                // Do not miss the threshold on an otherwise still window.
                                while let Some(wait) =
                                    deadline.checked_duration_since(Instant::now())
                                {
                                    cx.background_executor()
                                        .timer(wait.max(Duration::from_millis(1)))
                                        .await;
                                }
                                let _ = state.update(cx, |_, cx| cx.notify());
                            }));
                            s.highlight = Some(key);
                            cx.notify()
                        }),
                    )
                    .on_key_down(w.listener_for(&state, move |s, e: &KeyDownEvent, _, cx| {
                        if e.keystroke.key == "f1" && s.down.is_none() {
                            s.key = true;
                            s.highlight = Some(key);
                            cx.stop_propagation();
                            cx.notify()
                        }
                    }))
            };
            strip = strip.child(
                button
                    .size(px(44.))
                    .rounded_full()
                    .justify_center()
                    .aria_label(item.title)
                    .when(item.selected, |d| d.aria_selected(true))
                    .when(item.selected || hot, |d| {
                        d.bg(tint(p.blue, if hot { 51 } else { 24 }))
                    })
                    .child(icon(
                        item.icon,
                        21.,
                        if item.selected || hot { p.blue } else { p.ink },
                    ))
                    .a11y_disabled(item.disabled),
            );
        }
        let measure = state.clone();
        let drag = items.clone();
        let strip = strip
            .on_children_prepainted(move |b, _, cx| {
                #[cfg(feature = "capture")]
                crate::capture::record(id, &b, cx);
                measure.update(cx, |s, _| s.bounds = b);
            })
            .id(id)
            .role(Role::Group)
            .on_mouse_move(w.listener_for(&state, move |s, e: &MouseMoveEvent, _, cx| {
                if let Some(hold) = s.down {
                    if e.pressed_button != Some(MouseButton::Left) {
                        s.cancel(cx);
                        return;
                    }
                    let next = s
                        .hit(e.position, &drag)
                        .map(|i| drag[i].key)
                        .filter(|&key| hold.release(motion::now(), key));
                    if next != s.highlight {
                        s.highlight = next;
                        cx.notify()
                    }
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                w.listener_for(&state, move |s, e: &MouseUpEvent, w, cx| {
                    let Some(hold) = s.down else {
                        return;
                    };
                    s.cancel(cx);
                    if let Some(i) = s.hit(e.position, &items)
                        && hold.release(motion::now(), items[i].key)
                    {
                        run(&items[i].action, w, cx)
                    }
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                w.listener_for(&state, |s, _, _, cx| s.cancel(cx)),
            )
            .on_mouse_exit(w.listener_for(&state, |s, _, _, cx| {
                if s.down.is_some() {
                    s.cancel(cx)
                }
            }))
            .on_key_down(w.listener_for(&state, |s, e: &KeyDownEvent, _, cx| {
                if e.keystroke.key == "escape" && (s.down.is_some() || s.key) {
                    cx.stop_propagation();
                    s.cancel(cx)
                } else if s.key && e.keystroke.key != "f1" {
                    s.cancel(cx)
                }
            }))
            .on_key_up(w.listener_for(&state, |s, e: &KeyUpEvent, _, cx| {
                if s.key && e.keystroke.key == "f1" {
                    s.cancel(cx)
                }
            }));
        let mut wrapper = row().relative().child(strip);
        if let Some((title, sym, f)) = hud {
            let panel = col()
                .w(px(220. + 26. * f.width))
                .h(px(168. + 32. * f.height))
                .p(px(16.))
                .gap(px(19.))
                .glass_surface(p, Glass::Regular, p.radius(16., 46.), p.sheet_fill())
                .items_center()
                .justify_center()
                .shadow(p.floating_shadow(true))
                .opacity(f.depth)
                .child(icon(sym, 56. + 14. * f.height, p.ink))
                .child(bold(title, 23., p.ink).max_w_full().truncate());
            // Center by default. If that would hide the targets, shift the
            // viewer just far enough to preserve the whole strip.
            let screen = w.viewport_size();
            let dy = state.read(cx).bounds.first().map_or(px(0.), |b| {
                let mid = screen.height * 0.5;
                let above = b.top() - px(123.);
                let below = b.bottom() + px(123.);
                if above >= mid || below <= mid {
                    px(0.)
                } else if above >= px(111.)
                    && (b.center().y >= mid || below > screen.height - px(111.))
                {
                    above - mid
                } else if below <= screen.height - px(111.) {
                    below - mid
                } else {
                    px(0.)
                }
            });
            let center = row()
                .size_full()
                .justify_center()
                .child(panel.relative().top(dy));
            #[cfg(feature = "capture")]
            let center = center.on_children_prepainted(move |b, _, cx| {
                crate::capture::record(&format!("{id}-hud"), &b, cx)
            });
            wrapper = wrapper.child(window_layer(center, w));
        }
        wrapper
    }
}

#[cfg(test)]
mod tests {
    use super::{Duration, Hold, Instant};
    #[test]
    fn sliding_to_another_action_requires_a_hold() {
        let since = Instant::now();
        let h = Hold {
            origin: "pin",
            since,
            threshold: Duration::from_millis(420),
        };
        assert!(h.release(since, "pin"));
        assert!(!h.release(since + Duration::from_millis(419), "copy"));
        assert!(h.release(since + Duration::from_millis(420), "copy"));
    }
}
