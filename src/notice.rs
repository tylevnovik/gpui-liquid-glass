//! In-window feedback that keeps the surrounding content in place.
//! The status surface never participates in document or form layout.
use crate::components::*;
use gpui_kit::{
    assets::IconName as G,
    component::{Sizable, spinner::Spinner},
    prelude::*,
    *,
};
use std::time::{Duration, Instant};

const EXIT: Duration = Duration::from_millis(150);
const ENTER: Duration = Duration::from_millis(390);

pub enum Placement {
    AboveCard,
    Workspace { sidebar: f32 },
    Bottom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Done,
    Progress,
    Attention,
    Error,
}

struct Message {
    kind: Kind,
    text: String,
    start: Instant,
    deadline: Option<Instant>,
    hover: Option<Instant>,
    closing: Option<Instant>,
    wake: Option<Task<()>>,
}

impl Message {
    fn new(kind: Kind, text: String, now: Instant) -> Self {
        // Allow a longer read for a file name or import summary. Anything
        // requiring a decision or a correction stays until acknowledged.
        let deadline = (kind == Kind::Done)
            .then(|| now + Duration::from_millis(2400 + 75 * text.chars().count().min(48) as u64));
        Self {
            kind,
            text,
            start: now,
            deadline,
            hover: None,
            closing: None,
            wake: None,
        }
    }

    fn dismiss(&mut self, now: Instant) {
        self.closing.get_or_insert(now);
        self.wake = None;
    }

    fn hover(&mut self, over: bool, now: Instant) {
        if self.deadline.is_none() || self.closing.is_some() {
            return;
        }
        if over {
            self.hover.get_or_insert(now);
            self.wake = None;
        } else if let (Some(since), Some(end)) = (self.hover.take(), &mut self.deadline) {
            *end += now.duration_since(since);
        }
    }

    fn tick(&mut self, now: Instant, reduced: bool) -> bool {
        if self.hover.is_none()
            && let Some(deadline) = self.deadline
            && now >= deadline
        {
            self.dismiss(deadline);
        }
        self.closing
            .is_none_or(|t| !reduced && now.duration_since(t) < EXIT)
    }
}

#[derive(Default)]
pub struct Notice(Option<Message>);

impl Notice {
    pub fn done(&mut self, text: impl Into<String>) {
        self.present(Kind::Done, text.into());
    }
    pub fn attention(&mut self, text: impl Into<String>) {
        self.present(Kind::Attention, text.into());
    }
    pub fn error(&mut self, text: impl Into<String>) {
        self.present(Kind::Error, text.into());
    }
    pub fn progress(&mut self, text: impl Into<String>) {
        self.present(Kind::Progress, text.into());
    }

    fn present(&mut self, kind: Kind, text: String) {
        let now = crate::motion::now();
        let mut next = Message::new(kind, text, now);
        if let Some(prev) = &self.0
            && prev.text == next.text
            && prev.kind == kind
            // Dispatch clears a previous receipt just before running a command.
            && prev.closing.is_none_or(|at| now.duration_since(at) < Duration::from_millis(16))
            && (prev.hover.is_some() || prev.deadline.is_none_or(|end| end > now))
        {
            // Repeated copy clicks extend the same receipt without stacking it.
            next.start = prev.start;
            next.hover = prev.hover.map(|_| now);
        }
        self.0 = Some(next);
    }

    pub fn clear(&mut self) {
        if let Some(m) = &mut self.0 {
            m.dismiss(crate::motion::now());
        }
    }
    pub fn dismissible(&self) -> bool {
        self.0
            .as_ref()
            .is_some_and(|m| m.closing.is_none() && m.kind != Kind::Progress)
    }
    pub fn failure(&self) -> Option<&str> {
        self.0
            .as_ref()
            .filter(|m| m.kind == Kind::Error && m.closing.is_none())
            .map(|m| m.text.as_str())
    }

