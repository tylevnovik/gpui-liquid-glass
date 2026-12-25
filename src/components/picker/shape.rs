//! The list stays at its intrinsic size. Grow a lens around the row under
//! the source button, keeping that row on the same baseline whenever it fits.
use super::{Bounds, Choice, Pixels, Size};
use crate::motion::menu::Frame;

pub(super) const ROW: f32 = 30.;
pub(super) const PAD: f32 = 7.;
pub(super) const GAP: f32 = 6.;
const MARGIN: f32 = 10.;
const MAX_ROWS: usize = 12;

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Plan {
    pub first: usize,
    pub rows: usize,
    /// Vertical distance from the top of the *open* menu to the trigger centre.
    pub pivot: f32,
    pub flip: bool,
}

impl Plan {
    pub fn fit(
        anchor: Bounds<Pixels>,
        height: f32,
        count: usize,
        selected: usize,
        top_inset: f32,
        glass: bool,
    ) -> Self {
        let top = (top_inset + MARGIN).min(f32::from(anchor.top()));
        let bottom = (height - MARGIN).max(f32::from(anchor.bottom()));
        let center = f32::from(anchor.center().y);
        let rows_in = |room: f32| ((room / ROW).floor().max(0.) as usize).min(MAX_ROWS);
        let n = count.clamp(1, MAX_ROWS);
        if !glass {
            let above = f32::from(anchor.top()) - top - GAP;
            let below = bottom - f32::from(anchor.bottom()) - GAP;
            let flip = rows_in(below - 2. * PAD) < n.min(6) && above > below;
            let rows = rows_in((if flip { above } else { below }) - 2. * PAD).clamp(1, n);
            return Self {
                rows,
                first: (selected + 1).saturating_sub(rows),
                pivot: if flip {
                    rows as f32 * ROW + 2. * PAD
                } else {
                    0.
                },
                flip,
            };
        }
        // A toolbar control already sits above the document. Keep its
        // top edge fixed as its grouped list extends down from the icon.
        let rim = PAD + ROW * 0.5;
        if center < top_inset || center - top < rim {
            let rows = rows_in(bottom - f32::from(anchor.top()) - 2. * PAD).clamp(1, n);
            return Self {
                first: selected
                    .min(count.saturating_sub(1))
                    .saturating_add(1)
                    .saturating_sub(rows),
                rows,
                pivot: f32::from(anchor.size.height) * 0.5,
                flip: false,
            };
        }
        let above = rows_in(center - top - rim);
        let below = rows_in(bottom - center - rim);
        let index = selected.min(count.saturating_sub(1));
        let before = above.min(index);
        let after = below.min(count.saturating_sub(index + 1));
        // A selection at the very end of a list may leave just one row at
        // the window edge. In that case keep the selection visible and
        // move the pivot enough to present a usable menu.
        let aligned = before + 1 + after;
        let rows = if aligned < n.min(6) {
            above + below + 1
        } else {
            aligned
        }
        .min(n);
        let slot = before
            .min(rows - 1)
            .clamp(rows.saturating_sub(1 + below), above);
        Self {
            rows,
            first: index.saturating_sub(slot).min(count.saturating_sub(rows)),
            pivot: (rim + slot as f32 * ROW)
                .max(center + rows as f32 * ROW + 2. * PAD - bottom)
                .min(center - top),
            flip: false,
        }
    }

    pub fn height(self) -> f32 {
        self.rows as f32 * ROW + PAD * 2.
    }
}

pub(super) fn text_width(label: &str, hint: &str) -> f32 {
    let name = label
        .chars()
        .map(|c| if c.is_ascii() { 7.7 } else { 13. })
        .sum::<f32>();
    if hint.is_empty() {
        name
    } else {
        name + 10.
            + hint
                .chars()
                .map(|c| if c.is_ascii() { 6. } else { 12. })
                .sum::<f32>()
    }
}

pub(super) fn menu_width<A>(items: &[Choice<A>], min: Pixels, max: Pixels) -> f32 {
    let width = items
        .iter()
        .map(|item| text_width(&item.label, item.hint))
        .fold(0., f32::max);
    (width + 68.)
        .max(min.into())
        .clamp(168., 398.)
        .min(f32::from(max) - 2. * MARGIN)
}

// Compress excess travel in physical UI units, leaving a margin for the rim.
// The slope is continuous both at the button and at the menu's resting size.
fn travel(t: f32, distance: f32, limit: f32) -> f32 {
    let rest = t.clamp(0., 1.) * distance;
    let excess = (t - t.clamp(0., 1.)) * distance;
    rest + limit * excess / (limit + excess.abs())
}

