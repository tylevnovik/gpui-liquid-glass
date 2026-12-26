//! Inset grouped lists for settings and small collections. Supply a stable
//! identifier for every interactive row, independent of its current position.
use super::*;

fn group_radius(p: Palette) -> Pixels {
    p.radius(9., crate::surfaces::metrics::LIST_RADIUS)
}

/// Header, rounded group of rows with inset separators, and an optional footer.
#[derive(gpui::IntoElement)]
pub struct ListSection {
    header: SharedString,
    footer: Option<SharedString>,
    items: Vec<AnyElement>,
    inset: f32,
}
impl ListSection {
    pub fn new(header: impl Into<SharedString>) -> Self {
        Self {
            header: header.into(),
            items: vec![],
            footer: None,
            inset: 16.,
        }
    }
    pub fn inset(mut self, inset: f32) -> Self {
        self.inset = inset.max(0.);
        self
    }
    pub fn footer(mut self, footer: impl Into<SharedString>) -> Self {
        self.footer = Some(footer.into());
        self
    }
}
impl ParentElement for ListSection {
    fn extend(&mut self, children: impl IntoIterator<Item = AnyElement>) {
        self.items.extend(children)
    }
}
impl RenderOnce for ListSection {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::get(cx);
        let mut list = col()
            .w_full()
            .rounded(group_radius(p))
            .bg(p.panel())
            .overflow_hidden();
        for (i, row) in self.items.into_iter().enumerate() {
            if i > 0 {
                list = list.child(
                    div()
                        .h(px(1.))
                        .ml(px(self.inset))
                        .mr(px(15.))
                        .bg(p.shade(24)),
                )
            }
            list = list.child(row)
        }
        col()
            .w_full()
            .gap(px(7.))
            .flex_shrink_0()
            .when(!self.header.is_empty(), |d| {
                d.child(bold(self.header, 13., p.muted).px(px(15.)))
            })
            .child(list)
            .when_some(self.footer, |d, footer| {
                d.child(text(footer, 12.5, p.muted).px(px(15.)).line_height(px(18.)))
            })
    }
}

/// A value row can be a command or contain an accessory. Avoid nesting
/// active controls within a second click target.
#[derive(gpui::IntoElement)]
pub struct ListRow {
    id: ElementId,
    title: SharedString,
    note: Option<SharedString>,
    detail: Option<SharedString>,
    symbol: Option<(Symbol, u32)>,
    checked: Option<bool>,
    chevron: bool,
    action: Option<Handler<()>>,
    accessory: Option<AnyElement>,
    disabled: bool,
    destructive: bool,
}
impl ListRow {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            note: None,
            detail: None,
            symbol: None,
            checked: None,
            chevron: false,
            action: None,
            accessory: None,
            disabled: false,
            destructive: false,
        }
    }
    pub fn icon(mut self, glyph: Symbol, color: u32) -> Self {
        self.symbol = Some((glyph, color));
        self
    }
    pub fn subtitle(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }
    pub fn detail(mut self, value: impl Into<SharedString>) -> Self {
        self.detail = Some(value.into());
        self
    }
    pub fn accessory(mut self, element: impl IntoElement) -> Self {
        self.action = None;
        self.accessory = Some(element.into_any_element());
        self
    }
    pub fn checked(mut self, on: bool) -> Self {
        self.checked = Some(on);
        self
    }
    pub fn disclosure(mut self) -> Self {
        self.chevron = true;
        self
    }
    /// Disables activation of this row. An independent accessory owns its enabled state.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }
    pub fn on_select(mut self, action: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.action = Some(Rc::new(action));
        self.accessory = None;
        self
    }
}
impl RenderOnce for ListRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::get(cx);
        let color = if self.destructive { p.minus } else { p.ink };
        let title = self.title;
        let label = col()
            .flex_1()
            .min_w_0()
            .gap(px(2.))
            .child(text(title.clone(), 15., color).truncate())
            .when_some(self.note, |d, n| {
                d.child(text(n, 12.5, p.muted).line_height(px(18.)))
            });
        let mut body = row()
            .w_full()
            .min_h(px(49.))
            .py(px(9.))
            .px(px(15.))
            .gap(px(11.))
            .when_some(self.symbol, |d, (glyph, c)| {
                d.child(
                    row()
                        .justify_center()
                        .size(px(29.))
                        .flex_shrink_0()
                        .rounded(px(7.5))
                        .bg(rgb(c))
                        .child(icon(glyph, 17.5, 0xffffff)),
                )
            })
            .child(label)
            .when_some(self.detail.clone(), |d, t| {
                d.child(text(t, 14., p.muted).max_w(relative(0.46)).truncate())
            })
            .children(self.accessory)
            .when(self.checked == Some(true), |d| {
                d.child(icon(Symbol::Check, 19., p.blue))
            })
            .when(self.chevron, |d| {
                d.child(icon(Symbol::ChevronRight, 16., p.muted).opacity(0.7))
            });
        if self.disabled {
            body = body.opacity(0.48);
        }
        if let Some(run) = self.action {
            let base = if self.disabled {
                row().id(self.id).role(Role::Button)
            } else {
                tap(self.id)
                    .rounded(group_radius(p))
                    .with_feedback(p.row_feedback().inset(px(4.)))
                    .on_click(move |_, w, cx| run(&(), w, cx))
            };
            base.relative()
                .w_full()
                .aria_label(title)
                .when_some(self.detail, |d, t| d.aria_value(t))
                .when_some(self.checked, |d, on| d.aria_selected(on))
                .child(body)
                .a11y_disabled(self.disabled)
                .into_any_element()
        } else {
            body.into_any_element()
        }
    }
}

