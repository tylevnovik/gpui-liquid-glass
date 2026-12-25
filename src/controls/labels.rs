//! Text hierarchy, grouped settings and image lockups. All visual states use
//! the same content geometry, including keyboard focus and pointer presses.
use super::*;

#[derive(Default, Clone, Copy, Debug, Eq, PartialEq)]
pub enum LabelStyle {
    LargeTitle,
    Title,
    Headline,
    #[default]
    Body,
    Callout,
    Footnote,
    Caption,
}

impl LabelStyle {
    fn metrics(self) -> (f32, FontWeight) {
        match self {
            Self::LargeTitle => (29., FontWeight::BOLD),
            Self::Title => (22., FontWeight::SEMIBOLD),
            Self::Headline => (16., FontWeight::SEMIBOLD),
            Self::Body => (15., FontWeight::NORMAL),
            Self::Callout => (14., FontWeight::NORMAL),
            Self::Footnote => (13., FontWeight::NORMAL),
            Self::Caption => (12., FontWeight::MEDIUM),
        }
    }
}

#[derive(Default, Clone, Copy, Debug, Eq, PartialEq)]
pub enum Emphasis {
    #[default]
    Primary,
    Secondary,
    Tertiary,
    Accent,
}

/// Non-editable, wrapping text. Supply a scale from the application's reading
/// preferences. An explicit line limit retains the full accessibility label.
#[derive(gpui::IntoElement)]
pub struct Label {
    title: SharedString,
    style: LabelStyle,
    emphasis: Emphasis,
    lines: Option<usize>,
    symbol: Option<Symbol>,
    scale: f32,
    centered: bool,
}

impl Label {
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            title: value.into(),
            style: Default::default(),
            emphasis: Default::default(),
            lines: None,
            symbol: None,
            scale: 1.,
            centered: false,
        }
    }
    pub fn style(mut self, style: LabelStyle) -> Self {
        self.style = style;
        self
    }
    pub fn emphasis(mut self, emphasis: Emphasis) -> Self {
        self.emphasis = emphasis;
        self
    }
    pub fn symbol(mut self, glyph: Symbol) -> Self {
        self.symbol = Some(glyph);
        self
    }
    pub fn scale(mut self, factor: f32) -> Self {
        if factor.is_finite() {
            self.scale = factor.clamp(0.85, 3.)
        }
        self
    }
    pub fn centered(mut self) -> Self {
        self.centered = true;
        self
    }
    /// Zero removes a previous limit.
    pub fn lines(mut self, count: usize) -> Self {
        self.lines = (count > 0).then_some(count);
        self
    }
}
impl RenderOnce for Label {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::get(cx);
        let color = match self.emphasis {
            Emphasis::Primary => p.ink,
            Emphasis::Secondary => p.muted,
            Emphasis::Tertiary => p.faint,
            Emphasis::Accent => p.blue,
        };
        let (size, weight) = self.style.metrics();
        let size = size * self.scale;
        let value = text(self.title, size, color)
            .font_weight(weight)
            .line_height(px(size * 1.36))
            .whitespace_normal()
            .when(self.centered, |d| d.text_center())
            .when_some(self.lines, |d, n| {
                if n == 1 {
                    d.truncate()
                } else {
                    d.line_clamp(n)
                }
            });
        row()
            .min_w_0()
            .gap(px(size * 0.42))
            .when(self.centered, |d| d.justify_center())
            .when_some(self.symbol, |d, g| d.child(icon(g, size, color)))
            .child(value)
    }
}

/// A quiet document section, with a shared header for related controls.
#[derive(gpui::IntoElement)]
pub struct GroupBox {
    id: ElementId,
    heading: SharedString,
    description: Option<SharedString>,
    body: AnyElement,
}
impl GroupBox {
    pub fn new(
        id: impl Into<ElementId>,
        heading: impl Into<SharedString>,
        content: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            heading: heading.into(),
            description: None,
            body: content.into_any_element(),
        }
    }
    pub fn footer(mut self, detail: impl Into<SharedString>) -> Self {
        self.description = Some(detail.into());
        self
    }
}
impl RenderOnce for GroupBox {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::get(cx);
        crate::Form::new(p)
            .card()
            .child(Label::new(self.heading.clone()).style(LabelStyle::Headline))
            .child(self.body)
            .when_some(self.description, |d, desc| {
                d.child(
                    Label::new(desc)
                        .style(LabelStyle::Footnote)
                        .emphasis(Emphasis::Secondary),
                )
            })
            .id(self.id)
            .aria_label(self.heading)
            .role(Role::Group)
    }
}

