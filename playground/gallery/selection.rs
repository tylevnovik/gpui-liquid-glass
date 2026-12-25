use super::*;
use glass::{PickerStyle, Popover, ProgressView, Slider};

pub(super) struct SelectionDemo {
    pub metric: usize,
    pub notes: bool,
    pub missing: bool,
    pub period: usize,
    pub mode: usize,
    pub lock: bool,
    pub level: f32,
    pub muted: bool,
}

impl Default for SelectionDemo {
    fn default() -> Self {
        Self {
            metric: 4,
            notes: false,
            missing: false,
            period: 1,
            mode: 0,
            lock: false,
            level: 0.65,
            muted: false,
        }
    }
}

const LATENCY: [(&str, &str, &str, [f32; 3]); 5] = [
    (
        "Mean",
        "算术平均值",
        "Sum of all response times divided by the request count.",
        [29., 57., 81.],
    ),
    (
        "P50",
        "中位数",
        "Half of the requests finished within this time.",
        [22., 46., 69.],
    ),
    (
        "P90",
        "第 90 百分位",
        "90% of the requests finished within this time.",
        [52., 96., 125.],
    ),
    (
        "P95",
        "第 95 百分位",
        "95% of the requests finished within this time.",
        [66., 113., 158.],
    ),
    (
        "P99",
        "第 99 百分位",
        "99% of the requests finished within this time.",
        [82., 149., 193.],
    ),
];

impl Gallery {
    pub(super) fn picker_demo(&self, p: Palette, cx: &Context<Self>) -> Div {
        let s = &self.selection;
        let f = Form::new(p);
        let (name, hint, definition, values) = LATENCY[s.metric];
        let choices = LATENCY
            .iter()
            .enumerate()
            .map(|(i, &(key, info, ..))| Choice::new(key, i == s.metric, i).hint(info))
            .collect();
        let picker = Picker::new(
            "latency",
            "Metric",
            choices,
            cx.listener(|g, &i, _, cx| {
                g.selection.metric = i;
                cx.notify();
            }),
        )
        .style(PickerStyle::End)
        .top_inset(68.)
        .track_scroll(&self.document.scroll)
        .probe("latency-picker");
        let notes = Popover::new(
            "latency-help",
            "How to read this",
            s.notes,
            col()
                .p(px(17.))
                .gap(px(7.))
                .child(bold(format!("{name}   {hint}"), 16., p.ink))
                .child(text(definition, 14., p.ink))
                .child(f.hint("Sample data  ·  Last 24 hours")),
            cx.listener(|g, &open, _, cx| {
                g.selection.notes = open;
                cx.notify();
            }),
        )
        .width(288.)
        .top_inset(68.)
        .track_scroll(&self.document.scroll);
        let header = row()
            .w_full()
            .flex_wrap()
            .justify_between()
            .gap(px(7.))
            .child(f.section("Response time"))
            .child(picker);
        let bars = col().w_full().gap(px(13.)).py(px(8.)).children(
            ["Cache", "Search", "Archive"]
                .into_iter()
                .enumerate()
                .map(|(i, label)| {
                    let v = (!(s.missing && i == 1)).then_some(values[i]);
                    row()
                        .gap(px(10.))
                        .child(text(label, 13., p.ink).w(px(58.)))
                        .child(
                            div().flex_1().child(
                                ProgressView::meter(
                                    ("latency-reading", i),
                                    label,
                                    v.map(|v| v / 200.),
                                )
                                .height(10.),
                            ),
                        )
                        .child(
                            text(
                                v.map_or_else(|| "—".into(), |v| format!("{v:.0} ms")),
                                13.,
                                p.muted,
                            )
                            .w(px(61.))
                            .text_right(),
                        )
                }),
        );
        f.card()
            .child(header)
            .child(probe("latency-bars", bars))
            .child(glass::components::hairline(p))
            .child(
                row()
                    .justify_between()
                    .flex_wrap()
                    .gap(px(7.))
                    .child(notes)
                    .child(Switch::new(
                        "latency-missing",
                        "Missing sample",
                        s.missing,
                        cx.listener(|g, _, _, cx| {
                            g.selection.missing = !g.selection.missing;
                            cx.notify();
                        }),
                    )),
            )
    }

