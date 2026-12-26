//! Read-only document matches with an optional one-shot scroll request.
//! The host owns the query, byte ranges, active result and page navigation.
use crate::{
    Palette,
    components::tint,
    gpui::{prelude::*, *},
};
use std::{cell::Cell, ops::Range, rc::Rc};

/// Retain one per scrolling document. A request is consumed after the next
/// layout that can measure the active match. Ordinary repaints never scroll.
#[derive(Clone, Default)]
pub struct MatchReveal(Rc<Cell<bool>>);
impl MatchReveal {
    pub fn request(&self) {
        self.0.set(true)
    }
    pub fn cancel(&self) {
        self.0.set(false)
    }
    pub fn pending(&self) -> bool {
        self.0.get()
    }
}

/// A wrapping text block. Indices refer to the caller's original order and
/// ranges use UTF-8 byte offsets. Invalid or empty ranges are ignored.
pub struct HighlightedText {
    value: SharedString,
    spans: Vec<(Range<usize>, bool)>,
    active: Option<usize>,
    reveal: Option<(MatchReveal, ScrollHandle, f32)>,
}

impl HighlightedText {
    pub fn new(
        value: impl Into<SharedString>,
        ranges: impl IntoIterator<Item = Range<usize>>,
        active: Option<usize>,
    ) -> Self {
        let value = value.into();
        let mut selected = None;
        let mut other = vec![];
        for (i, range) in ranges.into_iter().enumerate() {
            if range.is_empty() || value.get(range.clone()).is_none() {
                continue;
            }
            if Some(i) == active {
                selected = Some(range);
            } else {
                other.push(range);
            }
        }
        other.sort_unstable_by_key(|r| r.start);
        let mut merged: Vec<Range<usize>> = Vec::new();
        for r in other {
            if let Some(last) = merged.last_mut()
                && last.end >= r.start
            {
                last.end = last.end.max(r.end);
            } else {
                merged.push(r)
            }
        }
        let mut spans = Vec::new();
        for r in merged {
            if let Some(hit) = &selected
                && r.start < hit.end
                && hit.start < r.end
            {
                if r.start < hit.start {
                    spans.push((r.start..hit.start, false));
                }
                if r.end > hit.end {
                    spans.push((hit.end..r.end, false));
                }
            } else {
                spans.push((r, false));
            }
        }
        let active = selected.as_ref().map(|r| r.start);
        if let Some(hit) = selected {
            let i = spans.partition_point(|(r, _)| r.start < hit.start);
            spans.insert(i, (hit, true));
        }
        Self {
            value,
            spans,
            active,
            reveal: None,
        }
    }

    /// Reveal the start of the active range with a top inset in logical pixels.
    /// Use the enclosing pane's own vertical scroll handle. Cancel its glide
    /// before requesting a jump. Invalid active ranges leave the offset alone.
    pub fn reveal(mut self, request: &MatchReveal, scroll: &ScrollHandle, inset: f32) -> Self {
        let inset = if inset.is_finite() { inset.max(0.) } else { 0. };
        self.reveal = Some((request.clone(), scroll.clone(), inset));
        self
    }

    /// Inherits text size, family, foreground and line height from the returned div.
    pub fn build(self, p: Palette) -> Div {
        let highlights = self
            .spans
            .into_iter()
            .map(|(range, active)| {
                let style = HighlightStyle {
                    background_color: Some(
                        tint(
                            if active { p.blue } else { p.amber },
                            if active { 66 } else { 45 },
                        )
                        .into(),
                    ),
                    font_weight: active.then_some(FontWeight::SEMIBOLD),
                    ..Default::default()
                };
                (range, style)
            })
            .collect::<Vec<_>>();
        let text = StyledText::new(self.value).with_highlights(highlights);
        let layout = text.layout().clone();
        let block = div()
            .w_full()
            .flex_shrink_0()
            .whitespace_normal()
            .child(text);
        let Some((request, scroll, inset)) = self.reveal else {
            return block;
        };
        block.on_children_prepainted(move |_, window, _| {
            if !request.pending() {
                return;
            }
            let Some(index) = self.active else {
                request.cancel();
                return;
            };
            let Some(pos) = layout.position_for_index(index) else {
                return;
            };
            request.cancel();
            let bounds = scroll.bounds();
            let pad = px(inset).min(bounds.size.height / 2.);
            let y = (pos.y - bounds.origin.y - scroll.offset().y - pad)
                .clamp(px(0.), scroll.max_offset().y);
            if (scroll.offset().y + y).abs() > px(0.5) {
                scroll.set_offset(point(scroll.offset().x, -y));
                window.refresh();
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{HighlightedText, MatchReveal};

    #[test]
    fn overlaps_preserve_the_active_range_and_unicode_boundaries() {
        let text = HighlightedText::new(
            "a中文bc",
            [4..9, 0..5, 0..7, 1..7, 3..6, 0..99, 7..7],
            Some(3),
        );
        assert_eq!(text.active, Some(1));
        assert_eq!(text.spans, [(0..1, false), (1..7, true), (7..9, false)]);
        let invalid = HighlightedText::new("é中", [2..5, 1..2, 0..2], Some(1));
        assert_eq!(invalid.spans, [(0..5, false)]);
        assert!(invalid.active.is_none());
    }

    #[test]
    fn invalid_input_does_not_retarget_the_active_index() {
        let text = HighlightedText::new("hello", [0..11, 1..4, 2..3], Some(2));
        assert_eq!(text.spans, [(1..2, false), (2..3, true), (3..4, false)]);
        let reveal = MatchReveal::default();
        reveal.request();
        reveal.clone().cancel();
        assert!(!reveal.pending());
    }
}
