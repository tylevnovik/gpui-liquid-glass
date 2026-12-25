use super::browser::{ART, landscape};
use super::*;
use glass::{ActionButton, ButtonStyle, Emphasis, GroupBox, Label, LabelStyle, Lockup};

#[derive(Default)]
pub(super) struct ReadingStyle {
    pub size: usize,
    pub center: bool,
    pub limit: bool,
    pub copied: bool,
    pub artwork: usize,
    pub short: bool,
}
const NOTE: &str = "The path turns inland just past the lighthouse. Follow the stone steps to a low ridge. From there the trail leads back to the harbor.";
impl Gallery {
    pub(super) fn labels_demo(&self, width: f32, p: Palette, cx: &Context<Self>) -> Div {
        let s = &self.labels;
        let f = Form::new(p);
        let sizes = [1., 1.25, 1.65, 2.];
        let scale = sizes[s.size];
        let adjust = Tabs::labels(
            "label-size",
            p,
            ["100%", "125%", "165%", "200%"]
                .into_iter()
                .enumerate()
                .map(|(i, v)| (v, i == s.size, i)),
            false,
            cx.listener(|g, &i, _, cx| {
                g.labels.size = i;
                cx.notify()
            }),
        );
        let center = Switch::new(
            "label-center",
            "Center",
            s.center,
            cx.listener(|g, _, _, cx| {
                g.labels.center = !g.labels.center;
                cx.notify()
            }),
        );
        let limit = Switch::new(
            "label-limit",
            "One line",
            s.limit,
            cx.listener(|g, _, _, cx| {
                g.labels.limit = !g.labels.limit;
                cx.notify()
            }),
        );
        let copy = ActionButton::new(
            "copy-trail",
            if s.copied { "Copied" } else { "Copy" },
            cx.listener(|g, _, _, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(NOTE.to_string()));
                g.labels.copied = true;
                cx.notify()
            }),
        )
        .style(ButtonStyle::Plain)
        .small();
        let line = |value, style| {
            Label::new(value)
                .style(style)
                .scale(scale)
                .when(s.center, |l| l.centered())
        };
        let content = col()
            .gap(px(7.))
            .w_full()
            .max_w(px(width.min(650.)))
            .when(s.center, |d| d.mx_auto())
            .child(line("Harbor loop", LabelStyle::Title))
            .child(
                line("Coastal trail", LabelStyle::Callout)
                    .emphasis(Emphasis::Accent)
                    .symbol(Icon::MapPin),
            )
            .child(
                probe(
                    "trail-content",
                    div()
                        .w_full()
                        .child(line(NOTE, LabelStyle::Body).lines(usize::from(s.limit))),
                )
                .w_full(),
            )
            .child(line("Saved yesterday", LabelStyle::Caption).emphasis(Emphasis::Tertiary));
        let group = GroupBox::new("reader-style", "Trail notes", content)
            .footer("Copy includes the complete paragraph, even in single-line mode.");
        f.stack()
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .flex_wrap()
                    .gap(px(9.))
                    .child(adjust)
                    .child(row().gap(px(13.)).child(center).child(limit).child(copy)),
            )
            .child(group)
    }
    pub(super) fn lockups_demo(&self, p: Palette, cx: &Context<Self>) -> Div {
        let s = &self.labels;
        let f = Form::new(p);
        let items = row().gap(px(6.)).w_full().children((0..3).map(|i| {
            let index = i + 3;
            let cover = Lockup::new(
                ("poster", i),
                ART[index].0,
                landscape(index).h_full(),
                cx.listener(move |g, _, _, cx| {
                    g.labels.artwork = i;
                    cx.notify()
                }),
            )
            .selected(s.artwork == i)
            .when(!s.short, |d| {
                d.caption(format!("{} photographs", 8 + i * 4))
            });
            div().flex_1().min_w_0().h(px(166.)).child(cover)
        }));
        #[cfg(feature = "capture")]
        let items =
            items.on_children_prepainted(|b, _, cx| glass::capture::record("posters", &b, cx));
        let i = s.artwork + 3;
        f.card()
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .child(f.section("Field albums"))
                    .child(Switch::new(
                        "album-captions",
                        "Captions",
                        !s.short,
                        cx.listener(|g, _, _, cx| {
                            g.labels.short = !g.labels.short;
                            cx.notify()
                        }),
                    )),
            )
            .child(items)
            .child(glass::components::hairline(p))
            .child(
                row()
                    .gap(px(9.))
                    .child(icon(Icon::Images, 18., p.blue))
                    .child(bold(ART[i].0, 15., p.ink))
                    .child(gap())
                    .child(f.hint(format!("Album {} of 3", s.artwork + 1))),
            )
    }
}
