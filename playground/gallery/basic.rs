use super::*;
use glass::{
    ActionButton, ActivityIndicator, ButtonStyle, Gauge, ProgressView, Rating, Slider, Stepper,
};
use std::time::Instant;

pub(super) struct Basic {
    pub last: Option<&'static str>,
    pub busy: bool,
    pub copies: i64,
    pub stars: usize,
    pub wrap: bool,
    pub progress: f32,
    pub started: Option<Instant>,
    pub unknown: bool,
}
impl Default for Basic {
    fn default() -> Self {
        Self {
            last: None,
            busy: false,
            copies: 2,
            stars: 3,
            wrap: false,
            progress: 0.62,
            started: None,
            unknown: false,
        }
    }
}

impl Gallery {
    pub(super) fn buttons(&self, p: Palette, cx: &Context<Self>) -> Div {
        use ButtonStyle::*;
        let form = Form::new(p);
        let button = |id: &'static str, label: &'static str, style| {
            ActionButton::new(
                id,
                label,
                cx.listener(move |s, _, _, cx| {
                    s.basic.last = Some(label);
                    cx.notify()
                }),
            )
            .style(style)
            .busy(self.basic.busy)
        };
        let styles = form
            .actions()
            .gap(px(12.))
            .child(probe("tone-plain", button("plain", "Plain", Plain)))
            .child(button("gray", "Gray", Gray))
            .child(button("tinted", "Tinted", Tinted))
            .child(button("filled", "Filled", Filled))
            .child(button("remove", "Remove", Destructive).icon(Icon::Trash))
            .child(probe(
                "tone-disabled",
                button("disabled", "Disabled", Gray).disabled(true),
            ));
        let busy = Switch::new(
            "busy-button",
            "Busy",
            self.basic.busy,
            cx.listener(|s, _, _, cx| {
                s.basic.busy = !s.basic.busy;
                cx.notify()
            }),
        );
        let overlay = row()
            .w_full()
            .h(px(150.))
            .rounded(p.radius(12., 22.))
            .justify_center()
            .bg(Scene::Alpine.background(p))
            .gap(px(13.))
            .child(
                button("heart", "Favorite", Glass)
                    .symbol_only(Icon::Heart)
                    .large(),
            )
            .child(button("save", "Save", Glass).icon(Icon::Bookmark).large())
            .child(probe(
                "tone-prominent",
                button("share", "Share", Prominent)
                    .icon(Icon::Share)
                    .large(),
            ));
        form.stack().child(overlay).child(
            form.card()
                .gap(px(17.))
                .child(form.section("Document actions").child(gap()).child(busy))
                .child(styles)
                .child(form.hint(self.basic.last.map_or_else(
                    || "Choose a button".into(),
                    |s| format!("Last action · {s}"),
                ))),
        )
    }

    pub(super) fn steps(&self, p: Palette, cx: &Context<Self>) -> Div {
        let f = Form::new(p);
        let step = Stepper::new(
            "copies",
            "Copies",
            self.basic.copies,
            1..=20,
            cx.listener(|s, &v, _, cx| {
                s.basic.copies = v;
                cx.notify()
            }),
        )
        .wraps(self.basic.wrap);
        let wrap = Switch::new(
            "wrap-step",
            "Wrap at the limits",
            self.basic.wrap,
            cx.listener(|s, _, _, cx| {
                s.basic.wrap = !s.basic.wrap;
                cx.notify()
            }),
        );
        let rating = Rating::new(
            "rating",
            "Paper quality",
            self.basic.stars,
            cx.listener(|s, &v, _, cx| {
                s.basic.stars = v;
                cx.notify()
            }),
        );
        let name = match self.basic.stars {
            0 => "Unrated",
            1 => "Poor",
            2 => "Fair",
            3 => "Good",
            4 => "Great",
            _ => "Excellent",
        };
        f.stack()
            .child(
                f.card()
                    .gap(px(14.))
                    .child(
                        f.section("Print copies")
                            .child(gap())
                            .child(bold(self.basic.copies.to_string(), 22., p.blue).mr(px(10.)))
                            .child(step),
                    )
                    .child(glass::components::hairline(p))
                    .child(
                        row()
                            .child(text("After 20", 14., p.ink))
                            .child(gap())
                            .child(wrap),
                    ),
            )
            .child(
                f.card()
                    .child(f.section("Paper quality").child(gap()).child(f.hint(name)))
                    .child(row().justify_center().child(rating)),
            )
    }

    pub(super) fn progress(&mut self, p: Palette, w: &Window, cx: &Context<Self>) -> Div {
        let f = Form::new(p);
        let now = glass::motion::now();
        if let Some(last) = self.basic.started {
            self.basic.progress = (self.basic.progress
                + now.saturating_duration_since(last).as_secs_f32() / 10.)
                .min(1.);
            self.basic.started = (self.basic.progress < 1.).then_some(now);
            if self.basic.started.is_some() {
                w.request_animation_frame()
            }
        }
        let current = self.basic.progress;
        let unknown = self.basic.unknown;
        let running = self.basic.started.is_some();
        let toggle = ActionButton::new(
            "play-transfer",
            if running {
                "Pause"
            } else if current >= 1. {
                "Restart"
            } else {
                "Run"
            },
            cx.listener(|s, _, _, cx| {
                if s.basic.progress >= 1. {
                    s.basic.progress = 0.;
                }
                s.basic.started = s.basic.started.is_none().then(glass::motion::now);
                cx.notify()
            }),
        )
        .icon(if running { Icon::Pause } else { Icon::Play });
        let unknown_switch = Switch::new(
            "unknown",
            "Unknown total",
            unknown,
            cx.listener(|s, _, _, cx| {
                s.basic.unknown = !s.basic.unknown;
                cx.notify();
            }),
        );
        let value = format!("{:.0}%", current * 100.);
        f.card()
            .gap(px(16.))
            .child(f.section("Transfer").child(gap()).child(unknown_switch))
            .child(probe(
                "transfer-track",
                ProgressView::new("transfer", "Transfer", (!unknown).then_some(current)),
            ))
            .child(
                row()
                    .gap(px(16.))
                    .child(
                        Slider::new(
                            "transfer-scrub",
                            "Completion",
                            current,
                            cx.listener(|s, &v, _, cx| {
                                s.basic.progress = v;
                                s.basic.started = None;
                                cx.notify()
                            }),
                        )
                        .width(208.),
                    )
                    .child(gap())
                    .child(probe("toggle-transfer", toggle)),
            )
            .child(glass::components::hairline(p))
            .child(
                row()
                    .justify_around()
                    .child(
                        col()
                            .gap(px(6.))
                            .items_center()
                            .child(Gauge::new("dial", "Storage", current, p.blue).caption(value))
                            .child(f.hint("Gauge")),
                    )
                    .child(
                        col()
                            .gap(px(6.))
                            .items_center()
                            .child(Gauge::rings(
                                "rings",
                                "Sessions",
                                [
                                    (current, p.minus),
                                    (current * 0.8, p.plus),
                                    (current.sqrt(), p.blue),
                                ],
                            ))
                            .child(f.hint("Activity rings")),
                    )
                    .child(
                        col()
                            .gap(px(6.))
                            .items_center()
                            .child(row().h(px(124.)).child(ActivityIndicator::new().size(32.)))
                            .child(f.hint("Activity")),
                    ),
            )
    }
}
