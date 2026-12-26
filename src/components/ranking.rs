//! Compact, actionable horizontal bars for non-negative counts.
//! The caller owns ordering, filtering, and the destination of each row.
use super::{ControlStyle, Palette, bold, col, tap, text, tint};
use gpui_kit::{component::tooltip::Tooltip, prelude::*, *};
use std::rc::Rc;

/// One observation. Use a permanent key even when two captions are identical.
pub struct RankedItem<T> {
    key: SharedString,
    label: SharedString,
    count: u64,
    action: T,
}

impl<T> RankedItem<T> {
    pub fn new(
        key: impl Into<SharedString>,
        label: impl Into<SharedString>,
        count: u64,
        action: T,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            count,
            action,
        }
    }
}

fn fraction(count: u64, peak: u64) -> f32 {
    if peak == 0 {
        0.
    } else {
        (count as f64 / peak as f64) as f32
    }
}

fn grouped(value: u64) -> String {
    let digits = value.to_string();
    let mut output = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i != 0 && (digits.len() - i).is_multiple_of(3) {
            output.push(',');
        }
        output.push(c);
    }
    output
}

/// Render an ordered summary on a document surface. Keeps the supplied order
/// and uses the largest count as the common scale. Tab to a row and activate
/// it with Enter or Space. Clicks select the value, never the display index.
///
/// Provide enough vertical space for the rows (32 px each plus 4 px gaps).
/// This is intended for a short summary, not a scrolling data grid.
pub fn ranked_bars<T: 'static>(
    id: &'static str,
    p: Palette,
    color: u32,
    items: impl IntoIterator<Item = RankedItem<T>>,
    select: impl Fn(&T, &mut Window, &mut App) + 'static,
) -> Div {
    let items: Vec<_> = items.into_iter().collect();
    let peak = items.iter().map(|item| item.count).max().unwrap_or(0);
    // All bars get the same physical width, even across a digit boundary.
    let value_width = px((grouped(peak).len() as f32 * 8. + 4.).max(24.));
    let rank_width = px((items.len().to_string().len() as f32 * 8.).max(17.));
    let select = Rc::new(select);
    let group = col().w_full().gap(px(4.)).flex_shrink_0();
    #[cfg(feature = "capture")]
    let group =
        group.on_children_prepainted(move |bounds, _, cx| crate::capture::record(id, &bounds, cx));
    group.children(items.into_iter().enumerate().map(|(i, item)| {
        let value = grouped(item.count);
        let accessible = format!("{} · {}", item.label, value);
        let select = select.clone();
        tap((ElementId::from(id), item.key))
            .w_full()
            .h(px(32.))
            .flex_shrink_0()
            .gap(px(8.))
            .rounded(px(7.))
            .aria_label(accessible.clone())
            .focus_visible(move |s| s.bg(rgb(p.sheet)).shadow(super::focus_ring(p.blue)))
            .relative()
            .with_feedback(p.row_feedback())
            .child(
                text(format!("{:02}", i + 1), 11.5, p.muted)
                    .w(rank_width)
                    .flex_shrink_0(),
            )
            .child(
                col()
                    .flex_1()
                    .min_w_0()
                    .gap(px(5.))
                    .child(text(item.label, 13., p.ink).line_height(px(18.)).truncate())
                    .child(
                        div()
                            .h(px(4.))
                            .w_full()
                            .rounded_full()
                            .bg(tint(color, 28))
                            .when(item.count > 0, |d| {
                                d.child(
                                    div()
                                        .h_full()
                                        .rounded_full()
                                        .bg(rgb(color))
                                        .w(relative(fraction(item.count, peak))),
                                )
                            }),
                    ),
            )
            .child(
                bold(value, 13., p.ink)
                    .text_right()
                    .w(value_width)
                    .flex_shrink_0(),
            )
            .tooltip(move |w, cx| Tooltip::new(accessible.clone()).build(w, cx))
            .on_click(move |_, w, cx| select(&item.action, w, cx))
    }))
}

#[cfg(test)]
mod tests {
    use super::{fraction, grouped};
    #[test]
    fn scale_has_a_zero_baseline_and_no_minimum_mark() {
        assert_eq!(fraction(0, 0), 0.);
        assert_eq!(fraction(0, 99), 0.);
        assert_eq!(fraction(1, 4), 0.25);
        assert_eq!(fraction(u64::MAX, u64::MAX), 1.);
        assert!(fraction(1, u64::MAX) > 0.);
    }
    #[test]
    fn numeric_labels_keep_the_exact_count() {
        assert_eq!(grouped(0), "0");
        assert_eq!(grouped(999), "999");
        assert_eq!(grouped(1000), "1,000");
        assert_eq!(grouped(u64::MAX), "18,446,744,073,709,551,615");
    }
}