#[derive(Default)]
struct Reveal {
    spring: Slide,
    height: Pixels,
}
/// An inline disclosure. Measure the content at its natural height, clip
/// during travel and remove the subtree when closed.
#[derive(gpui::IntoElement)]
pub struct Disclosure {
    id: &'static str,
    label: SharedString,
    open: bool,
    content: AnyElement,
    toggle: Handler<bool>,
    value: Option<SharedString>,
}
impl Disclosure {
    pub fn new(
        id: &'static str,
        label: impl Into<SharedString>,
        open: bool,
        content: impl IntoElement,
        toggle: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            label: label.into(),
            open,
            content: content.into_any_element(),
            toggle: Rc::new(toggle),
            value: None,
        }
    }
    pub fn detail(mut self, text: impl Into<SharedString>) -> Self {
        self.value = Some(text.into());
        self
    }
}
pub(super) fn triangle(p: Palette, t: f32) -> Svg {
    icon(Symbol::ChevronRight, 17., p.muted).with_transformation(Transformation::rotate(radians(
        t * std::f32::consts::FRAC_PI_2,
    )))
}
impl RenderOnce for Disclosure {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::get(cx);
        let Self {
            id,
            label,
            open,
            content,
            toggle,
            value,
        } = self;
        let state = w.use_keyed_state(id, cx, |_, _| Reveal::default());
        let (t, h) = state.update(cx, |s, cx| (s.spring.level(open, w, cx), s.height));
        let key = toggle.clone();
        let headline = tap(id)
            .w_full()
            .relative()
            .min_h(px(46.))
            .px(px(14.))
            .gap(px(9.))
            .aria_label(label.clone())
            .aria_expanded(open)
            .rounded(group_radius(p))
            .with_feedback(p.row_feedback().inset(px(4.)))
            .child(triangle(p, t))
            .child(text(label, 15., p.ink).flex_1().truncate())
            .when_some(value, |d, v| d.child(text(v, 14., p.muted)))
            .on_click(move |_, w, cx| toggle(&!open, w, cx))
            .on_key_down(move |e, w, cx| {
                match e.keystroke.key.as_str() {
                    "right" if !open => key(&true, w, cx),
                    "left" if open => key(&false, w, cx),
                    _ => return,
                }
                w.prevent_default();
                cx.stop_propagation();
            });
        let mut group = targets(id, col().child(headline));
        if open || t > 0. {
            let wrap = col()
                .w_full()
                .overflow_hidden()
                .when(t < 1., |d| d.h(h * t))
                .child(col().flex_shrink_0().w_full().opacity(t).child(content))
                .on_children_prepainted(move |r, _, cx| {
                    if let Some(b) = r.first() {
                        state.update(cx, |s, _| s.height = b.size.height)
                    }
                });
            group = group.child(wrap)
        }
        group
    }
}
