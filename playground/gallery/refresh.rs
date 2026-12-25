use super::*;
use glass::{ListRow, RefreshControl};
use std::time::Instant;
#[derive(Default)]
pub(super) struct Feed {
    pub pane: Pane,
    pub started: Option<Instant>,
    pub revision: usize,
}
impl Gallery {
    pub(super) fn refresh_demo(&mut self, p: Palette, w: &Window, cx: &Context<Self>) -> Div {
        let f = Form::new(p);
        let s = &mut self.feed;
        if let Some(start) = s.started {
            if glass::motion::now().duration_since(start).as_millis() >= 950 {
                s.revision += 1;
                s.started = None;
                s.pane.reset();
            } else {
                w.request_animation_frame();
            }
        }
        s.pane.tick(w, cx);
        let samples = [
            ("Sunrise at Emerald Bay", Icon::Sunrise, 0xf18b31),
            ("Cypress grove", Icon::Trees, 0x2ca364),
            ("Snow line", Icon::MountainSnow, 0x2488df),
            ("Crossing the sound", Icon::Sailboat, 0x5856d6),
            ("Evening on the dunes", Icon::MoonStar, 0xca4b82),
            ("Overlook", Icon::Camera, 0x497991),
            ("Below the falls", Icon::WavesHorizontal, 0x398abd),
            ("Ridgeline", Icon::Mountain, 0x906043),
        ];
        let mut items = col().w_full().flex_shrink_0();
        for i in 0..samples.len() {
            let key = (i + samples.len() - s.revision % samples.len()) % samples.len();
            let (title, glyph, c) = samples[key];
            items = items
                .when(i != 0, |d| {
                    d.child(div().ml(px(56.)).h(px(1.)).bg(p.shade(20)))
                })
                .child(
                    ListRow::new(("story", key), title)
                        .icon(glyph, c)
                        .detail(if i == 0 {
                            "Just now".into()
                        } else {
                            format!("{} min", i * 3)
                        }),
                );
        }
        let pane = col()
            .size_full()
            .child(s.pane.wrap("stories", items, cx, |g| &mut g.feed.pane));
        let control = RefreshControl::new(
            "news",
            s.started.is_some(),
            pane,
            cx.listener(|g, _, _, cx| {
                if g.feed.started.is_none() {
                    g.feed.started = Some(glass::motion::now());
                    cx.notify();
                }
            }),
        )
        .track_scroll(&s.pane.scroll);
        f.stack()
            .child(
                row()
                    .px(px(12.))
                    .child(bold("Trip updates", 16., p.ink))
                    .child(gap())
                    .child(f.hint(format!("Local feed  ·  {} updates", s.revision))),
            )
            .child(
                div()
                    .h(px(294.))
                    .rounded(p.radius(9., 19.))
                    .overflow_hidden()
                    .bg(p.panel())
                    .child(control),
            )
    }
}
