use super::browser::{ART, landscape};
use super::*;
use glass::{ActionButton, ButtonStyle, Inspector, Rating};
#[derive(Default)]
pub(super) struct Photos {
    pub open: bool,
    pub current: usize,
    pub stars: [usize; 3],
    pub pinned: [bool; 3],
}
impl Gallery {
    pub(super) fn inspect_demo(&self, p: Palette, cx: &Context<Self>) -> Div {
        let s = &self.inspection;
        let i = s.current;
        let title = ART[i].0;
        let f = Form::new(p);
        let details = col()
            .gap(px(10.))
            .px(px(4.))
            .child(
                row()
                    .gap(px(11.))
                    .child(div().w(px(74.)).child(landscape(i).h(px(53.))))
                    .child(
                        col()
                            .gap(px(3.))
                            .child(bold(title, 16., p.ink))
                            .child(f.hint(format!("Scene {} of 3", i + 1))),
                    ),
            )
            .child(glass::components::hairline(p))
            .child(Rating::new(
                "photo-stars",
                "Rating",
                s.stars[i],
                cx.listener(move |g, &v, _, cx| {
                    g.inspection.stars[i] = v;
                    cx.notify()
                }),
            ))
            .child(row().child(Switch::new(
                "pin-photo",
                "Favorite",
                s.pinned[i],
                cx.listener(move |g, _, _, cx| {
                    g.inspection.pinned[i] = !g.inspection.pinned[i];
                    cx.notify()
                }),
            )));
        let panel = Inspector::new(
            "photo-inspector",
            "Details",
            s.open,
            details,
            cx.listener(|g, _, _, cx| {
                g.inspection.open = false;
                cx.notify()
            }),
        )
        .size(265., 226.)
        .top_inset(70.);
        let button = ActionButton::new(
            "toggle-inspector",
            if s.open {
                "Hide Inspector"
            } else {
                "Show Inspector"
            },
            cx.listener(|g, _, _, cx| {
                g.inspection.open = !g.inspection.open;
                cx.notify()
            }),
        )
        .style(ButtonStyle::Tinted);
        let options = Tabs::labels(
            "inspected-photo",
            p,
            ART.iter()
                .enumerate()
                .take(3)
                .map(|(n, (label, _))| (*label, i == n, n)),
            false,
            cx.listener(|g, &n, _, cx| {
                g.inspection.current = n;
                cx.notify()
            }),
        );
        f.card()
            .relative()
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .gap(px(7.))
                    .flex_wrap()
                    .child(options)
                    .child(probe("show-inspector", button)),
            )
            .child(landscape(i).h(px(185.)))
            .child(
                row()
                    .gap(px(7.))
                    .child(bold(title, 17., p.ink))
                    .when(s.pinned[i], |d| d.child(icon(Icon::Heart, 17., p.minus)))
                    .child(gap())
                    .child(f.hint(match s.stars[i] {
                        0 => "No rating".into(),
                        n => format!("{n} / 5"),
                    })),
            )
            .child(panel)
    }
}