// A single keyboard target for the art and the surrounding labels. Allocate
// the expansion inside the cell so that neighbors never change position.
struct Lift {
    focus: FocusHandle,
    over: bool,
    down: bool,
    focus_amount: Slide,
    press: Slide,
}
#[derive(gpui::IntoElement)]
pub struct Lockup {
    id: ElementId,
    name: SharedString,
    caption: Option<SharedString>,
    art: AnyElement,
    selected: bool,
    activate: Handler<()>,
}
impl Lockup {
    /// Allocate width and height on the parent. Supply noninteractive art
    /// that fills its parent, for example an image view in aspect-fill mode.
    pub fn new(
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        art: impl IntoElement,
        activate: impl Fn(&(), &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            caption: None,
            art: art.into_any_element(),
            selected: false,
            activate: Rc::new(activate),
        }
    }
    pub fn caption(mut self, value: impl Into<SharedString>) -> Self {
        self.caption = Some(value.into());
        self
    }
    pub fn selected(mut self, value: bool) -> Self {
        self.selected = value;
        self
    }
}
impl RenderOnce for Lockup {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::get(cx);
        let Self {
            id,
            name,
            caption,
            art,
            selected,
            activate,
        } = self;
        let state = w.use_keyed_state((id.clone(), "lift"), cx, |w, cx: &mut Context<Lift>| {
            cx.observe_window_activation(w, |s, w, cx| {
                if !w.is_window_active() && (s.down || s.over) {
                    s.down = false;
                    s.over = false;
                    cx.notify()
                }
            })
            .detach();
            Lift {
                focus: cx.focus_handle().tab_stop(true),
                over: false,
                down: false,
                focus_amount: Default::default(),
                press: Default::default(),
            }
        });
        let (focus, lift, pressed) = state.update(cx, |s, _cx| {
            let active = s.over || (w.last_input_was_keyboard() && s.focus.is_focused(w));
            (
                s.focus.clone(),
                s.focus_amount.pressure(active, w, _cx),
                s.press.pressure(s.down, w, _cx),
            )
        });
        let extra = if cx.reduce_motion() {
            0.
        } else {
            lift * 4.8 - pressed * 3.
        };
        let title_color = if selected { p.blue } else { p.ink };
        let meta = caption
            .as_ref()
            .map_or_else(|| name.clone(), |c| format!("{name}, {c}").into());
        let card = col()
            .size_full()
            .gap(px(6.))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .rounded(p.radius(7., 15.))
                    .overflow_hidden()
                    .when(lift > 0., |d| {
                        d.shadow(vec![
                            BoxShadow::new(
                                px(0.),
                                px(3. * lift),
                                tint(0x09142e, (lift * 42.) as u8).into(),
                            )
                            .blur_radius(px(10.)),
                        ])
                    })
                    .child(art)
                    .when(selected, |d| {
                        d.child(
                            div()
                                .absolute()
                                .top(px(7.))
                                .right(px(7.))
                                .size(px(20.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded_full()
                                .bg(rgb(p.blue))
                                .child(icon(Symbol::Check, 14., 0xffffff)),
                        )
                    }),
            )
            .child(
                col()
                    .gap(px(1.))
                    .px(px(2.))
                    .child(bold(name, 15., title_color).truncate())
                    .when_some(caption, |d, c| d.child(text(c, 12., p.muted).truncate())),
            );
        div()
            .size_full()
            .p(px((7. - extra).max(0.)))
            .rounded(p.radius(8., 18.))
            .child(card)
            .id(id)
            .role(Role::Button)
            .track_focus(&focus)
            .aria_label(meta)
            .aria_selected(selected)
            .cursor_pointer()
            .focus_visible(move |d| d.shadow(focus_ring(p.blue)))
            .on_hover(w.listener_for(&state, |s, &over, _, cx| {
                s.over = over;
                if !over {
                    s.down = false
                }
                cx.notify()
            }))
            .on_mouse_down(
                MouseButton::Left,
                w.listener_for(&state, |s, _, _, cx| {
                    s.down = true;
                    cx.notify()
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                w.listener_for(&state, |s, _, _, cx| {
                    s.down = false;
                    cx.notify()
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                w.listener_for(&state, |s, _, _, cx| {
                    s.down = false;
                    cx.notify()
                }),
            )
            .on_click(w.listener_for(&state, move |s, _, w, cx| {
                s.press.press();
                cx.notify();
                activate(&(), w, cx)
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::{Label, LabelStyle};
    #[test]
    fn unbounded_text_and_extreme_scales() {
        assert_eq!(Label::new("Body").lines(2).lines(0).lines, None);
        assert_eq!(Label::new("Body").scale(f32::NAN).scale, 1.);
        assert_eq!(Label::new("Body").scale(6.).scale, 3.);
        assert!(LabelStyle::Title.metrics().0 > LabelStyle::Body.metrics().0);
    }
}
