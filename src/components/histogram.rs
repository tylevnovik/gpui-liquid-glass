//! Compact count histograms with typed actions and caller-defined intervals.
//! Values stay in the supplied order. The application owns binning and selection.
use crate::{
    ControlStyle, Palette,
    components::{bold, focus_ring, row, tap, text, tint},
    gpui::{component::tooltip::Tooltip, prelude::*, *},
};
use std::rc::Rc;

/// A stable key, a short caption and a payload independent of the display order.
/// Use `Some(0)` for a measured empty interval and `None` for missing data.
pub struct HistogramBin<T> {
    key: SharedString,
    caption: SharedString,
    value: Option<u64>,
    color: u32,
    action: T,
    description: Option<SharedString>,
    selected: bool,
}

impl<T> HistogramBin<T> {
    pub fn new(
        key: impl Into<SharedString>,
        caption: impl Into<SharedString>,
        value: Option<u64>,
        color: u32,
        action: T,
    ) -> Self {
        Self {
            key: key.into(),
            caption: caption.into(),
            value,
            color,
            action,
            description: None,
            selected: false,
        }
    }

    /// A complete, localized label for the tooltip and accessibility tree.
    pub fn description(mut self, label: impl Into<SharedString>) -> Self {
        self.description = Some(label.into());
        self
    }

    /// Optional highlight. Missing bins cannot be selected.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected && self.value.is_some();
        self
    }
}

fn height(count: Option<u64>, peak: u64) -> f32 {
    if peak == 0 {
        return 0.;
    }
    (105. * count.unwrap_or(0) as f64 / peak as f64) as f32
}

/// A 153 px high row of equal-width bins with a shared zero baseline.
/// Allow enough horizontal space for each caption. Text truncates in a
/// narrow host, with the full description available on hover. Empty bins
/// remain actionable. Missing bins show a dash and skip keyboard focus.
pub fn histogram<T: 'static>(
    id: &'static str,
    p: Palette,
    bins: impl IntoIterator<Item = HistogramBin<T>>,
    select: impl Fn(&T, &mut Window, &mut App) + 'static,
) -> Div {
    let bins = bins.into_iter().collect::<Vec<_>>();
    let peak = bins.iter().filter_map(|b| b.value).max().unwrap_or(0);
    let select = Rc::new(select);
    let group = row().w_full().flex_shrink_0().gap(px(4.)).items_end();
    #[cfg(feature = "capture")]
    let group = group.on_children_prepainted(move |bounds, _, cx| {
        crate::capture::record(id, &bounds, cx);
    });
    group.children(bins.into_iter().map(move |bin| {
        let key = (ElementId::from(id), bin.key);
        let label = bin.value.map_or_else(|| "—".to_owned(), |v| v.to_string());
        let description = bin
            .description
            .unwrap_or_else(|| format!("{} · {label}", bin.caption).into());
        let color = bin.color;
        let button = if bin.value.is_some() {
            let select = select.clone();
            tap(key)
                .aria_selected(bin.selected)
                .when(bin.selected, |el| el.bg(tint(color, 35)))
                .focus_visible(move |el| el.shadow(focus_ring(p.blue)))
                .with_feedback(p.row_feedback().confined())
                .on_click(move |_, w, cx| select(&bin.action, w, cx))
        } else {
            row().id(key).role(Role::Group).cursor_default()
        };
        button
            .flex_col()
            .relative()
            .rounded(px(8.))
            .justify_end()
            .aria_label(description.clone())
            .flex_1()
            .min_w_0()
            .h(px(153.))
            .gap(px(5.))
            .child(
                bold(
                    label,
                    13.,
                    if bin.value.unwrap_or(0) == 0 {
                        p.faint
                    } else {
                        p.ink
                    },
                )
                .w_full()
                .text_center()
                .line_height(px(16.))
                .truncate(),
            )
            .child(
                div()
                    .w(relative(0.68))
                    .h(px(height(bin.value, peak)))
                    .flex_shrink_0()
                    .rounded_t(px(5.))
                    .bg(rgb(color)),
            )
            .child(
                text(bin.caption, 11.5, p.muted)
                    .w_full()
                    .text_center()
                    .line_height(px(16.))
                    .truncate(),
            )
            .tooltip(move |w, cx| Tooltip::new(description.clone()).build(w, cx))
    }))
}

#[cfg(test)]
mod tests {
    use super::{HistogramBin, height};

    #[test]
    fn scale_keeps_zero_empty_and_accepts_large_counts() {
        assert_eq!(height(None, 7), 0.);
        assert_eq!(height(Some(0), 0), 0.);
        assert_eq!(height(Some(1), 4), 26.25);
        assert_eq!(height(Some(u64::MAX), u64::MAX), 105.);
        assert!(height(Some(1), u64::MAX) > 0.);
    }

    #[test]
    fn only_observed_intervals_can_be_selected() {
        let empty = HistogramBin::new("a", "0–9", Some(0), 0, 10).selected(true);
        let missing = HistogramBin::new("b", "10–19", None, 0, 20).selected(true);
        assert!(empty.selected && !missing.selected);
    }
}