    pub fn layer<V: 'static>(
        &mut self,
        placement: Placement,
        w: &Window,
        cx: &mut Context<V>,
        access: fn(&mut V) -> &mut Notice,
    ) -> Option<Div> {
        let now = crate::motion::now();
        let reduced = cx.reduce_motion();
        let m = self.0.as_mut()?;
        if !m.tick(now, reduced) {
            self.0 = None;
            return None;
        }
        if let Some(end) = m.deadline
            && m.hover.is_none()
            && m.wake.is_none()
            && m.closing.is_none()
        {
            // No frame timer while the message is at rest. Dropping this one
            // task on replacement also prevents a stale timeout closing a new one.
            let timer = cx
                .background_executor()
                .timer(end.saturating_duration_since(now));
            m.wake = Some(cx.spawn(async move |view, cx| {
                timer.await;
                let _ = view.update(cx, |_, cx| cx.notify());
            }));
        }
        let age = now.duration_since(m.start);
        let lift = rise(age, reduced, w);
        let mut out = 0.;
        if let Some(at) = m.closing {
            w.request_animation_frame();
            out = now.duration_since(at).as_secs_f32() / EXIT.as_secs_f32();
        }
        let p = Palette::get(cx);
        let interrupt = matches!(m.kind, Kind::Attention | Kind::Error);
        let label = m.text.clone();
        let glyph = match m.kind {
            Kind::Progress => activity(p.blue, reduced),
            Kind::Error => mark("!", if p.dark { 0xf2645e } else { 0xdc413d }),
            Kind::Attention => icon(G::Info, 21., p.blue).into_any_element(),
            Kind::Done => checkmark(age, reduced),
        };
        let surface = row();
        #[cfg(feature = "capture")]
        let surface = surface.on_children_prepainted(|bounds, _, cx| {
            crate::capture::record("notice-parts", &bounds, cx)
        });
        let login = matches!(placement, Placement::AboveCard);
        let mut surface = surface
            .id("feedback")
            .role(if interrupt { Role::Alert } else { Role::Status })
            .aria_label(label.clone())
            .block_mouse_except_scroll()
            .max_w(px(if login { 476. } else { 420. }))
            .min_h(px(44.))
            .gap(px(10.))
            .pl(px(13.))
            .pr(px(if interrupt { 10. } else { 18. }))
            .py(px(9.))
            .rounded(p.radius(12., 28.))
            .shadow(shadow(p))
            .bg(p.material(Glass::Frosted, rgb(p.sheet)))
            .when(!p.glass, |s| s.border_1().border_color(p.stroke()))
            .child(glyph)
            .child(
                text(label, 14., p.ink)
                    .font_weight(FontWeight::MEDIUM)
                    .line_height(px(20.))
                    .id("message-text")
                    .max_h(px(if login { 60. } else { 120. }))
                    .overflow_y_scroll(),
            );
        if interrupt {
            surface = surface.child(
                row()
                    .id("dismiss-notice")
                    .focusable()
                    .tab_stop(true)
                    .focus_visible(move |s| s.shadow(focus_ring(p.blue)))
                    .role(Role::Button)
                    .aria_label(crate::components::Labels::get(cx).dismiss)
                    .size(px(27.))
                    .flex_shrink_0()
                    .rounded_full()
                    .justify_center()
                    .cursor_pointer()
                    .relative()
                    .bg(p.shade(if p.dark { 23 } else { 14 }))
                    .child(p.feedback())
                    .child(icon(G::X, 14., p.muted))
                    .on_mouse_down(MouseButton::Left, |_, w, cx| {
                        w.prevent_default();
                        cx.stop_propagation();
                    })
                    .on_click(cx.listener(move |v, _, _, cx| {
                        cx.stop_propagation();
                        access(v).clear();
                        cx.notify();
                    })),
            );
        } else if m.kind == Kind::Done {
            surface = surface.on_hover(cx.listener(move |v, over: &bool, _, cx| {
                if let Some(m) = &mut access(v).0 {
                    m.hover(*over, crate::motion::now());
                    cx.notify();
                }
            }));
        }
        // Leave the search box, toolbar and navigation tabs usable even at
        // the minimum window size. Only the login screen has a free top edge.
        let offset = 17. * (1. - lift) + 9. * out * out;
        let place = row()
            .absolute()
            .right_0()
            .justify_center()
            .opacity((lift * 1.5).clamp(0., 1.) * (1. - out * out));
        let place = match placement {
            Placement::AboveCard => place.left_0().top(px(56. - offset)),
            Placement::Workspace { sidebar } => place.left(px(sidebar)).bottom(px(24. - offset)),
            Placement::Bottom => place.left_0().bottom(px(44. - offset)),
        };
        #[cfg(feature = "capture")]
        let place = place
            .on_children_prepainted(|bounds, _, cx| crate::capture::record("notice", &bounds, cx));
        Some(place.child(surface))
    }
}

