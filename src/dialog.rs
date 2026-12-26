//! A decision blocks the current surface; a status message never does.
//! Store the action separately from the outgoing pixels so it runs only once.
use crate::{components::*, notice};
use gpui_kit::{base::FocusTrapElement, prelude::*, *};
use std::time::{Duration, Instant};

#[derive(Clone)]
pub struct Question {
    title: &'static str,
    detail: String,
    verb: &'static str,
    cancel: Option<&'static str>,
    destructive: bool,
}

impl Question {
    pub fn new(title: &'static str, detail: impl Into<String>, verb: &'static str) -> Self {
        Self {
            title,
            detail: detail.into(),
            verb,
            cancel: None,
            destructive: false,
        }
    }
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }

    /// Set the dismissal button text and its accessible name. Inherits [Labels::cancel] by default.
    pub fn cancel_label(mut self, label: &'static str) -> Self {
        self.cancel = (!label.trim().is_empty()).then_some(label);
        self
    }
}

struct Panel {
    question: Question,
    opened: Instant,
    closed: Option<Instant>,
    previous: Option<FocusHandle>,
    focus: FocusHandle,
    buttons: [FocusHandle; 2],
}

pub struct Dialog<T> {
    action: Option<T>,
    panel: Option<Panel>,
}

impl<T> Default for Dialog<T> {
    fn default() -> Self {
        Self {
            action: None,
            panel: None,
        }
    }
}

impl<T> Dialog<T> {
    pub fn open(&mut self, question: Question, action: T, w: &mut Window, cx: &mut App) {
        let panel = Panel {
            question,
            opened: crate::motion::now(),
            closed: None,
            previous: w.focused(cx),
            focus: cx.focus_handle(),
            buttons: [
                cx.focus_handle().tab_stop(true),
                cx.focus_handle().tab_stop(true),
            ],
        };
        // Enter must never confirm an action just because a key was still held.
        w.focus(&panel.focus, cx);
        self.panel = Some(panel);
        self.action = Some(action);
    }

    pub fn active(&self) -> bool {
        self.action.is_some()
    }

    pub fn answer(&mut self, accepted: bool, w: &mut Window, cx: &mut App) -> Option<T> {
        let action = self.action.take()?;
        let panel = self.panel.as_mut()?;
        if let Some(previous) = panel.previous.take() {
            w.focus(&previous, cx);
        }
        panel.closed = Some(crate::motion::now());
        accepted.then_some(action)
    }

    pub fn key(&self, e: &KeyDownEvent, w: &mut Window, cx: &mut App) -> Option<bool> {
        let panel = self.panel.as_ref()?;
        cx.stop_propagation();
        w.prevent_default();
        let focused = panel.buttons.iter().position(|b| b.is_focused(w));
        let next = match e.keystroke.key.as_str() {
            "escape" => return Some(false),
            "enter" | "space" if !e.is_held => return focused.map(|i| i == 1),
            "tab" => focused.map_or(usize::from(e.keystroke.modifiers.shift), |i| 1 - i),
            "left" => 0,
            "right" => 1,
            _ => return None,
        };
        w.focus(&panel.buttons[next], cx);
        None
    }

