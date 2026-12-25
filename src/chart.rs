//! Line and grouped bar charts. Missing values leave a gap. Numeric scales
//! have a zero baseline and rank scales run upwards to first place.
mod heatmap;
use crate::{Form, components::*};
use gpui_kit::{component::tooltip::Tooltip, prelude::*, *};
pub use heatmap::{HeatCell, HeatMap};
use std::rc::Rc;

fn brief(s: &str, n: usize) -> String {
    if s.chars().count() > n {
        format!("{}…", s.chars().take(n).collect::<String>())
    } else {
        s.to_owned()
    }
}
fn tick(v: f64) -> String {
    if v == 0. {
        return "0".into();
    }
    let a = v.abs();
    if !(0.0001..1_000_000.).contains(&a) {
        return format!("{v:.2e}");
    }
    format!("{v:.5}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_owned()
}

fn precise(f: f64) -> String {
    if f != 0. && f.abs() < 0.0001 {
        return format!("{f:.6e}");
    }
    format!("{f:.7}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_owned()
}

// Bounds are listed from the bottom to the top of the chart. A ranking
// improves upwards. All four intervals must have integer endpoints.
fn axis_bounds(low: f64, high: f64, ranks: bool) -> (f64, f64) {
    if ranks {
        (1. + ((high - 1.) / 4.).ceil().max(1.) * 4., 1.)
    } else if low == high {
        (0., 1.)
    } else if (low == 0.) != (high == 0.) {
        // Single-sided scales get four readable steps. Keep a signed
        // domain unchanged so the zero baseline retains its true position.
        let peak = low.abs().max(high.abs());
        let order = 10f64.powf((peak / 4.).log10().floor());
        let rounded = [1., 1.5, 2., 2.5, 3., 4., 5., 6., 8., 10.]
            .into_iter()
            .map(|n| 4. * n * order)
            .find(|n| n.is_finite() && *n >= peak)
            .unwrap_or(peak);
        if low == 0. {
            (0., rounded)
        } else {
            (-rounded, 0.)
        }
    } else {
        (low, high)
    }
}

pub struct Series {
    name: String,
    note: &'static str,
    color: u32,
    ranks: bool,
    values: Vec<Option<f64>>,
}
impl Series {
    pub fn values(
        name: impl Into<String>,
        color: u32,
        values: impl IntoIterator<Item = Option<f64>>,
    ) -> Self {
        Self {
            name: name.into(),
            note: "",
            ranks: false,
            color,
            values: values
                .into_iter()
                .map(|v| v.filter(|x| x.is_finite()))
                .collect(),
        }
    }
    pub fn with_rank_axis(mut self) -> Self {
        self.ranks = true;
        for value in &mut self.values {
            if value.is_some_and(|rank| rank < 1.) {
                *value = None;
            }
        }
        self
    }

    pub fn with_note(mut self, note: &'static str) -> Self {
        self.note = note;
        self
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum ChartKind {
    #[default]
    Lines,
    Bars,
}

type Pick = Rc<dyn Fn(&usize, &mut Window, &mut App)>;
pub struct Chart {
    id: ElementId,
    labels: Vec<String>,
    series: Vec<Series>,
    kind: ChartKind,
    mark: Option<usize>,
    change: Option<Pick>,
    height: f32,
    empty: SharedString,
}
impl Chart {
    pub fn new(id: impl Into<ElementId>, labels: Vec<String>, series: Vec<Series>) -> Self {
        Self {
            id: id.into(),
            labels,
            series,
            kind: ChartKind::Lines,
            mark: None,
            change: None,
            height: 146.,
            empty: "No values to plot in this range.".into(),
        }
    }
    pub fn kind(mut self, kind: ChartKind) -> Self {
        self.kind = kind;
        self
    }
    pub fn mark(mut self, mark: Option<usize>) -> Self {
        self.mark = mark.filter(|&i| i < self.labels.len());
        self
    }
    pub fn height(mut self, height: f32) -> Self {
        if height.is_finite() {
            self.height = height.clamp(84., 1024.)
        }
        self
    }
    pub fn empty(mut self, label: impl Into<SharedString>) -> Self {
        self.empty = label.into();
        self
    }
    pub fn on_pick(mut self, change: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(change));
        self
    }
    pub fn build(self, p: Palette, width: f32) -> Div {
        self.labelled(p, width, |_| "")
    }
    pub fn labelled(self, p: Palette, width: f32, tick_name: impl Fn(&str) -> &'static str) -> Div {
        let Self {
            labels,
            series,
            kind,
            mark,
            change,
            id,
            empty,
            height,
        } = self;
        let bars = kind == ChartKind::Bars;
        let form = Form::new(p);
        let count = labels.len();
        if count == 0
            || series.is_empty()
            || series.iter().any(|s| s.values.len() != count)
            || !series.iter().flat_map(|s| &s.values).any(Option::is_some)
        {
            return form.hint(empty);
        }
        let mut legend = form.actions();
        let (mut low, mut high) = (0f64, 0f64);
        for s in &series {
            legend = legend.child(dot(s.color)).child(form.hint(s.name.clone()));
            if !s.note.is_empty() {
                legend = legend.child(text(s.note, 12.5, p.muted).line_height(px(20.)));
            }
            for &v in s.values.iter().flatten() {
                low = low.min(v);
                high = high.max(v);
            }
        }
        let tips: Vec<_> = labels
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let data = series
                    .iter()
                    .map(|s| {
                        let value = s.values[i].map_or_else(|| "—".to_string(), precise);
                        format!("{}  {value}", s.name)
                    })
                    .collect::<Vec<_>>()
                    .join("   ·   ");
                format!("{t}    {data}")
            })
            .collect();
        let ranks = !bars && series.iter().all(|s| s.ranks);
        let (low, high) = axis_bounds(low, high, ranks);
        if !(high - low).is_finite() {
            return form.hint(empty);
        }
        let group = series.len() as f32;

        let map_y = move |v| height * ((high - v) / (high - low)) as f32;
        let plot = canvas(
            |_, _, _| (),
            move |b, _, w, _| {
                let width = f32::from(b.size.width);
                let step = width / count as f32;
                let at =
                    |i: usize, v: f64| b.origin + point(px((i as f32 + 0.5) * step), px(map_y(v)));
                for i in 0..=4 {
                    let y = height * (i as f32 / 4.);
                    w.paint_quad(fill(
                        Bounds::new(b.origin + point(px(0.), px(y)), size(px(width), px(1.))),
                        p.shade(21),
                    ));
                }
                let zero = map_y(0.);
                if !ranks {
                    w.paint_quad(fill(
                        Bounds::new(b.origin + point(px(0.), px(zero)), size(px(width), px(1.))),
                        p.shade(55),
                    ));
                }
                if let Some(i) = mark {
                    let mut guide = PathBuilder::stroke(px(1.6));
                    guide.move_to(at(i, low));
                    guide.line_to(at(i, high));
                    if let Ok(path) = guide.build() {
                        w.paint_path(path, tint(p.amber, 170));
                    }
                }
                for (slot, s) in series.into_iter().enumerate() {
                    if bars {
                        let bar_width = (step * 0.67).min(48. * group) / group;
                        for (i, v) in s.values.iter().enumerate() {
                            if let Some(v) = v {
                                let h = (map_y(*v) - zero).abs();
                                if h > 0. {
                                    let top = at(i, v.max(0.))
                                        - point(px(bar_width * (group / 2. - slot as f32)), px(0.));
                                    w.paint_quad(
                                        fill(
                                            Bounds::new(top, size(px(bar_width), px(h))),
                                            tint(s.color, 215),
                                        )
                                        .corner_radii(px(2.)),
                                    );
                                }
                            }
                        }
                        continue;
                    }
                    let mut line = PathBuilder::stroke(px(2.2));
                    let mut previous = false;
                    for (i, v) in s.values.iter().enumerate() {
                        if let Some(v) = v {
                            if previous {
                                line.line_to(at(i, *v))
                            } else {
                                line.move_to(at(i, *v))
                            }
                        }
                        previous = v.is_some();
                    }
                    if let Ok(path) = line.build() {
                        w.paint_path(path, rgb(s.color));
                    }
                    for (i, v) in s.values.iter().enumerate() {
                        if let Some(v) = v {
                            if count > 60 && mark != Some(i) && i > 0 && s.values[i - 1].is_some() {
                                continue;
                            }
                            let r = if mark == Some(i) { 4.6 } else { 2.8 };
                            let origin = at(i, *v) - point(px(r), px(r));
                            w.paint_quad(
                                fill(
                                    Bounds::new(origin, size(px(2. * r), px(2. * r))),
                                    rgb(s.color),
                                )
                                .corner_radii(px(r)),
                            );
                        }
                    }
                }
            },
        )
        .absolute()
        .size_full();
        let mut axis = col().relative().w(px(73.)).h(px(height)).flex_shrink_0();
        for i in 0..=4 {
            let v = high - (high - low) * (i as f64 / 4.);
            axis = axis.child(
                text(
                    if ranks { format!("#{v:.0}") } else { tick(v) },
                    11.,
                    p.muted,
                )
                .absolute()
                .top(px(map_y(v) - 9.))
                .pr(px(7.))
                .w_full()
                .text_right(),
            );
        }
        let track = row().relative().flex_1().h(px(height));
        #[cfg(feature = "capture")]
        let track = track.on_children_prepainted(|b, _, cx| {
            if b.len() > 1 {
                crate::capture::record("chart-points", &b[1..], cx);
            }
        });
        let mut track = track.child(plot);
        let step = (count as f32 / ((width - 140.) / 85.).max(2.)).ceil() as usize;
        for (i, (label, tip)) in labels.into_iter().zip(tips).enumerate() {
            let (tag, tip) = match tick_name(&label) {
                "" => (brief(&label, 10), tip),
                name => (name.to_owned(), format!("{name} · {tip}")),
            };
            let mut place = div()
                .id((id.clone(), i.to_string()))
                .flex_1()
                .min_w_0()
                .h_full()
                .relative()
                .aria_label(tip.clone())
                .child(crate::components::Feedback::new(
                    p.radius(2., 7.),
                    tint(p.blue, 19),
                    tint(p.blue, 30),
                ))
                .tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx));
            if let Some(handler) = change.clone() {
                place = place
                    .cursor_pointer()
                    .role(Role::Button)
                    .focusable()
                    .tab_stop(true)
                    .focus_visible(|s| s.shadow(focus_ring(p.blue)))
                    .on_click(move |_, w, cx| {
                        cx.stop_propagation();
                        handler(&i, w, cx);
                    });
            }
            if i == 0 || i + 1 == count || (i % step == 0 && i + step < count) {
                place = place.child(
                    div()
                        .absolute()
                        .w_full()
                        .top(px(height + 6.))
                        .flex()
                        .justify_center()
                        .child(text(tag, 11., p.muted).whitespace_nowrap().flex_shrink_0()),
                );
            }
            track = track.child(place);
        }
        form.stack().child(legend).child(
            row()
                .mt(px(6.))
                .mb(px(25.))
                .pr(px(24.))
                .child(axis)
                .child(track),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::axis_bounds;
    #[::core::prelude::v1::test]
    fn missing_and_non_finite_values_leave_gaps() {
        let s = super::Series::values(
            "Test",
            0,
            [None, Some(0.), Some(f64::NAN), Some(f64::INFINITY)],
        );
        assert_eq!(s.values, [None, Some(0.), None, None]);
    }

    #[::core::prelude::v1::test]
    fn single_sided_ticks_cover_the_domain_without_cutting_off_the_peak() {
        assert_eq!(axis_bounds(0., 109., false), (0., 120.));
        assert_eq!(axis_bounds(-109., 0., false), (-120., 0.));
        for peak in [f64::MIN_POSITIVE, 0.000337, 3., 78., 0.15, 32445., f64::MAX] {
            let (_, upper) = axis_bounds(0., peak, false);
            assert!(upper.is_finite() && upper >= peak && upper <= peak * 1.6);
        }
    }
    #[::core::prelude::v1::test]
    fn first_place_is_at_the_top_and_ticks_are_whole_ranks() {
        for worst in [1., 2., 45., 1000.] {
            let (bottom, top) = axis_bounds(0., worst, true);
            assert_eq!(top, 1.);
            assert!(bottom >= worst && bottom > top);
            assert_eq!((bottom - top) % 4., 0.);
        }
        assert_eq!(axis_bounds(0., 0., false), (0., 1.));
        assert_eq!(axis_bounds(-0.2, 0.45, false), (-0.2, 0.45));
    }
}
