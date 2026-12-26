//! Distinguish a document action from floating chrome. Only the latter
//! samples the backdrop. All appearances use the same pressed-state spring.
use super::*;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum ButtonStyle {
    Plain,
    Gray,
    #[default]
    Tinted,
    Filled,
    Glass,
    Prominent,
    Destructive,
}

#[derive(gpui::IntoElement)]
pub struct ActionButton {
    id: ElementId,
    title: SharedString,
    action: Handler<()>,
    glyph: Option<Symbol>,
    icon_only: bool,
    style: ButtonStyle,
    busy: bool,
    disabled: bool,
    size: f32,
}

impl ActionButton {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        action: impl Fn(&(), &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            action: Rc::new(action),
            glyph: None,
            icon_only: false,
            style: ButtonStyle::default(),
            busy: false,
            disabled: false,
            size: 36.,
        }
    }
    pub fn style(mut self, style: ButtonStyle) -> Self {
        self.style = style;
        self
    }
    pub fn icon(mut self, symbol: Symbol) -> Self {
        self.glyph = Some(symbol);
        self
    }
    /// Keep the title for the tooltip and assistive technology.
    pub fn symbol_only(mut self, symbol: Symbol) -> Self {
        self.glyph = Some(symbol);
        self.icon_only = true;
        self
    }
    pub fn large(mut self) -> Self {
        self.size = 46.;
        self
    }
    pub fn small(mut self) -> Self {
        self.size = 30.;
        self
    }
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }
    /// Replace the icon with a spinner and suppress activation until finished.
    pub fn busy(mut self, value: bool) -> Self {
        self.busy = value;
        self
    }
}

impl RenderOnce for ActionButton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        use ButtonStyle::*;
        let p = Palette::get(cx);
        let disabled = self.disabled || self.busy;
        let chrome = matches!(self.style, Glass | Prominent);
        let fill = matches!(self.style, Filled | Prominent);
        let ink = match self.style {
            Plain | Tinted => p.blue,
            Destructive => p.minus,
            Filled | Prominent => p.on_accent(),
            _ => p.ink,
        };
        let tint_color = match self.style {
            Plain => rgba(0),
            Gray => p.shade(22),
            Tinted => tint(p.blue, if p.dark { 43 } else { 24 }),
            Glass => p.sheet_fill(),
            Destructive => tint(p.minus, 27),
            Filled | Prominent => p.action_fill(),
        };
        let radius = p.radius(7., self.size / 2.);
        let label = self.title;
        let glyph_size = self.size * 0.46;
        let tooltip = label.clone();
        let base = if disabled {
            row()
                .id(self.id)
                .role(Role::Button)
                .opacity(if self.busy { 0.87 } else { 0.46 })
        } else {
            tap(self.id).on_click(move |_, w, cx| (self.action)(&(), w, cx))
        };
        base.aria_label(label.clone())
            .h(px(self.size))
            .flex_shrink_0()
            .relative()
            .justify_center()
            .rounded(radius)
            .gap(px(7.))
            .when_else(
                self.icon_only,
                |d| {
                    d.w(px(self.size)).tooltip(move |w, cx| {
                        gpui::component::tooltip::Tooltip::new(tooltip.clone()).build(w, cx)
                    })
                },
                |d| d.px(px(self.size * 0.42)),
            )
            .when(chrome, |d| d.shadow(p.floating_shadow(false)))
            .when_else(
                self.style == Glass,
                |d| d.glass_surface(p, crate::Glass::Regular, radius, tint_color),
                // The elastic primary plane owns its fill, including at rest.
                |d| d.when(!fill || disabled || !p.glass, |d| d.bg(tint_color)),
            )
            .when(!disabled, |d| {
                d.with_feedback(if fill {
                    p.primary_feedback()
                } else {
                    p.feedback()
                })
            })
            .when(self.busy, |d| {
                d.child(ActivityIndicator::new().size(glyph_size).color(ink))
            })
            .when_some(self.glyph.filter(|_| !self.busy), |d, s| {
                d.child(icon(s, glyph_size, ink))
            })
            .when(!self.icon_only, |d| {
                d.child(
                    text(label, if self.size > 40. { 16. } else { 13.5 }, ink)
                        .font_weight(if fill {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::MEDIUM
                        })
                        .whitespace_nowrap(),
                )
            })
            .a11y_disabled(disabled)
    }
}
