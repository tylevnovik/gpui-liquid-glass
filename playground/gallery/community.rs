//! The contributed controls run here with the same host as the rest of the gallery.
use super::*;
use glass::{DropContent, HistogramBin, RankedItem, drop_zone, histogram, ranked_bars};

const SITES: [(&str, u64); 5] = [
    ("Tidal flats", 1_340),
    ("Estuaries", 904),
    ("Seagrass beds", 462),
    ("Rock pools", 109),
    ("Open ocean", 0),
];

impl Gallery {
    pub(super) fn ranking(&self, p: Palette, cx: &Context<Self>) -> Div {
        let form = Form::new(p);
        let sort = Tabs::labels(
            "rank-order",
            p,
            [
                ("Highest first", !self.ascending, false),
                ("Lowest first", self.ascending, true),
            ],
            false,
            cx.listener(|s, &up, _, cx| {
                s.ascending = up;
                cx.notify()
            }),
        );
        let items = (0..SITES.len()).map(|pos| {
            let i = if self.ascending {
                SITES.len() - pos - 1
            } else {
                pos
            };
            let (name, n) = SITES[i];
            RankedItem::new(name, name, n, i)
        });
        let chart = ranked_bars(
            "habitats",
            p,
            p.card[0],
            items,
            cx.listener(|s, &i, _, cx| {
                s.rank = Some(i);
                cx.notify()
            }),
        );
        let selected = self.rank.map_or_else(
            || "Select a habitat".to_string(),
            |i| {
                let (name, count) = SITES[i];
                format!("{name} · {count} observations")
            },
        );
        form.card()
            .gap(px(14.))
            .child(
                form.section("Coastal observations")
                    .child(gap())
                    .child(sort),
            )
            .child(chart)
            .child(form.callout(selected, p.card[0]))
    }

    pub(super) fn distribution(&self, p: Palette, cx: &Context<Self>) -> Div {
        let form = Form::new(p);
        let periods = Tabs::labels(
            "walk-period",
            p,
            [
                ("Morning", !self.afternoon, false),
                ("Afternoon", self.afternoon, true),
            ],
            false,
            cx.listener(|s, &afternoon, _, cx| {
                s.afternoon = afternoon;
                s.walk = None;
                cx.notify();
            }),
        );
        let values = if self.afternoon {
            [Some(3), Some(7), Some(5), Some(8), Some(1), Some(0)]
        } else {
            [Some(4), Some(9), Some(0), None, Some(3), Some(1)]
        };
        let bins = values.into_iter().enumerate().map(|(i, count)| {
            let start = i * 10;
            let interval = format!("{start}–{}", start + 9);
            let description = match count {
                Some(n) => format!("{interval} minutes · {n} walks"),
                None => format!("{interval} minutes · data unavailable"),
            };
            HistogramBin::new(interval.clone(), interval, count, p.card[0], start)
                .description(description)
                .selected(self.walk == Some(start))
        });
        let chart = histogram(
            "walk-time",
            p,
            bins,
            cx.listener(|s, &start, _, cx| {
                s.walk = Some(start);
                cx.notify();
            }),
        );
        let selected = self.walk.map_or_else(
            || "Select a time interval. A dash marks an unavailable count.".to_owned(),
            |start| {
                format!(
                    "{start}–{} minutes · {} walks",
                    start + 9,
                    values[start / 10].unwrap_or(0)
                )
            },
        );
        form.card()
            .gap(px(14.))
            .child(form.section("Walking time").child(gap()).child(periods))
            .child(chart)
            .child(form.callout(selected, p.card[0]))
    }

    fn receive(&mut self, payload: &DropContent, _: &mut Window, cx: &mut Context<Self>) {
        self.dropped = Some(Self::describe(payload, self.drop_tab));
        cx.notify()
    }
    fn describe(payload: &DropContent, tab: usize) -> String {
        match payload {
            DropContent::Paths(paths) if tab == 0 => {
                format!("{} file(s) received", paths.paths().len())
            }
            DropContent::Paths(paths) => {
                let count = paths
                    .paths()
                    .iter()
                    .filter(|path| {
                        path.extension().is_some_and(|s| {
                            matches!(
                                s.to_string_lossy().to_ascii_lowercase().as_str(),
                                "jpg" | "jpeg" | "png" | "webp" | "gif"
                            )
                        })
                    })
                    .count();
                format!(
                    "{count} image filename(s) out of {} items",
                    paths.paths().len()
                )
            }
            DropContent::Image(image) => format!("Pasted image · {} bytes", image.bytes().len()),
        }
    }
    pub(super) fn accept_paste(&mut self, cx: &mut Context<Self>) {
        self.take_clipboard(cx.read_from_clipboard(), cx);
    }
    fn take_clipboard(&mut self, item: Option<ClipboardItem>, cx: &mut Context<Self>) {
        self.dropped = Some(item.and_then(DropContent::from_clipboard).map_or_else(
            || "No files or image on the clipboard".into(),
            |data| Self::describe(&data, self.drop_tab),
        ));
        cx.notify();
    }
    pub(super) fn drop_sample(&self, p: Palette, cx: &Context<Self>) -> Div {
        let form = Form::new(p);
        let tabs = Tabs::icon_labels(
            "import-kind",
            p,
            [
                (Icon::Files, "All files", self.drop_tab == 0, 0),
                (Icon::Image, "Images", self.drop_tab == 1, 1),
            ],
            false,
            cx.listener(|s, &i, _, cx| {
                s.drop_tab = i;
                s.dropped = None;
                cx.notify()
            }),
        );
        let area = drop_zone(
            "receive",
            "Drop files to count them",
            p,
            cx.listener(Self::receive),
        )
        .w_full()
        .h(px(152.))
        .bg(p.shade(8))
        .items_center()
        .justify_center()
        .gap(px(8.))
        .child(icon(
            if self.dropped.is_none() {
                Icon::Import
            } else {
                Icon::CircleCheck
            },
            34.,
            p.blue,
        ))
        .child(bold(
            self.dropped
                .clone()
                .unwrap_or_else(|| "Drop files here".into()),
            16.,
            p.ink,
        ))
        .child(form.hint("Names and clipboard contents stay private."));
        let sample = button("sample-files", Icon::Play, "Try sample", true, cx).on_click(
            cx.listener(|s, _, w, cx| {
                s.receive(
                    &DropContent::Paths(ExternalPaths(
                        vec!["Bay.png".into(), "Notes.md".into()].into(),
                    )),
                    w,
                    cx,
                )
            }),
        );
        let owner = cx.entity();
        let paste = glass::PasteControl::new("paste-files", "Paste", move |data, _, cx| {
            owner.update(cx, |s, cx| s.take_clipboard(data, cx));
        });
        form.card()
            .items_center()
            .gap(px(18.))
            .child(col().w_full().max_w(px(390.)).child(tabs))
            .child(probe("drop-zone", area).w_full())
            .child(
                form.actions()
                    .child(probe("file-sample", sample))
                    .child(paste),
            )
    }
}