pub(super) fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

pub(super) struct Shape {
    pub width: f32,
    pub height: f32,
    pub list_width: f32,
    pub list_top: f32,
    pub source_top: f32,
    pub caption: f32,
    pub label: f32,
    pub shared_value: bool,
    pub detail: f32,
    pub scrollbar: f32,
    pub refocus: f32,
    names: f32,
    settled: f32,
}

impl Shape {
    pub fn new(button: Size<Pixels>, width: f32, plan: Plan, f: Frame) -> Self {
        let w = f32::from(button.width);
        let h = f32::from(button.height);
        let delta = plan.height() - h;
        let growth = travel(f.height, delta, if f.height < 0. { 1.8 } else { 10. });
        let drawn = w + travel(f.width, width - w, if f.width < 0. { 2.2 } else { 10. });
        // In solid mode the menu is next to the source, so its pivot lies
        // at either extreme. In glass mode it goes through the button.
        let pivot = plan.pivot.clamp(0.5 * h, plan.height() - 0.5 * h);
        let up = growth * (pivot - 0.5 * h) / delta.max(1.);
        let settled = smooth((h + growth - plan.height() + 6.) / 6.);
        Self {
            width: drawn,
            height: h + growth,
            list_width: drawn.min(width) - 2. * PAD,
            list_top: up + 0.5 * h - pivot + PAD,
            source_top: up,
            caption: 1. - smooth(f.width / 0.29),
            label: smooth((f.width - 0.16) / 0.82),
            shared_value: false,
            // Keep both columns at native size. Only wait for the final
            // rim width before showing the checkmark and handing off focus.
            names: smooth((f.width - 0.41) / 0.53) * smooth((f.height - 0.28) / 0.5),
            detail: smooth((drawn - width + 16.) / 16.) * smooth((f.height - 0.46) / 0.41),
            settled,
            scrollbar: settled * smooth((f.depth - 0.85) / 0.15),
            refocus: 0.,
        }
    }

    // Only the original baseline can share a label with the button. Scrolling
    // or an edge constraint can put the current row far away from it.
    pub fn aligned(&self, row: f32, button_height: f32) -> bool {
        (self.list_top + row + ROW * 0.5 - self.source_top - button_height * 0.5).abs() < 1.
    }

    // A new choice changes the button's contents, not the lens pivot.
    // Keep both columns at their resting width as the rim clips the list.
    // The lagging depth spring brings the new caption into focus in place.
    pub fn confirm(&mut self, width: f32, f: Frame) {
        self.list_width = width - 2. * PAD;
        // Keep the original rim mask too, so a fast-moving edge never
        // bisects a still-legible row at the top or bottom of a long list.
        self.names = smooth((f.height - 0.58) / 0.42);
        self.detail = 1.;
        self.scrollbar *= self.names;
        self.caption = 1. - smooth((f.depth.max(f.height) - 0.015) / 0.36);
        self.refocus = 1. - self.caption;
    }

