use super::*;

const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const THIS: [i32; 7] = [42, 68, 56, 91, 79, 109, 86];
const LAST: [i32; 7] = [29, 44, 64, 53, 63, 70, 62];
const PERIODS: [&str; 5] = ["Morning", "Noon", "Afternoon", "Evening", "Night"];
const HEAT: [[i32; 7]; 5] = [
    [16, 19, 24, 18, 35, 31, 24],
    [28, 36, 31, 42, 46, 73, 60],
    [22, 28, 34, 45, 50, 62, 42],
    [42, 68, 56, 91, 79, 109, 86],
    [8, 13, 9, 12, 23, 27, 10],
];

impl Gallery {
    pub(super) fn charts(&self, width: f32, p: Palette, cx: &Context<Self>) -> Div {
        let state = &self.visuals;
        let form = Form::new(p);
        let kind = Tabs::labels(
            "chart-kind",
            p,
            ["Line", "Bars", "Heat map"]
                .into_iter()
                .enumerate()
                .map(|(i, s)| (s, i == state.kind, i)),
            false,
            cx.listener(|s, &kind, _, cx| {
                s.visuals.kind = kind;
                s.visuals.point = None;
                cx.notify();
            }),
        );
        let mut controls = row().gap(px(10.)).child(kind).child(gap());
        let select = cx.listener(|s, &i: &usize, _, cx| {
            s.visuals.point = Some(i);
            cx.notify();
        });
        let (plot, label) = if state.kind == 2 {
            let mut cells = vec![];
            for (r, period) in PERIODS.iter().enumerate() {
                for (c, day) in DAYS.iter().enumerate() {
                    cells.push(HeatCell::new(*period, *day, Some(HEAT[r][c] as f64)));
                }
            }
            let label = state
                .point
                .and_then(|i| cells.get(i))
                .map(|cell| format!("{} · {}   {} visits", cell.column, cell.row, cell.display))
                .unwrap_or_else(|| "Darker cells indicate more visits.".to_owned());
            controls = controls.child(form.hint("Five time periods"));
            (
                HeatMap::new("week", cells)
                    .axis("Time of day")
                    .named_columns()
                    .row_height(32.)
                    .mark(state.point)
                    .build(p, select),
                label,
            )
        } else {
            controls = controls.child(Switch::new(
                "chart-compare",
                "Compare",
                !state.single_series,
                cx.listener(|s, _, _, cx| {
                    s.visuals.single_series = !s.visuals.single_series;
                    cx.notify();
                }),
            ));
            let values = |a: [i32; 7]| a.into_iter().map(|n| Some(n as f64));
            let mut series = vec![Series::values("This week", p.blue, values(THIS))];
            if !state.single_series {
                series.push(Series::values("Last week", p.plus, values(LAST)));
            }
            let label = state
                .point
                .map(|i| {
                    let mut name = format!("{}   {} visits", DAYS[i], THIS[i]);
                    if !state.single_series {
                        name.push_str(&format!("    {:+} vs last week", THIS[i] - LAST[i]));
                    }
                    name
                })
                .unwrap_or_else(|| "Evening visits · Monday to Sunday".to_owned());
            let labels = DAYS.map(String::from).to_vec();
            (
                Chart::new("week", labels, series)
                    .kind(if state.kind == 0 {
                        ChartKind::Lines
                    } else {
                        ChartKind::Bars
                    })
                    .height(162.)
                    .mark(state.point)
                    .on_pick(select)
                    .build(p, width - 40.),
                label,
            )
        };
        form.card().gap(px(16.)).child(controls).child(plot).child(
            row()
                .gap(px(7.))
                .child(icon(Icon::Activity, 16., p.blue))
                .child(form.hint(label)),
        )
    }

    pub(super) fn network(&self, width: f32, p: Palette, cx: &Context<Self>) -> Div {
        let form = Form::new(p);
        let names = [
            "Station", "Cliff", "Bridge", "Grove", "Beacon", "Pier", "Market", "Hill",
        ];
        let routes = [
            (0, 2),
            (1, 2),
            (0, 3),
            (3, 4),
            (0, 5),
            (1, 5),
            (6, 5),
            (3, 7),
            (6, 7),
        ];
        let active = self.visuals.active.as_deref();
        let nodes = names
            .iter()
            .enumerate()
            .map(|(i, &name)| {
                let degree = routes.iter().filter(|&&(a, b)| a == i || b == i).count();
                Node {
                    id: name.to_owned(),
                    caption: name.to_owned(),
                    tip: format!("{name} · {degree} connections"),
                    color: graph::color(p, i),
                    active: Some(name) == active,
                    seed: i == 0,
                }
            })
            .collect();
        let edges = routes
            .iter()
            .enumerate()
            .map(|(i, &(a, b))| {
                Edge(
                    a,
                    b,
                    0.2 + i as f32 / 12.,
                    format!(
                        "{} {} {} · {} min",
                        names[a],
                        if self.visuals.directed { "→" } else { "↔" },
                        names[b],
                        5 + i * 3
                    ),
                )
            })
            .collect();
        let scene = GraphScene {
            nodes,
            edges,
            width: width - 40.,
            directed: self.visuals.directed,
        };
        let graph = self.graph.build(
            p,
            scene,
            std::convert::identity,
            cx.listener(|s, id: &String, _, cx| {
                s.visuals.active = Some(id.clone());
                cx.notify();
            }),
        );
        form.card()
            .child(
                row()
                    .gap(px(12.))
                    .child(form.section(active.unwrap_or("Eight stops")))
                    .child(gap())
                    .child(Switch::new(
                        "graph-arrows",
                        "Directed",
                        self.visuals.directed,
                        cx.listener(|s, _, _, cx| {
                            s.visuals.directed = !s.visuals.directed;
                            cx.notify();
                        }),
                    )),
            )
            .child(graph)
    }

