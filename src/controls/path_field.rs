//! A single editable path, with a browse affordance and shell drop target.
//! The view owns the input, the dialog, validation and all file access.
use super::*;
use crate::{DropContent, drop_zone};
use gpui::component::input::{Input, InputState};
use std::path::PathBuf;

/// A request, never an implicit change. A drop of multiple paths must not
/// silently replace the field with the first one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PathFieldEvent {
    Browse,
    Dropped(PathBuf),
    Multiple(usize),
}

fn dropped(paths: &[PathBuf]) -> Option<PathFieldEvent> {
    match paths {
        [] => None,
        [one] => Some(PathFieldEvent::Dropped(one.clone())),
        many => Some(PathFieldEvent::Multiple(many.len())),
    }
}

/// Keep the same InputState across renders. Pass a localized name for the
/// editor and the browse button. F4 requests browsing while focus is inside.
/// Respond to Browse with DocumentPicker or a host-defined picker. Returning
/// without updating the editor preserves its draft and selection on cancel.
#[derive(gpui::IntoElement)]
pub struct PathField {
    id: &'static str,
    label: SharedString,
    browse: SharedString,
    input: Entity<InputState>,
    action: Handler<PathFieldEvent>,
    disabled: bool,
    invalid: bool,
}

impl PathField {
    pub fn new(
        id: &'static str,
        label: impl Into<SharedString>,
        browse: impl Into<SharedString>,
        input: &Entity<InputState>,
        action: impl Fn(&PathFieldEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            label: label.into(),
            browse: browse.into(),
            input: input.clone(),
            action: Rc::new(action),
            disabled: false,
            invalid: false,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Supply an explanation alongside this control with field_message.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
}

impl RenderOnce for PathField {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            label,
            browse,
            input,
            action,
            disabled,
            invalid,
        } = self;
        let p = Palette::get(cx);
        let focus = input.focus_handle(cx).is_focused(w) && !disabled;
        let zone = if disabled {
            col().id(id).border_2().border_color(rgba(0)).opacity(0.58)
        } else {
            let receive = action.clone();
            let shortcut = action.clone();
            drop_zone(id, label.clone(), p, move |data, w, cx| {
                if let DropContent::Paths(paths) = data
                    && let Some(event) = dropped(paths.paths())
                {
                    receive(&event, w, cx)
                }
            })
            .on_key_down(move |event, w, cx| {
                if !event.is_held
                    && event.keystroke.key == "f4"
                    && event.keystroke.modifiers == Modifiers::default()
                {
                    w.prevent_default();
                    cx.stop_propagation();
                    shortcut(&PathFieldEvent::Browse, w, cx);
                }
            })
        };
        let editor = Input::new(&input)
            .aria_label(label)
            .disabled(disabled)
            .appearance(false)
            .cleanable(false)
            .min_w_0()
            .flex_1()
            .text_size(px(13.))
            .px(px(8.));
        let choose = ActionButton::new((ElementId::from(id), "browse"), browse, move |_, w, cx| {
            action(&PathFieldEvent::Browse, w, cx)
        })
        .symbol_only(Symbol::FolderOpen)
        .style(ButtonStyle::Plain)
        .small()
        .disabled(disabled);
        zone.w_full()
            .h(px(40.))
            .flex_shrink_0()
            .justify_center()
            .bg(p.control())
            .rounded(p.radius(8., 13.))
            .border_color(if invalid {
                rgb(p.minus)
            } else if focus {
                rgb(p.blue)
            } else {
                p.stroke()
            })
            .child(targets(
                id,
                row().w_full().pr(px(3.)).child(editor).child(choose),
            ))
    }
}

#[cfg(test)]
mod tests {
    use super::{PathBuf, PathFieldEvent, dropped};
    #[test]
    fn path_drop_requires_one_path_and_never_normalizes() {
        let name = PathBuf::from(r"D:\测试\项目 A");
        assert_eq!(dropped(&[]), None);
        assert_eq!(
            dropped(std::slice::from_ref(&name)),
            Some(PathFieldEvent::Dropped(name.clone()))
        );
        assert_eq!(
            dropped(&[name.clone(), name]),
            Some(PathFieldEvent::Multiple(2))
        );
    }
}
