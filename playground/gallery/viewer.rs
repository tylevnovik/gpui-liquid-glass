use super::*;
use glass::{BarAction, LargeContentViewer};
use std::time::Duration;
#[derive(Default)]
pub(super) struct ViewerDemo {
    pub current: usize,
    pub visits: u32,
    pub faster: bool,
}
const TOOLS: [(Icon, &str, &str); 5] = [
    (Icon::House, "Home", "Recently added"),
    (Icon::Headphones, "Listen", "Spoken word"),
    (Icon::Bookmark, "Saved", "Read later"),
    (Icon::Archive, "Archive", "Previous editions"),
    (Icon::Share, "Share", "Unavailable"),
];
impl Gallery {
    pub(super) fn viewer_demo(&self, p: Palette, cx: &Context<Self>) -> Div {
        let f = Form::new(p);
        let v = &self.viewer;
        let (glyph, title, caption) = TOOLS[v.current];
        let actions = TOOLS.iter().enumerate().map(|(i, &(glyph, key, _))| {
            BarAction::new(key, glyph, key, i)
                .selected(i == v.current)
                .disabled(i == 4)
        });
        let strip = LargeContentViewer::new(
            "large-preview",
            actions,
            cx.listener(|g, &i, _, cx| {
                g.viewer.current = i;
                g.viewer.visits += 1;
                cx.notify()
            }),
        )
        .delay(Duration::from_millis(if v.faster { 220 } else { 420 }));
        let speed = Switch::new(
            "short-hold",
            "Shorter hold",
            v.faster,
            cx.listener(|g, _, _, cx| {
                g.viewer.faster = !g.viewer.faster;
                cx.notify()
            }),
        );
        let page = col()
            .gap(px(10.))
            .items_center()
            .justify_center()
            .w_full()
            .h(px(326.))
            .rounded(p.radius(14., 26.))
            .bg(rgb(p.sheet))
            .child(icon(glyph, 49., p.blue))
            .child(bold(title, 23., p.ink))
            .child(f.hint(caption))
            .child(div().h(px(38.)))
            .child(strip);
        f.stack().child(page).child(
            f.card().child(
                row()
                    .child(bold(format!("Selections · {}", v.visits), 15., p.ink))
                    .child(gap())
                    .child(speed),
            ),
        )
    }
}