    pub(super) fn metrics(&self, width: f32, p: Palette, cx: &Context<Self>) -> Div {
        let form = Form::new(p);
        let q = self.visuals.quarter;
        let periods = Tabs::labels(
            "metrics-period",
            p,
            [("Month", !q, false), ("Quarter", q, true)],
            false,
            cx.listener(|s, &value, _, cx| {
                s.visuals.quarter = value;
                cx.notify();
            }),
        );
        let entries = if q {
            [
                (
                    "Visits",
                    "36,542",
                    "+8.9%",
                    "2,986 more visits than in the previous quarter.",
                    p.blue,
                ),
                (
                    "Orders",
                    "1,475",
                    "+5.2%",
                    "73 additional orders were placed this quarter.",
                    p.plus,
                ),
                (
                    "Returns",
                    "92",
                    "−12.4%",
                    "13 fewer items came back this quarter.",
                    p.amber,
                ),
            ]
        } else {
            [
                (
                    "Visits",
                    "12,840",
                    "+12.0%",
                    "1,376 more visits than in the previous month.",
                    p.blue,
                ),
                (
                    "Orders",
                    "531",
                    "+7.7%",
                    "38 additional orders were placed this month.",
                    p.plus,
                ),
                (
                    "Returns",
                    "28",
                    "−6.7%",
                    "Two fewer items came back this month.",
                    p.amber,
                ),
            ]
        };
        let cards = MetricCard::new(p, width);
        let group = cards.group();
        #[cfg(feature = "capture")]
        let group =
            group.on_children_prepainted(|b, _, cx| glass::capture::record("figures", &b, cx));
        let mut group = group;
        for (i, (name, note, delta, _, color)) in entries.iter().copied().enumerate() {
            group = group.child(
                tap(("figure", i))
                    .flex_1()
                    .min_w_0()
                    .relative()
                    .aria_label(name)
                    .aria_selected(i == self.visuals.metric)
                    .when(i == self.visuals.metric, |d| d.bg(tint(color, 19)))
                    .child(p.row_feedback())
                    .child(cards.item(name, note, delta, color))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.visuals.metric = i;
                        cx.notify();
                    })),
            );
        }
        let (name, _, _, detail, color) = entries[self.visuals.metric];
        form.stack().gap(px(16.)).child(periods).child(group).child(
            form.card()
                .child(form.section(name))
                .child(form.callout(detail, color)),
        )
    }

    pub(super) fn timeline(&self, p: Palette, cx: &Context<Self>) -> Div {
        let form = Form::new(p);
        let items = [
            (
                "Mar 06",
                "Field notes",
                "Collected sketches, photographs and walking times at eight stops.",
                p.blue,
            ),
            (
                "Mar 12",
                "First draft",
                "Connected the stops and labeled routes by walking time.",
                p.amber,
            ),
            (
                "Mar 19",
                "Route review",
                "Added an accessible alternate path around the cliff steps.",
                p.card[0],
            ),
            (
                "Mar 29",
                "Guide published",
                "Published a pocket map and a single-page route guide.",
                p.plus,
            ),
        ];
        let mut timeline = Timeline::new(p).date_width(74.);
        let reverse = self.visuals.reversed;
        for pos in 0..items.len() {
            let i = if reverse { items.len() - 1 - pos } else { pos };
            let (date, title, details, color) = items[i];
            let open = self.visuals.milestone == Some(i);
            let button = tap(("milestone", i))
                .aria_label(title)
                .h(px(27.))
                .gap(px(8.))
                .relative()
                .rounded(px(8.))
                .px(px(8.))
                .child(p.feedback())
                .child(bold(title, 13.5, p.ink))
                .child(icon(
                    if open {
                        Icon::ChevronDown
                    } else {
                        Icon::ChevronRight
                    },
                    14.,
                    p.muted,
                ))
                .on_click(cx.listener(move |s, _, _, cx| {
                    s.visuals.milestone = (!open).then_some(i);
                    cx.notify();
                }));
            let item = col()
                .gap(px(4.))
                .items_start()
                .child(probe(
                    ["milestone-a", "milestone-b", "milestone-c", "milestone-d"][i],
                    button,
                ))
                .when(open, |d| d.child(form.hint(details).ml(px(8.))));
            timeline.push(date, color, item);
        }
        form.card()
            .gap(px(20.))
            .child(
                row()
                    .child(form.section("Walking guide"))
                    .child(gap())
                    .child(Switch::new(
                        "timeline-order",
                        "Newest first",
                        reverse,
                        cx.listener(|s, _, _, cx| {
                            s.visuals.reversed = !s.visuals.reversed;
                            cx.notify();
                        }),
                    )),
            )
            .child(timeline.build())
    }
}
