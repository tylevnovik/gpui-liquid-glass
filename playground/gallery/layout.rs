use super::*;
use glass::{Slider, StackAlignment, StackDistribution, StackView};
pub(super) struct LayoutDemo {
    pub vertical: bool,
    pub extra: bool,
    pub spacing: f32,
    pub alignment: usize,
    pub distribution: usize,
    pub current: usize,
}
impl Default for LayoutDemo {
    fn default() -> Self {
        Self {
            vertical: false,
            extra: false,
            spacing: 0.45,
            alignment: 1,
            distribution: 1,
            current: 0,
        }
    }
}
const SHORTCUTS: [(Icon, &str, u32); 4] = [
    (Icon::Headphones, "Listen", 0xe8416b),
    (Icon::Bookmark, "Read", 0x237fe3),
    (Icon::MoonStar, "Sleep", 0x6956d6),
    (Icon::Sun, "Wake", 0xee8b16),
];
impl Gallery {
    pub(super) fn stack_demo(&self, p: Palette, cx: &Context<Self>) -> Div {
        let f = Form::new(p);
        let s = &self.layout;
        let direction = Switch::new(
            "stack-vertical",
            "Vertical",
            s.vertical,
            cx.listener(|g, _, _, cx| {
                g.layout.vertical = !g.layout.vertical;
                cx.notify()
            }),
        );
        let extra = Switch::new(
            "stack-extra",
            "Fourth item",
            s.extra,
            cx.listener(|g, _, _, cx| {
                g.layout.extra = !g.layout.extra;
                if !g.layout.extra {
                    g.layout.current = g.layout.current.min(2)
                }
                cx.notify()
            }),
        );
        let current = SHORTCUTS[s.current];
        let distribution = Tabs::labels(
            "stack-mode",
            p,
            ["Content", "Equal", "Spaced"]
                .into_iter()
                .enumerate()
                .map(|(i, t)| (t, s.distribution == i, i)),
            false,
            cx.listener(|g, &i, _, cx| {
                g.layout.distribution = i;
                cx.notify()
            }),
        );
        let alignment = Tabs::labels(
            "stack-align",
            p,
            ["Start", "Center", "End"]
                .into_iter()
                .enumerate()
                .map(|(i, t)| (t, s.alignment == i, i)),
            false,
            cx.listener(|g, &i, _, cx| {
                g.layout.alignment = i;
                cx.notify()
            }),
        );
        let gap_slider = Slider::new(
            "stack-gap",
            "Spacing",
            s.spacing,
            cx.listener(|g, &v, _, cx| {
                g.layout.spacing = v;
                cx.notify()
            }),
        )
        .width(179.);
        let spacing = 22. * s.spacing;
        let distribution_mode = [
            StackDistribution::Fill,
            StackDistribution::Equal,
            StackDistribution::EqualSpacing,
        ][s.distribution];
        let align = [
            StackAlignment::Leading,
            StackAlignment::Center,
            StackAlignment::Trailing,
        ][s.alignment];
        let demo = if s.vertical {
            StackView::vertical("positions")
        } else {
            StackView::horizontal("positions")
        };
        let demo = demo
            .distribution(distribution_mode)
            .alignment(align)
            .spacing(spacing)
            .children(
                SHORTCUTS
                    .iter()
                    .enumerate()
                    .take(if s.extra { 4 } else { 3 })
                    .map(|(i, &(glyph, name, c))| {
                        let selected = i == s.current;
                        let ink = if selected { 0xffffff } else { p.ink };
                        let item = tap(("shortcut", i))
                            .relative()
                            .aria_selected(selected)
                            .aria_label(name)
                            .justify_center()
                            .gap(px(7.))
                            .px(px(12.))
                            .h(px(39.))
                            .rounded(px(18.))
                            .bg(if selected { rgb(c) } else { p.shade(16) })
                            .with_feedback(p.feedback())
                            .child(icon(glyph, 18., if selected { ink } else { c }))
                            .child(bold(name, 14., ink))
                            .on_click(cx.listener(move |g, _, _, cx| {
                                g.layout.current = i;
                                cx.notify()
                            }));
                        if s.distribution == 1 {
                            item.flex_1().when(!s.vertical, |d| d.min_w_0())
                        } else {
                            item.flex_shrink_0()
                        }
                    }),
            );
        f.stack()
            .child(
                f.card()
                    .child(
                        row()
                            .child(bold(current.1, 16., p.ink))
                            .child(gap())
                            .child(direction)
                            .child(div().w(px(24.)))
                            .child(extra),
                    )
                    .child(
                        div()
                            .p(px(14.))
                            .h(px(254.))
                            .rounded(px(16.))
                            .bg(p.shade(8))
                            .child(demo),
                    ),
            )
            .child(
                f.card()
                    .child(
                        row()
                            .child(bold("Distribution", 15., p.ink))
                            .child(gap())
                            .child(distribution),
                    )
                    .child(
                        row()
                            .child(bold("Alignment", 15., p.ink))
                            .child(gap())
                            .child(alignment),
                    )
                    .child(
                        row()
                            .child(bold("Spacing", 15., p.ink))
                            .child(gap())
                            .child(gap_slider)
                            .child(
                                text(format!("{spacing:.0} pt"), 14., p.muted)
                                    .w(px(68.))
                                    .text_right(),
                            ),
                    ),
            )
    }
}
