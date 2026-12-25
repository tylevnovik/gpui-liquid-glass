use super::*;
use glass::{PasteControl, PasteStyle};

#[derive(Default)]
pub(super) struct PasteSample {
    pub mode: usize,
    pub style: usize,
    pub reads: usize,
    pub received: usize,
}

impl Gallery {
    pub(super) fn paste_demo(&self, p: Palette, cx: &Context<Self>) -> Div {
        let f = Form::new(p);
        let s = &self.paste;
        let origin = Tabs::labels(
            "paste-kind",
            p,
            ["Sample", "Empty", "System"]
                .into_iter()
                .enumerate()
                .map(|(i, name)| (name, s.mode == i, i)),
            false,
            cx.listener(|g, &i, _, cx| {
                g.paste = PasteSample {
                    mode: i,
                    style: g.paste.style,
                    ..Default::default()
                };
                cx.notify()
            }),
        );
        let labels = Tabs::labels(
            "paste-style",
            p,
            ["Both", "Icon", "Label"]
                .into_iter()
                .enumerate()
                .map(|(i, name)| (name, s.style == i, i)),
            false,
            cx.listener(|g, &i, _, cx| {
                g.paste.style = i;
                cx.notify()
            }),
        );
        let owner = cx.entity();
        let paste = PasteControl::new("paste-button", "Paste", move |data, _, cx| {
            owner.update(cx, |g, cx| {
                g.paste.reads += 1;
                g.paste.received = data.map_or(0, |d| d.entries().len());
                cx.notify()
            });
        })
        .display(
            [
                PasteStyle::IconAndLabel,
                PasteStyle::Icon,
                PasteStyle::Label,
            ][s.style],
        );
        let paste = match s.mode {
            0 => paste.source(|_| Some(ClipboardItem::new_string("Windward".into()))),
            1 => paste.source(|_| None),
            _ => paste,
        };
        let count = if s.reads == 0 {
            "Ready to paste".to_string()
        } else {
            format!("Items received · {}", s.received)
        };
        f.stack()
            .child(
                f.card()
                    .child(
                        row()
                            .child(bold("Clipboard", 15., p.ink))
                            .child(gap())
                            .child(origin),
                    )
                    .child(
                        row()
                            .child(bold("Display", 15., p.ink))
                            .child(gap())
                            .child(labels),
                    ),
            )
            .child(
                f.card().child(
                    col()
                        .items_center()
                        .justify_center()
                        .gap(px(18.))
                        .min_h(px(214.))
                        .child(icon(
                            if s.received == 0 {
                                Icon::Clipboard
                            } else {
                                Icon::CircleCheck
                            },
                            42.,
                            p.blue,
                        ))
                        .child(bold(count, 18., p.ink))
                        .child(probe("paste-now", paste))
                        .child(f.hint(if s.mode == 2 {
                            "Paste will read the system clipboard."
                        } else {
                            "Sample data only. Your clipboard stays untouched."
                        })),
                ),
            )
    }
}
