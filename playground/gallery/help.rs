use super::*;
use glass::{ActionButton, ButtonStyle, WebStatus, WebView};

#[derive(Default)]
pub(super) struct Help {
    pub index: usize,
    pub live: bool,
    pub status: Option<WebStatus>,
    pub paused: bool,
    open_note: bool,
}

struct Chapter {
    title: &'static str,
    text: &'static str,
    note: &'static str,
    html: &'static str,
}

macro_rules! chapter {
    ($title:literal,$text:literal,$note:literal) => {
        Chapter {
            title: $title,
            text: $text,
            note: $note,
            html: concat!(
                "<article><h2>",
                $title,
                "</h2><p>",
                $text,
                "</p><details><summary style='color:#4385db;cursor:pointer'>Try it</summary><p>",
                $note,
                "</p></details></article>"
            ),
        }
    };
}
const GUIDE: [Chapter; 3] = [
    chapter!(
        "One surface",
        "A moving lens shares the track beneath the labels. As you drag, the glass follows the pointer while the words stay in place.",
        "Press the selected item in Segmented controls. Move across its neighbor, then press Esc before releasing."
    ),
    chapter!(
        "Reading the edges",
        "A scroll edge softens content passing behind a floating accessory. The accessory itself stays legible.",
        "Open Scrolling tab bar. Scroll until the bar contracts. Choose Hard or Soft to compare the same edge."
    ),
    chapter!(
        "Shorter transitions",
        "Reduced motion keeps the destination and removes the extra travel. Every command is still available.",
        "In Controls, change the motion setting and try switching between labels again."
    ),
];

impl Gallery {
    pub(super) fn help_demo(&self, p: Palette, cx: &Context<Self>) -> Div {
        let f = Form::new(p);
        let s = &self.help;
        let index = s.index;
        let item = &GUIDE[index];
        let step = |id: &'static str, title: &'static str, glyph: Icon, next: Option<usize>| {
            probe(
                id,
                ActionButton::new(
                    id,
                    title,
                    cx.listener(move |g, _, _, cx| {
                        if let Some(i) = next {
                            g.help.index = i;
                            g.help.open_note = false;
                            g.help.status = None;
                            cx.notify();
                        }
                    }),
                )
                .symbol_only(glyph)
                .disabled(next.is_none())
                .style(ButtonStyle::Gray),
            )
        };
        let toggle = ActionButton::new(
            "live-help",
            if s.live { "Reader" } else { "Open in WebView2" },
            cx.listener(|g, _, _, cx| {
                g.help.live = !g.help.live;
                g.help.paused = false;
                g.help.status = None;
                cx.notify();
            }),
        )
        .style(ButtonStyle::Tinted);
        let page = col()
            .p(px(12.))
            .gap(px(10.))
            .child(bold(item.title, 21., p.ink))
            .child(text(item.text, 15., p.ink))
            .child(
                row().child(probe(
                    "try-tip",
                    ActionButton::new(
                        "topic-tip",
                        if s.open_note { "Hide tip" } else { "Try it" },
                        cx.listener(|g, _, _, cx| {
                            g.help.open_note = !g.help.open_note;
                            cx.notify();
                        }),
                    )
                    .style(ButtonStyle::Plain)
                    .small(),
                )),
            )
            .when(s.open_note, |d| d.child(text(item.note, 14., p.muted)));
        let content = if s.live {
            WebView::new("help-web", item.title, item.html)
                .visible(!s.paused)
                .fallback(page)
                .on_status(cx.listener(move |g, &status, _, cx| {
                    if g.help.live && index == g.help.index {
                        g.help.status = Some(status);
                        cx.notify()
                    }
                }))
                .into_any_element()
        } else {
            page.into_any_element()
        };
        let status = match (s.live, s.paused, s.status) {
            (false, _, _) => "Reader  ·  Offline",
            (true, true, _) => "Reader  ·  HTML hidden",
            (_, _, Some(WebStatus::Ready)) => "WebView2  ·  Offline",
            (_, _, Some(WebStatus::Unavailable)) => "WebView2 unavailable  ·  Reader",
            (_, _, Some(WebStatus::Failed)) => "Couldn’t load HTML  ·  Reader",
            _ => "Opening…",
        };
        let actions = row()
            .gap(px(8.))
            .flex_wrap()
            .child(step(
                "guide-prev",
                "Back",
                Icon::ChevronLeft,
                index.checked_sub(1),
            ))
            .child(step(
                "guide-next",
                "Forward",
                Icon::ChevronRight,
                (index + 1 < GUIDE.len()).then_some(index + 1),
            ))
            .child(f.hint(format!("{} / {}", index + 1, GUIDE.len())))
            .child(gap())
            .child(probe("live-help", toggle));
        f.card()
            .child(actions)
            .child(glass::components::hairline(p))
            .child(probe("reader-slot", div().w_full().h(px(214.)).child(content)).w_full())
            .child(
                row()
                    .flex_wrap()
                    .gap(px(8.))
                    .min_h(px(32.))
                    .justify_between()
                    .child(f.hint(status))
                    .when(s.live && s.status == Some(WebStatus::Ready), |d| {
                        d.child(Switch::new(
                            "hide-web",
                            "Hide HTML",
                            s.paused,
                            cx.listener(|g, _, _, cx| {
                                g.help.paused = !g.help.paused;
                                cx.notify();
                            }),
                        ))
                    }),
            )
    }
}
