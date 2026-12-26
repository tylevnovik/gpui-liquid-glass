//! Styled native text editors. The caller keeps each editor entity alive, so
//! composition, selections, undo and accessibility stay with GPUI Kit.
use super::*;
use gpui::component::input::{
    Input, InputContentType, InputState, OtpState, Textarea, TextareaState,
};

/// Shared single-line editing policy for forms. `password` describes the
/// semantic type. Construct the password's InputState with `.masked(true)`.
pub fn text_field(state: &Entity<InputState>, password: bool) -> Input {
    let field = Input::new(state).cleanable(!password);
    if password {
        field.content_type(InputContentType::Password)
    } else {
        field
    }
}

pub fn text_view(state: &Entity<TextareaState>) -> Textarea {
    Textarea::new(state)
}

/// Joined account/password rows, suitable for a floating sign-in panel.
/// The host owns the masked password state and the submit operation.
pub fn credential_fields(
    username: &Entity<InputState>,
    password: &Entity<InputState>,
    labels: [&'static str; 2],
    busy: bool,
    w: &Window,
    cx: &App,
) -> Div {
    let p = Palette::get(cx);
    let field = |state: &Entity<InputState>, glyph, secure: bool| {
        let focus = state.focus_handle(cx).is_focused(w);
        text_field(state, secure)
            .aria_label(labels[secure as usize])
            .content_type(if secure {
                InputContentType::Password
            } else {
                InputContentType::Username
            })
            .disabled(busy)
            .appearance(false)
            .min_h(px(43.))
            .flex_shrink_0()
            .px(px(13.))
            .gap(px(10.))
            .text_size(px(14.))
            .prefix(icon(glyph, 17., if focus { p.blue } else { p.muted }))
    };
    col()
        .w_full()
        .flex_shrink_0()
        .rounded(px(15.))
        .bg(tint(
            if p.dark { 0 } else { 0xffffff },
            if p.dark { 57 } else { 196 },
        ))
        .border_1()
        .border_color(p.shade(23))
        .child(field(username, Symbol::User, false))
        .child(div().h(px(1.)).ml(px(40.)).mr(px(12.)).bg(p.shade(25)))
        .child(field(password, Symbol::Lock, true))
}

/// Retain the field on validation failure. The message doesn't replace its label.
pub fn field_message(p: Palette, message: impl Into<SharedString>, error: bool) -> Div {
    let tone = if error { p.minus } else { p.muted };
    row()
        .items_start()
        .gap(px(6.))
        .child(
            icon(
                if error {
                    Symbol::CircleAlert
                } else {
                    Symbol::Info
                },
                14.,
                tone,
            )
            .mt(px(2.)),
        )
        .child(text(message, 12.5, tone).line_height(px(18.)).flex_1())
}

/// Normalize a complete code pasted at the user's request. Refuse unrelated
/// clipboard prose instead of extracting an arbitrary number from it.
fn code(text: &str, length: usize) -> Option<String> {
    let mut value = String::new();
    for ch in text.trim().chars() {
        match ch {
            '0'..='9' => value.push(ch),
            '０'..='９' => value.push((b'0' + (ch as u32 - '０' as u32) as u8) as char),
            ' ' | '-' => continue,
            _ => return None,
        }
        if value.len() > length {
            return None;
        }
    }
    (length > 0 && value.len() == length).then_some(value)
}

/// One editing target with separate visual cells. The state exposes native
/// completion and change events. Set `OtpState::masked` for private entry.
#[derive(gpui::IntoElement)]
pub struct DigitEntry {
    id: &'static str,
    label: SharedString,
    state: Entity<OtpState>,
    group: usize,
}
impl DigitEntry {
    pub fn new(id: &'static str, label: impl Into<SharedString>, state: &Entity<OtpState>) -> Self {
        Self {
            id,
            label: label.into(),
            state: state.clone(),
            group: 3,
        }
    }
    pub fn group_size(mut self, group: usize) -> Self {
        self.group = group;
        self
    }
}
impl RenderOnce for DigitEntry {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            label,
            state,
            group,
        } = self;
        let p = Palette::get(cx);
        let s = state.read(cx);
        let focus = s.focus_handle(cx);
        let active = focus.is_focused(w);
        let n = s.len();
        let count = s.value().chars().count();
        let mut digits = s.value().chars();
        let blink = active && (cx.reduce_motion() || s.cursor_visible(cx));
        let mut cells = row().gap(px(5.));
        for i in 0..n {
            let value = digits.next().map(|digit| {
                if s.is_masked() {
                    "•".to_string()
                } else {
                    digit.to_string()
                }
            });
            let current = active && i == count.min(n.saturating_sub(1));
            cells = cells.child(
                row()
                    .relative()
                    .justify_center()
                    .w(px(39.))
                    .h(px(48.))
                    .rounded(p.radius(7., 13.))
                    .when(i > 0 && group > 0 && i % group == 0, |d| d.ml(px(10.)))
                    .bg(p.control())
                    .border_1()
                    .border_color(if current { rgb(p.blue) } else { p.shade(48) })
                    .when(current, |d| d.shadow(focus_ring(p.blue)))
                    .when(current && blink && value.is_none(), |d| {
                        d.child(div().h(px(23.)).w(px(2.)).bg(rgb(p.blue)))
                    })
                    .when_some(value, |d, v| d.child(bold(v, 21., p.ink))),
            );
        }
        let paste = state.clone();
        let back = state.clone();
        let clear = state.clone();
        let cells = targets(id, cells)
            .id(id)
            .cursor_text()
            .role(Role::Group)
            .aria_label(label)
            .aria_value(format!("{count} / {n}"))
            .on_mouse_down(MouseButton::Left, move |_, w, cx| focus.focus(w, cx));
        div()
            .id((id, 0usize))
            .capture_key_down(move |e, w, cx| {
                let k = &e.keystroke;
                if k.key == "v" && (k.modifiers.platform || k.modifiers.control) {
                    if let Some(text) = cx.read_from_clipboard().and_then(|v| v.text())
                        && let Some(value) = code(&text, n)
                    {
                        paste.update(cx, |s, cx| {
                            s.set_value(value, w, cx);
                            cx.emit(gpui::base::OtpEvent::Change);
                            cx.emit(gpui::base::OtpEvent::Complete);
                        });
                    }
                } else if k.key == "delete" {
                    clear.update(cx, |s, cx| {
                        s.set_value("", w, cx);
                        cx.emit(gpui::base::OtpEvent::Change)
                    });
                } else {
                    return;
                }
                w.prevent_default();
                cx.stop_propagation();
            })
            .child(gpui::base::OtpInput::new(&back).child(cells))
    }
}

