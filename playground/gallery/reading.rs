use super::browser::{ART, landscape};
use super::*;
use glass::{ActionButton, ButtonStyle, ScrollView, TabBar, TabItem};

#[derive(Default)]
pub(super) struct Reading {
    pub scroll: ScrollHandle,
    pub tab: usize,
    pub edge: usize,
    pub current: usize,
}
const GROUPS: [(Icon, &str); 3] = [
    (Icon::Map, "Trips"),
    (Icon::Bookmark, "Saved"),
    (Icon::Camera, "Photos"),
];

impl Gallery {
    pub(super) fn scrolling_demo(
        &self,
        width: f32,
        w: &Window,
        p: Palette,
        cx: &Context<Self>,
    ) -> Div {
        let s = &self.reading;
        let width = width.min(558.);
        let radius = p.radius(10., 26.);
        let entries = col()
            .w_full()
            .gap(px(12.))
            .px(radius.max(px(16.)))
            .pt(px(13.))
            .pb(px(148.))
            .child(bold(GROUPS[s.tab].1, 26., p.ink))
            .children((0..ART.len()).map(|j| {
                let k = (j + 3 * s.tab) % ART.len();
                let (name, _) = ART[k];
                row()
                    .gap(px(14.))
                    .min_h(px(81.))
                    .child(div().w(px(137.)).child(landscape(k).h(px(80.))))
                    .child(
                        col()
                            .flex_1()
                            .gap(px(5.))
                            .child(bold(name, 17., p.ink))
                            .child(text(format!("{} photographs", 3 + 7 * k), 13., p.muted)),
                    )
                    .when(s.current == k, |d| {
                        d.child(icon(Icon::CircleCheck, 20., p.blue))
                    })
            }));
        let scroll =
            ScrollView::new("travel-read", "Travel log", &s.scroll, entries).radius(radius);
        let groups = GROUPS
            .into_iter()
            .enumerate()
            .map(|(i, (glyph, title))| TabItem::new(glyph, title, i));
        let next = ActionButton::new(
            "next-stop",
            "Next stop",
            cx.listener(|g, _, _, cx| {
                g.reading.current = (g.reading.current + 1) % ART.len();
                cx.notify()
            }),
        )
        .symbol_only(Icon::ChevronRight)
        .style(ButtonStyle::Tinted);
        let acc = row()
            .w_full()
            .gap(px(10.))
            .child(icon(Icon::MapPin, 18., p.blue))
            .child(
                col()
                    .flex_1()
                    .min_w_0()
                    .child(text("Itinerary", 11., p.muted))
                    .child(bold(ART[s.current].0, 15., p.ink).truncate()),
            )
            .child(probe("next-stop", next));
        let tabs = TabBar::new("travel-tabs", groups, s.tab)
            .minimize_on_scroll(
                &s.scroll,
                width - 42.,
                cx.listener(|g, &i, _, cx| {
                    g.reading.tab = i;
                    g.reading.scroll.set_offset(Default::default());
                    cx.notify()
                }),
            )
            .edge_radius(radius)
            .accessory(acc);
        let tabs = match s.edge {
            0 => tabs.scroll_edge(glass::EdgeStyle::Soft, 21., 12.),
            1 => tabs.scroll_edge(glass::EdgeStyle::Hard, 21., 12.),
            _ => tabs,
        };
        let picker = Tabs::labels(
            "edge-style",
            p,
            ["Soft", "Hard", "None"]
                .into_iter()
                .enumerate()
                .map(|(i, t)| (t, i == s.edge, i)),
            false,
            cx.listener(|g, &i, _, cx| {
                g.reading.edge = i;
                cx.notify()
            }),
        );
        col()
            .w_full()
            .gap(px(11.))
            .items_center()
            .child(
                row()
                    .w(px(width))
                    .child(bold("Scroll edge", 14., p.ink))
                    .child(gap())
                    .child(picker),
            )
            .child(
                div()
                    .relative()
                    .w(px(width))
                    .h(px(
                        (f32::from(w.viewport_size().height) - 247.).clamp(330., 418.)
                    ))
                    .rounded(radius)
                    .overflow_hidden()
                    .bg(p.panel())
                    .child(scroll)
                    .child(div().absolute().bottom(px(12.)).left(px(21.)).child(tabs)),
            )
    }
}
