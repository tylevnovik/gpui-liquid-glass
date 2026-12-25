//! Native caption buttons, a centered search field and a spring-driven sidebar.
use crate::{components::*, motion::Slide};
use gpui_kit::{prelude::*, *};

pub const TOOLBAR_HEIGHT: f32 = 56.;

/// The dimensions are in logical pixels, measured in the current window.
/// Keep the Slide and the user's collapse choice on the owning view.
#[derive(Clone, Copy)]
pub struct WindowShell {
    pub expanded: f32,
    pub side: f32,
    pub gutter: f32,
    pub label_opacity: f32,
}

impl WindowShell {
    /// Separator and current document name following a parent link.
    pub fn breadcrumb(p: Palette, current: impl Into<SharedString>) -> Div {
        row()
            .gap(px(7.))
            .child(icon(gpui_kit::assets::IconName::ChevronRight, 13., p.faint))
            .child(bold(current, 12.5, p.ink).truncate())
    }
    /// Navigation content, including the icon's short upward spring. Use it
    /// inside a vertical Tabs rail to keep drag and click selection identical.
    pub fn entry(
        id: impl Into<ElementId>,
        p: Palette,
        glyph: gpui_kit::assets::IconName,
        label: &'static str,
        selected: bool,
        opacity: f32,
    ) -> Stateful<Div> {
        let alpha = opacity.clamp(0., 1.);
        row()
            .id(id)
            .aria_label(label)
            .h(px(crate::surfaces::metrics::ROW))
            .w_full()
            .relative()
            .flex_shrink_0()
            .rounded(p.radius(7., 18.))
            .gap(px(11.))
            .pl(px(11.5))
            .overflow_hidden()
            .when(alpha < 0.5, |d| {
                d.tooltip(move |w, cx| {
                    gpui_kit::component::tooltip::Tooltip::new(label).build(w, cx)
                })
            })
            .child(
                icon(glyph, 17., if selected { p.blue } else { p.ink }).with_spring(
                    "nav-icon",
                    crate::motion::marker(if selected { 1. } else { 0. }),
                    |icon, t| icon.relative().top(px(-8. * t * (1. - t))),
                ),
            )
            .when(alpha > 0., |d| {
                d.child(
                    text(
                        label,
                        if p.glass { 14. } else { 13.5 },
                        if selected && p.glass { p.blue } else { p.ink },
                    )
                    .truncate()
                    .opacity(alpha)
                    .font_weight(if selected {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::NORMAL
                    }),
                )
            })
    }

    pub fn measure(collapsed: bool, animation: &mut Slide, w: &Window, cx: &App) -> Self {
        let p = Palette::get(cx);
        let width = f32::from(w.viewport_size().width);
        let expanded = if p.glass {
            (width * 0.17).clamp(176., 206.)
        } else {
            (width * 0.16).clamp(154., 188.)
        };
        let compact = if p.glass { 64. } else { 56. };
        let side = animation
            .width(if collapsed { compact } else { expanded }, w, cx)
            .max(compact - 3.);
        let gutter = if p.glass {
            (width * 0.025).clamp(20., 36.)
        } else {
            18.
        };
        let label_alpha = if p.glass {
            ((side - 8. - 111.) / 39.).clamp(0., 1.)
        } else {
            ((side - 75.) / 72.).clamp(0., 1.)
        };
        Self {
            expanded,
            side,
            gutter,
            label_opacity: label_alpha,
        }
    }
    /// Put content below a translucent header, with a background edge that
    /// appears only as the document moves underneath the header.
    pub fn overlay(&self, p: Palette, scroll: &ScrollHandle, bar: impl IntoElement) -> Div {
        let alpha = (-f32::from(scroll.offset().y) / 30.).clamp(0., 1.);
        div()
            .absolute()
            .top_0()
            .left(px(self.side))
            .right_0()
            .h(px(TOOLBAR_HEIGHT))
            .when(alpha > 0., |d| {
                d.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .h(px(74.))
                        .bg(p.material(Glass::ScrollEdge, p.base()).opacity(alpha)),
                )
            })
            .occlude()
            .child(bar)
    }

    /// Create an in-window title bar. Supply brand or navigation on the left
    /// and a compact group of application actions on the right.
    pub fn titlebar(
        width: f32,
        zoomed: bool,
        leading: Div,
        search: Option<(AnyElement, bool)>,
        tools: impl IntoElement,
        cx: &App,
    ) -> impl IntoElement {
        let p = Palette::get(cx);
        let field = (width * 0.35)
            .clamp(343., 460.)
            .min((width - 456.).max(255.))
            .min((width - 345.).max(0.));
        let mut bar = row()
            .flex_1()
            .h_full()
            .child(leading.w(px((width - field).max(0.) / 2.)).flex_shrink_0());
        if let Some((search, focused)) = search {
            let frame = div().w(px(field)).flex_shrink_0().occlude().child(search);
            bar = if p.glass {
                // The focus animation grows equally on both sides. Keep the
                // drag region and caption buttons fixed even at minimum width.
                let lens = frame
                    .rounded(px(18.))
                    .bg(p.material(Glass::Regular, p.control()))
                    .px(px(6.))
                    .py(px(2.))
                    .with_spring(
                        "search-focus",
                        crate::motion::marker(if focused { 1. } else { 0. }),
                        move |el, t| {
                            let mut shadow = p.floating_shadow(false);
                            if t > 0. {
                                shadow.push(
                                    BoxShadow::new(
                                        px(0.),
                                        px(0.),
                                        tint(p.blue, (t * 135.) as u8).into(),
                                    )
                                    .spread_radius(px(2. * t)),
                                );
                            }
                            el.w(px(field + t * 12.)).shadow(shadow)
                        },
                    );
                bar.child(
                    row()
                        .flex_shrink_0()
                        .w(px(field))
                        .justify_center()
                        .child(lens),
                )
            } else {
                bar.child(frame)
            };
        }
        bar = bar
            .child(gap())
            .child(tools)
            .child(div().w(px(9.)).flex_shrink_0());
        #[cfg(windows)]
        {
            bar = bar.child(caption_controls(zoomed, p, Labels::get(cx)));
        }
        #[cfg(not(windows))]
        let _ = zoomed;
        gpui_kit::component::TitleBar::new()
            .window_controls(!cfg!(windows))
            .h(p.radius(48., 56.))
            .pl_0()
            .pr_0()
            .bg(rgba(0))
            .border_color(rgba(0))
            .child(bar)
    }
}