    pub(super) fn segments_demo(&self, p: Palette, cx: &Context<Self>) -> Div {
        let s = &self.selection;
        let f = Form::new(p);
        let choices = Tabs::segments(
            "visit-period",
            p,
            ["Day", "Week", "Month"]
                .into_iter()
                .enumerate()
                .map(|(i, label)| (label, s.period == i, i)),
            false,
            cx.listener(|g, &i, _, cx| {
                g.selection.period = i;
                cx.notify()
            }),
        )
        .disabled(s.lock);
        let mode = Tabs::icon_labels(
            "visit-view",
            p,
            [
                (Icon::ChartColumn, "Chart"),
                (Icon::List, "List"),
                (Icon::Gauge, "Goal"),
            ]
            .into_iter()
            .enumerate()
            .map(|(i, (symbol, label))| (symbol, label, s.mode == i, i)),
            false,
            cx.listener(|g, &i, _, cx| {
                g.selection.mode = i;
                cx.notify()
            }),
        )
        .disabled(s.lock);
        let records = [[12, 8, 6], [60, 54, 36], [204, 176, 120]][s.period];
        let total = records.iter().sum::<u32>();
        let goal = [40, 200, 800][s.period];
        let detail = if s.mode == 2 {
            row().justify_center().child(
                glass::Gauge::new("walks-goal", "Walks", total as f32 / goal as f32, p.blue)
                    .size(116.)
                    .caption(format!("{total}/{goal}")),
            )
        } else {
            col().gap(px(11.)).justify_center().children(
                ["Harbor", "Meadow", "Forest"]
                    .into_iter()
                    .zip(records)
                    .enumerate()
                    .map(|(i, (place, n))| {
                        row()
                            .gap(px(10.))
                            .child(text(place, 14., p.ink).w(px(65.)))
                            .child(div().flex_1().when(s.mode == 0, |d| {
                                d.child(
                                    ProgressView::meter(
                                        ("visits", i),
                                        place,
                                        Some(n as f32 / total as f32),
                                    )
                                    .height(13.),
                                )
                            }))
                            .child(bold(n.to_string(), 14., p.ink))
                    }),
            )
        };
        f.card()
            .child(
                row()
                    .flex_wrap()
                    .gap(px(9.))
                    .justify_between()
                    .child(f.section("Walks"))
                    .child(choices),
            )
            .child(mode)
            .child(detail.h(px(118.)))
            .child(glass::components::hairline(p))
            .child(
                row()
                    .justify_between()
                    .child(bold(format!("{total} walks"), 14., p.ink))
                    .child(Switch::new(
                        "lock-period",
                        "Lock selection",
                        false,
                        cx.listener(|g, _, _, cx| {
                            g.selection.lock = !g.selection.lock;
                            cx.notify()
                        }),
                    )),
            )
    }

    pub(super) fn switches_demo(&self, width: f32, p: Palette, cx: &Context<Self>) -> Div {
        let s = &self.selection;
        let f = Form::new(p);
        let v = if s.muted { 0. } else { s.level };
        let level = Slider::new(
            "volume-slider",
            "Level",
            s.level,
            cx.listener(|g, &level, _, cx| {
                g.selection.level = level;
                cx.notify()
            }),
        )
        .step(0.05)
        .width((width - 131.).clamp(130., 382.));
        let display = row()
            .justify_center()
            .gap(px(4.))
            .h(px(108.))
            .children((0..28).map(|i| {
                let wave = (i as f32 * 0.67).sin().abs();
                let envelope = (i as f32 * std::f32::consts::PI / 27.).sin();
                div()
                    .w(px(6.))
                    .h(px(5. + v * 100. * envelope * (0.4 + wave * 0.6)))
                    .rounded_full()
                    .bg(if v == 0. { p.shade(62) } else { rgb(p.blue) })
            }));
        f.card()
            .child(
                row()
                    .justify_between()
                    .child(f.section("Level"))
                    .child(bold(format!("{:.0}%", 100. * v), 17., p.blue)),
            )
            .child(display)
            .child(
                row()
                    .w_full()
                    .justify_center()
                    .gap(px(10.))
                    .child(icon(Icon::Volume, 19., p.muted))
                    .child(level)
                    .child(icon(Icon::Volume2, 19., p.muted)),
            )
            .child(glass::components::hairline(p))
            .child(
                row()
                    .justify_between()
                    .flex_wrap()
                    .gap(px(7.))
                    .child(f.hint("Visual preview only"))
                    .child(Switch::new(
                        "volume-mute",
                        "Mute",
                        s.muted,
                        cx.listener(|g, _, _, cx| {
                            g.selection.muted = !g.selection.muted;
                            cx.notify()
                        }),
                    )),
            )
    }
}
