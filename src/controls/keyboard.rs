//! Optional on-screen input for kiosk and touch layouts. It targets one
//! GPUI Kit editor and never intercepts the system keyboard or global IME.
use super::*;
use gpui::{base::input, component::input::InputState};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum KeyboardLayout {
    #[default]
    Text,
    Email,
    Url,
    Numbers,
    Decimal,
    Phone,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Key {
    Character(char),
    Shift,
    Backspace,
    Symbols,
    Space,
    Done,
}

#[derive(Default)]
struct State {
    layout: KeyboardLayout,
    upper: bool,
    symbols: bool,
}

impl State {
    fn keys(&self, decimal: char) -> Vec<Vec<Key>> {
        use Key::*;
        let letters = |text: &str| text.chars().map(Character).collect::<Vec<_>>();
        match self.layout {
            KeyboardLayout::Numbers | KeyboardLayout::Decimal | KeyboardLayout::Phone => {
                let last = match self.layout {
                    KeyboardLayout::Phone => vec![Character('+'), Character('0'), Backspace],
                    KeyboardLayout::Decimal => vec![Character(decimal), Character('0'), Backspace],
                    _ => vec![Done, Character('0'), Backspace],
                };
                let mut rows = vec![letters("123"), letters("456"), letters("789"), last];
                if self.layout == KeyboardLayout::Decimal {
                    rows.push(vec![Done])
                }
                if self.layout == KeyboardLayout::Phone {
                    rows.push(vec![Character('*'), Character('#'), Done])
                }
                rows
            }
            _ => {
                let mut rows = if self.symbols {
                    vec![
                        letters("1234567890"),
                        letters("-/:;()$&@\""),
                        letters(".,?!'_%"),
                    ]
                } else if self.upper {
                    vec![
                        letters("QWERTYUIOP"),
                        letters("ASDFGHJKL"),
                        letters("ZXCVBNM"),
                    ]
                } else {
                    vec![
                        letters("qwertyuiop"),
                        letters("asdfghjkl"),
                        letters("zxcvbnm"),
                    ]
                };
                if !self.symbols {
                    rows[2].insert(0, Shift)
                }
                rows[2].push(Backspace);
                let mut last = vec![Symbols, Space];
                match self.layout {
                    KeyboardLayout::Email => last.extend(letters("@.")),
                    KeyboardLayout::Url => last.extend(letters("./")),
                    _ => {}
                }
                last.push(Done);
                rows.push(last);
                rows
            }
        }
    }

    fn apply(
        &mut self,
        key: Key,
        field: &Entity<InputState>,
        done: &Handler<()>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let caps = field.read(cx).presentation();
        if caps.is_disabled() || !caps.is_editable() {
            return;
        }
        let focus = field.focus_handle(cx);
        w.focus(&focus, cx);
        match key {
            Key::Shift => self.upper = !self.upper,
            Key::Symbols => {
                self.symbols = !self.symbols;
                self.upper = false;
            }
            Key::Backspace => focus.dispatch_action(&input::Backspace, w, cx),
            Key::Done => done(&(), w, cx),
            Key::Space | Key::Character(_) => {
                let ch = if let Key::Character(c) = key { c } else { ' ' };
                field.update(cx, |editor, cx| {
                    editor.replace_text_in_range(None, &ch.to_string(), w, cx)
                });
                self.upper = false;
            }
        }
        cx.notify()
    }
}

#[derive(gpui::IntoElement)]
pub struct VirtualKeyboard {
    id: &'static str,
    editor: Entity<InputState>,
    layout: KeyboardLayout,
    decimal: char,
    titles: [SharedString; 4],
    done: Handler<()>,
}

impl VirtualKeyboard {
    /// Layout controls available keys. The host still validates all input,
    /// including pasted content and hardware keyboard events.
    pub fn new(
        id: &'static str,
        editor: &Entity<InputState>,
        done: impl Fn(&(), &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            editor: editor.clone(),
            layout: Default::default(),
            decimal: '.',
            titles: [
                "Space".into(),
                "Done".into(),
                "Shift".into(),
                "Delete".into(),
            ],
            done: Rc::new(done),
        }
    }
    pub fn layout(mut self, layout: KeyboardLayout) -> Self {
        self.layout = layout;
        self
    }
    pub fn decimal_separator(mut self, separator: char) -> Self {
        self.decimal = separator;
        self
    }
    /// Labels for Space, Done, Shift and Backspace, in that order.
    pub fn labels(mut self, labels: [SharedString; 4]) -> Self {
        self.titles = labels;
        self
    }
}

impl RenderOnce for VirtualKeyboard {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            editor,
            layout,
            decimal,
            titles,
            done,
        } = self;
        let caps = editor.read(cx).presentation();
        let enabled = !caps.is_disabled() && caps.is_editable();
        let state = w.use_keyed_state((ElementId::from(id), "keyboard"), cx, |_, _| {
            State::default()
        });
        let (rows, upper, symbols) = state.update(cx, |s, _| {
            if s.layout != layout {
                *s = State {
                    layout,
                    ..Default::default()
                }
            }
            (s.keys(decimal), s.upper, s.symbols)
        });
        let p = Palette::get(cx);
        let [space, confirm, shift, delete] = titles;
        let mut group = col()
            .gap(px(6.))
            .w_full()
            .p(px(8.))
            .rounded(p.radius(14., 18.))
            .bg(p.shade(if p.dark { 17 } else { 14 }));
        for (i, keys) in rows.into_iter().enumerate() {
            let mut line = row()
                .gap(px(5.))
                .w_full()
                .when(i == 1 && keys.len() == 9, |d| d.px(relative(0.05)));
            for (j, key) in keys.into_iter().enumerate() {
                let label = match key {
                    Key::Character(c) => c.to_string().into(),
                    Key::Backspace => delete.clone(),
                    Key::Shift => shift.clone(),
                    Key::Symbols => if symbols { "ABC" } else { "123" }.into(),
                    Key::Space => space.clone(),
                    Key::Done => confirm.clone(),
                };
                let glyph = match key {
                    Key::Shift => Some(Symbol::ArrowBigUp),
                    Key::Backspace => Some(Symbol::Delete),
                    _ => None,
                };
                let is_action = key == Key::Done;
                let accent = is_action || key == Key::Shift && upper;
                let function = matches!(key, Key::Backspace | Key::Shift | Key::Symbols);
                let fg = if accent { 0xffffff } else { p.ink };
                let bg = if accent {
                    rgb(if p.dark { 0x0568ce } else { p.blue })
                } else if function {
                    p.shade(30)
                } else {
                    rgb(if p.dark { 0x505054 } else { 0xffffff })
                };
                let field = editor.clone();
                let submit = done.clone();
                let button = row()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .h(px(39.))
                    .rounded(p.radius(6., 10.))
                    .when(key == Key::Space, |d| {
                        d.flex_grow(4.).flex_basis(relative(0.35))
                    })
                    .when(is_action || key == Key::Symbols, |d| d.min_w(px(62.)))
                    .justify_center()
                    .bg(bg)
                    .shadow(vec![BoxShadow::new(
                        px(0.),
                        px(1.),
                        tint(0x101014, 48).into(),
                    )])
                    .id((id, i * 16 + j))
                    .role(Role::Button)
                    .aria_label(label.clone())
                    .when(enabled, |d| {
                        d.cursor_pointer()
                            .with_feedback(if accent {
                                p.primary_feedback().confined()
                            } else {
                                p.feedback().confined()
                            })
                            .on_mouse_down(MouseButton::Left, |_, w, cx| {
                                w.prevent_default();
                                cx.stop_propagation()
                            })
                            .on_click(w.listener_for(&state, move |s, _, w, cx| {
                                s.apply(key, &field, &submit, w, cx);
                                cx.stop_propagation();
                            }))
                    })
                    .when(!enabled, |d| d.opacity(0.5))
                    .when_else(
                        glyph.is_some(),
                        |d| d.child(icon(glyph.unwrap(), 19., fg)),
                        |d| {
                            d.child(
                                text(
                                    label,
                                    if matches!(key, Key::Character(_)) {
                                        18.
                                    } else {
                                        14.
                                    },
                                    fg,
                                )
                                .truncate(),
                            )
                        },
                    )
                    .a11y_disabled(!enabled);
                line = line.child(button);
            }
            #[cfg(feature = "capture")]
            let line = line.on_children_prepainted(move |bounds, _, cx| {
                crate::capture::record(&format!("{id}-{i}"), &bounds, cx)
            });
            group = group.child(line)
        }
        group
    }
}

#[cfg(test)]
mod tests {
    use super::{Key, KeyboardLayout, State};
    #[test]
    fn layouts_have_a_return_and_retain_email_url_and_decimal_shortcuts() {
        let keys = |layout| {
            State {
                layout,
                ..Default::default()
            }
            .keys(',')
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
        };
        for layout in [
            KeyboardLayout::Text,
            KeyboardLayout::Email,
            KeyboardLayout::Url,
            KeyboardLayout::Numbers,
            KeyboardLayout::Decimal,
            KeyboardLayout::Phone,
        ] {
            let pad = keys(layout);
            for required in [Key::Done, Key::Backspace] {
                assert_eq!(pad.iter().filter(|&&k| k == required).count(), 1);
            }
        }
        assert!(keys(KeyboardLayout::Decimal).contains(&Key::Character(',')));
        assert!(keys(KeyboardLayout::Email).contains(&Key::Character('@')));
        assert!(keys(KeyboardLayout::Url).contains(&Key::Character('/')));
        assert!(!keys(KeyboardLayout::Numbers).contains(&Key::Space));
    }
}