    pub fn row_alpha(&self, top: f32) -> f32 {
        let y = self.list_top + top;
        let margin = y.min(self.height - y - ROW);
        self.names * self.settled.max(smooth((margin + 6.) / (PAD + 6.)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::{point, px, size};

    fn anchor(y: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(790.), px(y)), size(px(97.), px(31.)))
    }

    #[test]
    fn near_either_edge_show_a_usable_list_containing_the_selection() {
        for height in [530., 650., 745., 1000.] {
            for y in (81..height as usize - 44).step_by(11) {
                for n in [2, 5, 11, 12, 80] {
                    for i in [0, n / 2, n - 1] {
                        let a = anchor(y as f32);
                        let plan = Plan::fit(a, height, n, i, 56., true);
                        let top = f32::from(a.center().y) - plan.pivot;
                        assert!(top >= 56. + MARGIN);
                        assert!(top + plan.height() <= height - MARGIN);
                        assert!((n.min(6)..=n.min(12)).contains(&plan.rows));
                        assert!(plan.first <= i && i < plan.first + plan.rows);
                        assert!(plan.first + plan.rows <= n);
                    }
                }
            }
        }
        assert!(!Plan::fit(anchor(320.), 650., 11, 10, 56., false).flip);
        assert!(Plan::fit(anchor(467.), 650., 11, 10, 56., false).flip);
    }

    #[test]
    fn client_area_has_no_implicit_title_bar_and_toolbar_reveals_last_item() {
        let near_top = anchor(48.);
        let ordinary = Plan::fit(near_top, 540., 24, 12, 0., true);
        let toolbar = Plan::fit(near_top, 540., 24, 23, 70., true);
        assert!(ordinary.pivot > toolbar.pivot);
        assert_eq!(toolbar.first + toolbar.rows, 24);
        for y in [0., 1., 10., 14., 64., 435., 460., 468., 469.] {
            let source = anchor(y);
            for selected in [0, 10, 56] {
                let plan = Plan::fit(source, 500., 57, selected, 0., true);
                let top = f32::from(source.center().y) - plan.pivot;
                assert!(top >= 0. && top + plan.height() <= 500.);
                assert!(plan.first <= selected && plan.first + plan.rows > selected);
            }
        }
    }

    #[test]
    fn shared_baseline_and_a_bounded_rim_during_growth_and_recoil() {
        let button = anchor(320.);
        for current in [0, 5, 10] {
            let plan = Plan::fit(button, 650., 11, current, 56., true);
            for step in -12..=114 {
                let t = step as f32 / 100.;
                let f = Frame {
                    width: t,
                    height: t,
                    ..Default::default()
                };
                let s = Shape::new(button.size, 242., plan, f);
                let y = (current - plan.first) as f32 * ROW;
                let center = s.list_top + y + ROW * 0.5 - s.source_top;
                assert!((center - 15.5).abs() < 0.001);
                assert!((94. ..=252.).contains(&s.width));
                assert!((29. ..=plan.height() + 10.).contains(&s.height));
                if s.row_alpha(y) > 0. {
                    assert!(s.list_width <= s.width - 2. * PAD && s.caption == 0.);
                }
                if s.detail > 0. {
                    assert!(s.width > 226.);
                }
                if step == 0 {
                    assert_eq!(
                        (s.width, s.height, s.source_top, s.row_alpha(y)),
                        (97., 31., 0., 0.)
                    );
                } else if step == 100 {
                    assert_eq!((s.width, s.height, s.list_top), (242., plan.height(), PAD));
                    for row in 0..plan.rows {
                        assert_eq!(s.row_alpha(row as f32 * ROW), 1.);
                    }
                }
            }
        }
    }

    #[test]
    fn confirmation_dissolves_the_whole_list_then_focuses_the_button_in_place() {
        let button = anchor(320.);
        let plan = Plan::fit(button, 650., 11, 5, 56., true);
        let slot = 5 - plan.first;
        for step in -4..=108 {
            let t = step as f32 / 100.;
            let f = Frame {
                width: t,
                height: t,
                depth: t.clamp(0., 1.),
                ..Default::default()
            };
            let mut s = Shape::new(button.size, 248., plan, f);
            let lens = (s.width, s.height, s.source_top);
            s.confirm(248., f);
            assert_eq!(lens, (s.width, s.height, s.source_top));
            assert_eq!(s.list_width, 248. - 2. * PAD);
            let center = s.row_alpha(slot as f32 * ROW);
            for i in 0..plan.rows {
                let y = i as f32 * ROW;
                assert_eq!(s.aligned(y, 31.), i == slot);
                let top = s.list_top + y;
                if top >= PAD && top + ROW <= s.height - PAD {
                    assert_eq!(s.row_alpha(y), center);
                } else if top < -6. || top + ROW > s.height + 6. {
                    assert_eq!(s.row_alpha(y), 0.);
                }
            }
            assert_eq!(center * s.caption, 0.);
            if step >= 100 {
                assert_eq!((s.row_alpha(0.), s.caption), (1., 0.));
            } else if step <= 0 {
                assert_eq!((s.row_alpha(0.), s.caption, s.refocus), (0., 1., 0.));
            } else if step == 20 {
                assert!(s.caption > 0. && s.caption < 1. && s.refocus > 0.);
            }
        }
    }

    #[test]
    fn solid_menus_reveal_both_endpoints_when_flipped_or_below() {
        for y in [320., 467.] {
            let a = anchor(y);
            let plan = Plan::fit(a, 650., 11, 10, 56., false);
            let f = Frame {
                width: 1.,
                height: 1.,
                depth: 1.,
                ..Default::default()
            };
            let s = Shape::new(a.size, 242., plan, f);
            assert_eq!(s.list_top, PAD);
            assert_eq!(s.row_alpha(0.), 1.);
            assert_eq!(s.row_alpha((plan.rows - 1) as f32 * ROW), 1.);
        }
    }
}