pub struct SearchToken<T> {
    key: SharedString,
    caption: SharedString,
    icon: Option<Symbol>,
    value: T,
}
impl<T> SearchToken<T> {
    pub fn new(key: impl Into<SharedString>, caption: impl Into<SharedString>, value: T) -> Self {
        Self {
            key: key.into(),
            caption: caption.into(),
            icon: None,
            value,
        }
    }
    pub fn icon(mut self, glyph: Symbol) -> Self {
        self.icon = Some(glyph);
        self
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchAction<T> {
    Remove(T),
    Cancel,
}

/// A token field with a real IME editor. Keep selection and query separate.
/// Backspace removes the last token only when the text editor is empty.
pub struct SearchBar<T> {
    id: &'static str,
    label: SharedString,
    field: Entity<InputState>,
    tokens: Vec<SearchToken<T>>,
    cancel: Option<SharedString>,
}
impl<T: Clone + 'static> SearchBar<T> {
    pub fn new(
        id: &'static str,
        label: impl Into<SharedString>,
        field: &Entity<InputState>,
    ) -> Self {
        Self {
            id,
            label: label.into(),
            field: field.clone(),
            tokens: vec![],
            cancel: None,
        }
    }
    pub fn tokens(mut self, tokens: impl IntoIterator<Item = SearchToken<T>>) -> Self {
        self.tokens = tokens.into_iter().collect();
        self
    }
    pub fn cancel(mut self, label: impl Into<SharedString>) -> Self {
        self.cancel = Some(label.into());
        self
    }
    pub fn build(
        self,
        p: Palette,
        w: &Window,
        cx: &App,
        act: impl Fn(&SearchAction<T>, &mut Window, &mut App) + 'static,
    ) -> Div {
        let Self {
            id,
            label,
            field,
            tokens,
            cancel,
        } = self;
        let focus = field.focus_handle(cx);
        let active = focus.is_focused(w);
        let action = Rc::new(act);
        let last = tokens.last().map(|t| t.value.clone());
        let mut bar = row()
            .flex_1()
            .flex_wrap()
            .gap(px(5.))
            .min_h(px(40.))
            .py(px(4.))
            .pl(px(12.))
            .pr(px(6.))
            .rounded(p.radius(8., 20.))
            .bg(if p.dark { p.control() } else { p.shade(14) })
            .when(active, |d| d.shadow(focus_ring(p.blue)))
            .child(icon(Symbol::Search, 17., p.muted));
        for token in tokens {
            let click = action.clone();
            let handle = focus.clone();
            bar = bar.child(
                tap((ElementId::from(id), token.key))
                    .relative()
                    .px(px(8.))
                    .gap(px(5.))
                    .h(px(27.))
                    .rounded(px(9.))
                    .bg(tint(p.blue, 31))
                    .aria_label(format!("{} ×", token.caption))
                    .with_feedback(p.row_feedback())
                    .when_some(token.icon, |d, i| d.child(icon(i, 14., p.blue)))
                    .child(text(token.caption, 13., p.blue).max_w(px(128.)).truncate())
                    .child(icon(Symbol::X, 13., p.blue))
                    .on_click(move |_, w, cx| {
                        click(&SearchAction::Remove(token.value.clone()), w, cx);
                        handle.focus(w, cx);
                    }),
            );
        }
        let input = Input::new(&field)
            .cleanable(true)
            .appearance(false)
            .aria_label(label)
            .h(px(31.))
            .text_size(px(14.))
            .px(px(3.));
        bar = targets(id, bar.child(div().min_w(px(112.)).flex_1().child(input)));
        let key = action.clone();
        let cancelable = cancel.is_some();
        let wrap = bar
            .id(id)
            .on_mouse_down(MouseButton::Left, move |_, w, cx| {
                if !focus.is_focused(w) {
                    focus.focus(w, cx)
                }
            })
            .capture_key_down(move |e, w, cx| {
                let k = &e.keystroke;
                if !field.focus_handle(cx).is_focused(w) || e.is_held {
                    return;
                }
                if k.key == "backspace"
                    && field.read(cx).value().is_empty()
                    && let Some(last) = last.as_ref()
                {
                    key(&SearchAction::Remove(last.clone()), w, cx);
                } else if k.key == "escape" && cancelable {
                    key(&SearchAction::Cancel, w, cx);
                } else {
                    return;
                }
                w.prevent_default();
                cx.stop_propagation();
            });
        row()
            .gap(px(9.))
            .w_full()
            .child(wrap)
            .when_some(cancel, |d, title| {
                d.child(
                    ActionButton::new((id, 1usize), title, move |_, w, cx| {
                        action(&SearchAction::Cancel, w, cx)
                    })
                    .style(ButtonStyle::Plain),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::code;
    #[test]
    fn paste_preserves_leading_zeroes_and_rejects_prose() {
        assert_eq!(code("０４８-001", 6).as_deref(), Some("048001"));
        for invalid in ["Enter 123456", "1234", "1234567", ""] {
            assert_eq!(code(invalid, 6), None);
        }
    }
}