pub(crate) fn rise(age: Duration, reduced: bool, w: &Window) -> f32 {
    if reduced || age >= ENTER {
        return 1.;
    }
    w.request_animation_frame();
    SpringConfig::new(780., 34., 1.)
        .step(
            SpringState {
                position: 0.,
                velocity: 2.,
            },
            1.,
            age.as_secs_f32(),
        )
        .position
}

pub(crate) fn shadow(p: Palette) -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(
            px(0.),
            px(1.),
            tint(0x101422, if p.dark { 80 } else { 27 }).into(),
        )
        .blur_radius(px(4.)),
        BoxShadow::new(
            px(0.),
            px(7.),
            tint(0x142142, if p.dark { 110 } else { 33 }).into(),
        )
        .blur_radius(px(22.)),
    ]
}

pub fn activity(color: u32, reduced: bool) -> AnyElement {
    if reduced {
        icon(G::RefreshCw, 16., color).into_any_element()
    } else {
        Spinner::new()
            .with_size(px(17.))
            .color(rgb(color).into())
            .into_any_element()
    }
}

fn mark(label: &'static str, color: u32) -> AnyElement {
    row()
        .size(px(21.))
        .flex_shrink_0()
        .justify_center()
        .rounded_full()
        .bg(rgb(color))
        .child(bold(label, 15., 0xffffff))
        .into_any_element()
}

fn checkmark(age: Duration, reduced: bool) -> AnyElement {
    let t = if reduced {
        1.
    } else {
        ((age.as_secs_f32() - 0.055) / 0.165).clamp(0., 1.)
    };
    div()
        .size(px(21.))
        .flex_shrink_0()
        .rounded_full()
        .bg(rgb(0x16a365))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, w, _| {
                    let at = |x, y| bounds.origin + point(px(x), px(y));
                    let mut tick = PathBuilder::stroke(px(2.));
                    tick.move_to(at(5., 10.5));
                    let a = (t / 0.34).min(1.);
                    tick.line_to(at(5. + 3.75 * a, 10.5 + 3.75 * a));
                    if t > 0.34 {
                        let b = (t - 0.34) / 0.66;
                        tick.line_to(at(8.75 + 7.5 * b, 14.25 - 8. * b));
                    }
                    if let Ok(path) = tick.build() {
                        w.paint_path(path, rgb(0xffffff));
                    }
                },
            )
            .size_full(),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{Duration, EXIT, Instant, Kind, Message, Notice};

    #[test]
    fn feedback_lifetime_does_not_depend_on_frame_rate() {
        let start = Instant::now();
        let mut brief = Message::new(Kind::Done, "Saved".into(), start);
        let end = brief.deadline.unwrap();
        assert!(brief.tick(end - Duration::from_millis(1), false));
        assert!(brief.tick(end, false));
        assert!(!brief.tick(end + EXIT, false));
        let mut long = Message::new(Kind::Done, "单".repeat(90), start);
        assert_eq!(long.deadline, Some(start + Duration::from_secs(6)));
        assert!(long.tick(end, true));
        assert!(!long.tick(long.deadline.unwrap(), true));
        let mut missed = Message::new(Kind::Done, "Saved".into(), start);
        assert!(!missed.tick(end + EXIT, false));
    }

    #[test]
    fn hover_preserves_the_remaining_reading_time() {
        let start = Instant::now();
        let mut m = Message::new(Kind::Done, "Saved".into(), start);
        let deadline = m.deadline.unwrap();
        let hover = Duration::from_secs(20);
        m.hover(true, start);
        m.hover(true, start + Duration::from_secs(1));
        assert!(m.tick(start + hover, false));
        m.hover(false, start + hover);
        assert_eq!(m.deadline, Some(deadline + hover));
        assert!(!m.tick(deadline + hover, true));
    }

    #[test]
    fn important_messages_are_sticky_and_replace_the_old_timer() {
        let mut status = Notice::default();
        status.done("Saved");
        let old = status.0.as_ref().unwrap().start;
        status.done("Saved");
        assert_eq!(status.0.as_ref().unwrap().start, old);
        status.error("Could not read file");
        assert_eq!(status.failure(), Some("Could not read file"));
        let later = old + Duration::from_secs(60);
        assert!(status.0.as_mut().unwrap().tick(later, false));
        status.clear();
        assert!(status.failure().is_none() && !status.dismissible());
        status.attention("Please review");
        assert!(status.dismissible() && status.0.as_mut().unwrap().tick(later, true));
        status.progress("Opening");
        assert!(!status.dismissible() && status.0.as_mut().unwrap().tick(later, true));
    }
}
