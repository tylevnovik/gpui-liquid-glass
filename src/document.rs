//! Document controls. Keep application data and actions on the owning view.
use crate::components::*;
use gpui_kit::{prelude::*, *};

/// Controls in a form or an inline group. The input entity stays with its owner.
pub struct Form {
    p: Palette,
}
impl Form {
    pub fn new(p: Palette) -> Self {
        Self { p }
    }
    pub fn stack(&self) -> Div {
        col().w_full().flex_shrink_0().gap(px(11.))
    }
    pub fn card(&self) -> Div {
        self.stack()
            .bg(self.p.panel())
            .rounded(self.p.radius(8., 21.))
            .border_1()
            .border_color(self.p.stroke())
            .p(self.p.radius(17., 19.))
            .gap(px(11.))
    }
    pub fn actions(&self) -> Div {
        row().flex_wrap().flex_shrink_0().gap(px(6.))
    }
    pub fn section(&self, title: impl Into<SharedString>) -> Div {
        row().flex_shrink_0().gap(px(9.)).child(bold(
            title,
            if self.p.glass { 16. } else { 15. },
            self.p.ink,
        ))
    }
    pub fn header(&self, title: impl Into<SharedString>, desc: impl Into<SharedString>) -> Div {
        col()
            .gap(px(4.))
            .flex_shrink_0()
            .child(
                bold(title, if self.p.glass { 25. } else { 21. }, self.p.ink)
                    .line_height(px(if self.p.glass { 36. } else { 30. })),
            )
            .child(self.hint(desc))
    }
    pub fn hint(&self, s: impl Into<SharedString>) -> Div {
        text(s, 12.5, self.p.muted)
            .line_height(px(20.))
            .flex_shrink_0()
    }
    pub fn callout(&self, s: impl Into<SharedString>, color: u32) -> Div {
        text(s, 12.5, color)
            .bg(tint(color, 17))
            .line_height(px(20.))
            .py(px(9.))
            .px(px(12.))
            .rounded(self.p.radius(6., 12.))
            .flex_shrink_0()
    }
    pub fn field(&self, label: &str, el: impl IntoElement) -> Div {
        col()
            .gap(px(5.))
            .flex_1()
            .child(text(label.to_owned(), 12., self.p.muted))
            .child(el)
    }

    /// Use one inline row if every label and field can fit.
    pub fn fields(&self, width: f32, per_field: f32, count: usize) -> Div {
        if count > 1 && width >= per_field * count as f32 + (count - 1) as f32 * 10. {
            row().w_full().gap(px(10.)).items_start()
        } else {
            self.stack()
        }
    }
    /// A short label without an icon. Attach the action with `on_click`.
    pub fn secondary(
        &self,
        id: impl Into<ElementId>,
        caption: impl Into<SharedString>,
    ) -> Stateful<Div> {
        let caption = caption.into();
        self.secondary_body(tap(id).aria_label(caption.clone()), caption, true)
    }
    /// Matches the enabled footprint without a listener, focus stop or press effect.
    pub fn disabled(
        &self,
        id: impl Into<ElementId>,
        caption: impl Into<SharedString>,
    ) -> Stateful<Div> {
        self.secondary_body(row().id(id).opacity(0.5), caption.into(), false)
    }
    fn secondary_body(
        &self,
        button: Stateful<Div>,
        caption: SharedString,
        enabled: bool,
    ) -> Stateful<Div> {
        let p = self.p;
        button
            .h(px(31.))
            .px(px(11.))
            .gap(px(6.))
            .flex_shrink_0()
            .rounded(p.radius(5., 16.))
            .border_1()
            .border_color(p.stroke())
            .bg(if p.glass {
                p.shade(if p.dark { 22 } else { 11 })
            } else {
                p.control()
            })
            .text_color(rgb(p.ink))
            .relative()
            .when(enabled, |d| d.with_feedback(p.feedback()))
            .text_size(px(12.5))
            .whitespace_nowrap()
            .child(caption)
    }
    /// The main command of a form or panel.
    pub fn primary(
        &self,
        id: impl Into<ElementId>,
        caption: impl Into<SharedString>,
    ) -> Stateful<Div> {
        let caption = caption.into();
        let p = self.p;
        tap(id)
            .aria_label(caption.clone())
            .h(px(32.))
            .gap(px(6.))
            .px(px(14.))
            .justify_center()
            .flex_shrink_0()
            .rounded(p.radius(5., 16.))
            .when(!p.glass, |d| d.bg(p.action_fill()))
            .relative()
            .with_feedback(p.primary_feedback())
            .text_color(rgb(p.on_accent()))
            .text_size(px(13.))
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .child(caption)
    }
    /// A text action. Keep long names within two lines of the available width.
    pub fn link(
        &self,
        id: impl Into<ElementId>,
        caption: impl Into<SharedString>,
    ) -> Stateful<Div> {
        let caption = caption.into();
        let p = self.p;
        tap(id)
            .aria_label(caption.clone())
            .rounded(p.radius(4., 9.))
            .py(px(3.))
            .px(px(4.))
            .gap(px(5.))
            .relative()
            .with_feedback(p.row_feedback())
            .child(text(caption, 12.5, p.blue).line_clamp(2))
    }
    /// A compact action. Supply an accessible label for icon-only uses.
    pub fn tool(
        &self,
        id: impl Into<ElementId>,
        g: gpui_kit::assets::IconName,
        caption: &'static str,
    ) -> Stateful<Div> {
        let p = self.p;
        tap(id)
            .when(!caption.is_empty(), |d| d.aria_label(caption))
            .h(px(29.))
            .px(px(7.))
            .gap(px(6.))
            .rounded(p.radius(6., 15.))
            .flex_shrink_0()
            .relative()
            .with_feedback(p.feedback())
            .child(icon(g, 15., p.ink))
            .when(!caption.is_empty(), |d| d.child(text(caption, 12., p.ink)))
    }
    pub fn chip(
        &self,
        control: Stateful<Div>,
        caption: impl Into<SharedString>,
        chosen: bool,
    ) -> Stateful<Div> {
        let p = self.p;
        control
            .h(px(28.))
            .gap(px(5.))
            .px(px(10.))
            .flex_shrink_0()
            .rounded(p.radius(6., 14.))
            .relative()
            .when(chosen, |d| {
                d.font_weight(FontWeight::MEDIUM)
                    .bg(rgb(p.selected))
                    .when(!p.glass, |d| d.child(tab_mark(p.blue)))
            })
            .aria_selected(chosen)
            .with_feedback(p.feedback())
            .child(text(caption, 12.5, if chosen { p.ink } else { p.muted }).whitespace_nowrap())
    }
}
/// Responsive number, status dot and up to two lines of secondary context.
pub struct MetricCard {
    p: Palette,
    width: f32,
}
impl MetricCard {
    const BORDER: f32 = 1.;