    /// Mount from a child view while still blocking the entire window.
    pub fn window_layer<V: 'static>(
        &mut self,
        w: &Window,
        cx: &Context<V>,
        answer: fn(&mut V, bool, &mut Window, &mut Context<V>),
    ) -> Option<Div> {
        self.layer(w, cx, answer)
            .map(|dialog| crate::controls::window_layer(dialog, w))
    }
    pub fn layer<V: 'static>(
        &mut self,
        w: &Window,
        cx: &Context<V>,
        answer: fn(&mut V, bool, &mut Window, &mut Context<V>),
    ) -> Option<Div> {
        let panel = self.panel.as_ref()?;
        let now = crate::motion::now();
        let mut out = 0.;
        if let Some(at) = panel.closed {
            const EXIT: Duration = Duration::from_millis(125);
            if cx.reduce_motion() || now.duration_since(at) >= EXIT {
                self.panel = None;
                return None;
            }
            out = now.duration_since(at).as_secs_f32() / EXIT.as_secs_f32();
            w.request_animation_frame();
        }
        let p = Palette::get(cx);
        let lift = notice::rise(now.duration_since(panel.opened), cx.reduce_motion(), w);
        let question = &panel.question;
        let button = |yes: bool, label: &'static str| {
            let danger = yes && question.destructive;
            let primary = yes && !danger;
            let fill = if primary {
                p.action_fill()
            } else {
                p.shade(if p.dark { 27 } else { 16 })
            };
            let color = if danger {
                p.minus
            } else if primary {
                p.on_accent()
            } else {
                p.ink
            };
            row()
                .id(("answer", usize::from(yes)))
                .track_focus(&panel.buttons[usize::from(yes)])
                .role(Role::Button)
                .aria_label(label)
                .relative()
                .cursor_pointer()
                .flex_1()
                .justify_center()
                .h(px(40.))
                .rounded(p.radius(8., 20.))
                .when(!primary || !p.glass, |d| d.bg(fill))
                .focus(|s| {
                    s.shadow(vec![
                        BoxShadow::new(
                            px(0.),
                            px(0.),
                            rgb(if primary { p.ink } else { p.blue }).into(),
                        )
                        .spread_radius(px(2.)),
                    ])
                })
                .with_feedback(if primary {
                    p.primary_feedback()
                } else {
                    p.feedback()
                })
                .child(bold(label, 14., color))
                .on_click(cx.listener(move |view, _, w, cx| {
                    cx.stop_propagation();
                    answer(view, yes, w, cx);
                }))
        };
        let actions = row();
        #[cfg(feature = "capture")]
        let actions = actions.on_children_prepainted(|bounds, _, cx| {
            crate::capture::record("dialog-actions", &bounds, cx)
        });
        let actions = actions
            .gap(px(9.))
            .w_full()
            .child(button(
                false,
                question.cancel.unwrap_or(Labels::get(cx).cancel),
            ))
            .child(button(true, question.verb));
        let sheet = col()
            .id("question")
            .track_focus(&panel.focus)
            .role(Role::AlertDialog)
            .aria_label(question.title)
            .aria_description(question.detail.clone())
            .relative()
            .top(px(10. * (1. - lift) + 6. * out * out))
            .w(px(334.))
            .p(px(13.))
            .glass_surface(p, Glass::Frosted, p.radius(14., 28.), rgb(p.sheet))
            .shadow(notice::shadow(p))
            .when(!p.glass, |d| d.border_1().border_color(p.stroke()))
            .child(
                col()
                    .mx(px(10.))
                    .mt(px(7.))
                    .mb(px(20.))
                    .gap(px(6.))
                    .child(bold(question.title, 17., p.ink).line_height(px(23.)))
                    .child(
                        text(question.detail.clone(), 14., p.ink)
                            .line_height(px(21.))
                            .id("question-detail")
                            .max_h(px(210.))
                            .overflow_y_scroll(),
                    ),
            )
            .child(actions)
            .tab_group()
            .focus_trap("question", &panel.focus);
        let shade = col();
        #[cfg(feature = "capture")]
        let shade = shade
            .on_children_prepainted(|bounds, _, cx| crate::capture::record("dialog", &bounds, cx));
        Some(
            shade
                .absolute()
                .inset_0()
                .occlude()
                .items_center()
                .justify_center()
                .bg(tint(0x040713, if p.dark { 105 } else { 65 }))
                .opacity((lift * 1.6).clamp(0., 1.) * (1. - out * out))
                .on_mouse_down(MouseButton::Left, |_, w, cx| {
                    w.prevent_default();
                    cx.stop_propagation();
                })
                .on_scroll(|_, _, cx| cx.stop_propagation())
                .child(sheet),
        )
    }
}
#[cfg(test)]
mod tests {
    use super::Question;

    #[test]
    fn dismissal_copy_is_local_to_the_question() {
        let base = Question::new("删除项目？", "此操作无法撤销。", "删除");
        let translated = base.clone().cancel_label("取消").destructive();
        assert_eq!(base.cancel, None);
        assert_eq!(translated.clone().cancel_label("   ").cancel, None);
        assert_eq!(translated.cancel, Some("取消"));
        assert!(translated.destructive);
        assert_eq!(base.verb, translated.verb);
    }
}
