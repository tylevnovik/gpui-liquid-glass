//! Anchor suggestions to a live input. The application owns the query and the
//! task that computes results, including cancellation and stale-response checks.
use crate::{Form, Pane, components::*};
use gpui_kit::{assets::IconName as G, base::Popup, prelude::*, *};
use std::{cell::Cell, rc::Rc};

#[derive(Debug, Clone)]
pub struct Suggestion {
    pub title: String,
    pub detail: String,
}
impl Suggestion {
    pub fn new(title: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            detail: detail.into(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SuggestionAction {
    Highlight(usize),
    Pick(usize),
    Dismiss,
}

#[derive(Default, Clone)]
pub struct Autocomplete {
    anchor: Rc<Cell<Bounds<Pixels>>>,
}

/// Pass None to close a popup. An empty list still shows the help message.
pub struct Suggestions<'a> {
    pub items: Vec<Suggestion>,
    pub selected: usize,
    pub help: SharedString,
    pub close_label: &'static str,
    pub list_label: &'static str,
    pub pane: &'a Pane,
    pub top_inset: f32,
    pub viewport_height: f32,
}

fn placement(above: f32, below: f32) -> (bool, f32) {
    let up = above > below && below < 284.;
    let room = if up { above } else { below };
    (up, (room - 16.).clamp(48., 276.))
}

impl Autocomplete {
    /// Handle this in key capture while the field owns focus. Handle Enter
    /// only once through the input's submission event so IME remains intact.
    pub fn key(key: &str, selected: usize, count: usize) -> Option<SuggestionAction> {
        use SuggestionAction::*;
        if key == "escape" {
            return Some(Dismiss);
        }
        let last = count.checked_sub(1)?;
        let i = selected.min(last);
        match key {
            "up" => Some(Highlight(i.checked_sub(1).unwrap_or(last))),
            "down" => Some(Highlight(if i == last { 0 } else { i + 1 })),
            _ => None,
        }
    }

    /// The trigger can combine an Input, a search button and other inline controls.
    pub fn build(
        &self,
        id: &'static str,
        trigger: impl IntoElement,
        options: Option<Suggestions<'_>>,
        cx: &App,
        on_event: impl Fn(&SuggestionAction, &mut Window, &mut App) + 'static,
        wheel: impl Fn(&ScrollEvent, &mut Window, &mut App) + 'static,
    ) -> AnyElement {
        let anchor = self.anchor.clone();
        let bounds = anchor.get();
        let holder = div()
            .w_full()
            .child(trigger)
            .on_children_prepainted(move |b, _, _cx| {
                if let Some(first) = b.first() {
                    anchor.set(*first);
                    #[cfg(feature = "capture")]
                    crate::capture::record(id, &b, _cx);
                }
            });
        let mut popup = Popup::new(SharedString::from(format!("options-{id}")), holder)
            .w_full()
            .offset(px(6.));

        let Some(Suggestions {
            items,
            selected,
            help,
            close_label,
            list_label,
            pane,
            top_inset,
            viewport_height,
        }) = options
        else {
            return popup.into_any_element();
        };
        let (up, height) = placement(
            f32::from(bounds.top()) - top_inset,
            viewport_height - f32::from(bounds.bottom()),
        );
        let width = f32::from(bounds.size.width).clamp(286., 480.);
        let p = Palette::get(cx);
        let on_event = Rc::new(on_event);
        let close = on_event.clone();
        let anchor = self.anchor.clone();
        let outside = on_event.clone();
        let wheel = Rc::new(wheel);
        let list_id = SharedString::from(format!("{id}-options"));
        let panel = col()
            .p(px(6.))
            .gap(px(4.))
            .w(px(width))
            .rounded(p.radius(8., 18.))
            .border_1()
            .border_color(p.stroke())
            .relative()
            .bg(p.material(Glass::Regular, rgb(p.sheet)))
            .when(p.glass, |d| {
                d.child(
                    div()
                        .absolute()
                        .top(px(2.))
                        .bottom(px(2.))
                        .left(px(2.))
                        .right(px(2.))
                        .rounded(px(16.))
                        .bg(tint(p.sheet, if p.dark { 182 } else { 192 })),
                )
            })
            .shadow(p.floating_shadow(false))
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .child(
                row()
                    .px(px(5.))
                    .child(Form::new(p).hint(help))
                    .child(gap())
                    .child(
                        tool((id, 0usize), G::X, close_label, false, cx)
                            .on_click(move |_, w, cx| close(&SuggestionAction::Dismiss, w, cx)),
                    ),
            );
        let panel = panel.on_mouse_down_out(move |e, w, cx| {
            if !anchor.get().contains(&e.position) {
                outside(&SuggestionAction::Dismiss, w, cx);
            }
        });
        #[cfg(feature = "capture")]
        let panel = panel.on_children_prepainted(move |b, _, cx| {
            crate::capture::record(&format!("{id}-options"), &b, cx)
        });

        let count = items.len();
        let list = col();
        #[cfg(feature = "capture")]
        let list = {
            let scroll = pane.scroll.clone();
            list.on_children_prepainted(move |_, _, cx| {
                crate::capture::record_scroll(&format!("{id}-rows"), &scroll, cx)
            })
        };
        let mut list = list.id(list_id).role(Role::ListBox).aria_label(list_label);
        for (i, Suggestion { title, detail: sub }) in items.into_iter().enumerate() {
            let selected = selected == i;
            let pick = on_event.clone();
            let scroll = wheel.clone();
            list = list.child(
                row()
                    .id((id, i + 1))
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
                    .on_click(move |_, w, cx| {
                        cx.stop_propagation();
                        pick(&SuggestionAction::Pick(i), w, cx)
                    })
                    .role(Role::ListBoxOption)
                    .aria_selected(selected)
                    .aria_label(format!("{title} {sub}"))
                    .w_full()
                    .px(px(10.))
                    .py(px(5.))
                    .flex_shrink_0()
                    .rounded(p.radius(6., 11.))
                    .when(selected, |d| {
                        d.bg(tint(p.blue, if p.dark { 48 } else { 29 }))
                    })
                    .on_scroll(move |e, w, cx| scroll(e, w, cx))
                    .relative()
                    .child(p.row_feedback())
                    .child(
                        col()
                            .flex_1()
                            .min_w_0()
                            .child(text(title, 12.5, p.ink).line_height(px(18.)))
                            .when(!sub.is_empty(), |d| {
                                d.child(text(sub, 11.5, p.muted).line_height(px(16.)))
                            }),
                    ),
            );
        }

        let panel = if count == 0 {
            panel
        } else {
            let height = height.min(50. + count as f32 * 46.);
            panel.h(px(height)).child(pane.body(list))
        };
        popup = popup
            .anchor(if up {
                Anchor::BottomLeft
            } else {
                Anchor::TopLeft
            })
            // Keep the text plane legible even on the first frame. Move
            // away from the field in the direction chosen by placement.
            .content(panel.with_animation(
                SharedString::from(format!("suggestions-{id}")),
                Animation::new(std::time::Duration::from_millis(210)).with_easing(|t| {
                    let rest = 1. - t;
                    1. - rest * rest * (2.4 * rest - 1.4)
                }),
                move |el, t| el.top(px((if up { 6. } else { -6. }) * (1. - t))),
            ));
        popup.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{Autocomplete, SuggestionAction::*, placement};
    #[test]
    fn candidates_follow_viewport_and_wrap_from_either_end() {
        assert!(placement(410., 115.).0);
        assert!(!placement(123., 361.).0);
        assert!(!placement(500., 500.).0);
        assert_eq!(Autocomplete::key("down", 2, 3), Some(Highlight(0)));
        assert_eq!(Autocomplete::key("up", 0, 3), Some(Highlight(2)));
        assert_eq!(Autocomplete::key("down", 0, 0), None);
        assert_eq!(Autocomplete::key("enter", 0, 1), None);
        assert_eq!(Autocomplete::key("escape", 0, 0), Some(Dismiss));
    }
}