    pub fn new(p: Palette, available_width: f32) -> Self {
        Self {
            p,
            width: available_width,
        }
    }
    pub fn item(
        &self,
        label: impl Into<SharedString>,
        value: impl Into<SharedString>,
        note: impl Into<SharedString>,
        color: u32,
    ) -> Div {
        let p = self.p;
        let size = ((self.width - 730.) / 180.).clamp(0., 1.);
        col()
            .gap(px(3.))
            .flex_1()
            .min_w_0()
            .px(px(13. + 5. * size))
            .py(px(13.))
            .relative()
            // The leading separator of the first cell is outside the group's
            // content mask. Inset all others so they never meet its rim.
            .child(
                div()
                    .absolute()
                    .left(px(-1.))
                    .top(px(15.))
                    .bottom(px(15.))
                    .w(px(1.))
                    .bg(p.shade(22)),
            )
            .child(
                row()
                    .gap(px(7.))
                    .child(dot(color))
                    .child(text(label, 12.5, p.muted).truncate())
                    .when(!p.glass, |d| {
                        d.child(div().h(px(1.)).flex_1().bg(linear_gradient(
                            90.,
                            linear_color_stop(tint(color, 0), 0.),
                            linear_color_stop(tint(color, 95), 1.),
                        )))
                    }),
            )
            .child(
                text(value, 23. + 5. * size, p.ink)
                    .font_family("Segoe UI")
                    .font_weight(if p.glass {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::LIGHT
                    })
                    .line_height(px(35.))
                    .truncate(),
            )
            .child(text(note, 11.5, p.muted).line_clamp(2))
    }
    fn radius(&self) -> Pixels {
        self.p.radius(8., 21.)
    }

    /// Wrap an interactive item. The visible index determines which corners
    /// touch the group rim. The caller keeps the stable ID and selection.
    pub fn choice(
        &self,
        control: Stateful<Div>,
        index: usize,
        count: usize,
        selected: Option<u32>,
    ) -> Stateful<Div> {
        let inner = self.radius() - px(Self::BORDER);
        control
            .relative()
            .flex_1()
            .min_w_0()
            .rounded_l(if index == 0 { inner } else { px(0.) })
            .rounded_r(if index + 1 == count { inner } else { px(0.) })
            .aria_selected(selected.is_some())
            .when_some(selected, |d, color| d.bg(tint(color, 19)))
            .with_feedback(self.p.row_feedback().confined())
    }

    pub fn group(&self) -> Div {
        row()
            .items_stretch()
            .w_full()
            .flex_shrink_0()
            .overflow_hidden()
            .bg(self.p.panel())
            .rounded(self.radius())
            .border(px(Self::BORDER))
            .border_color(self.p.stroke())
    }
}
