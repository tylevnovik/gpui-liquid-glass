//! Timeline geometry. The label, metadata and interactive content belong
//! to the consumer, so labels can open a document or reveal more details.
use crate::components::*;
use gpui_kit::{prelude::*, *};

pub struct Timeline {
    p: Palette,
    entries: Vec<(SharedString, u32, Div)>,
    date_width: f32,
}
impl Timeline {
    pub fn new(p: Palette) -> Self {
        Self {
            p,
            entries: Vec::new(),
            date_width: 35.,
        }
    }
    pub fn date_width(mut self, width: f32) -> Self {
        self.date_width = width.max(20.);
        self
    }
    pub fn push(&mut self, date: impl Into<SharedString>, tone: u32, content: Div) {
        self.entries.push((date.into(), tone, content));
    }
    pub fn build(self) -> Div {
        let p = self.p;
        let count = self.entries.len();
        let mut spine = col().w_full().flex_shrink_0();
        for (i, (date, tone, content)) in self.entries.into_iter().enumerate() {
            let last = i + 1 == count;
            let guide = col()
                .relative()
                .items_center()
                .w(px(16.))
                .flex_shrink_0()
                .when(!last, |d| {
                    d.child(
                        div()
                            .absolute()
                            .top(px(17.))
                            .bottom(px(-7.))
                            .w(px(1.5))
                            .bg(p.shade(43)),
                    )
                })
                .child(
                    row()
                        .mt(px(5.))
                        .size(px(14.))
                        .justify_center()
                        .rounded_full()
                        .bg(tint(tone, 35))
                        .child(dot(tone)),
                );

            let row = row()
                .gap(px(8.))
                .flex_shrink_0()
                .items_stretch()
                .child(
                    bold(date, 13., p.ink)
                        .w(px(self.date_width))
                        .flex_shrink_0()
                        .line_height(px(24.)),
                )
                .child(guide)
                .child(content.flex_1().min_w_0().when(!last, |d| d.pb(px(12.))));
            spine = spine.child(row);
        }
        spine
    }
}
