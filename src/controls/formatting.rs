//! A small text-formatting model for notes, captions and labels. Byte offsets
//! use the same UTF-8 coordinates as GPUI Kit's text selection.
use super::*;
use std::ops::Range;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TextFormat {
    Bold,
    Italic,
    Underline,
    Strike,
    Highlight,
    Clear,
}
impl TextFormat {
    const ALL: [Self; 6] = [
        Self::Bold,
        Self::Italic,
        Self::Underline,
        Self::Strike,
        Self::Highlight,
        Self::Clear,
    ];
    fn glyph(self) -> Symbol {
        match self {
            Self::Bold => Symbol::Bold,
            Self::Italic => Symbol::Italic,
            Self::Underline => Symbol::Underline,
            Self::Strike => Symbol::Strikethrough,
            Self::Highlight => Symbol::Highlighter,
            Self::Clear => Symbol::RemoveFormatting,
        }
    }
    fn mask(self) -> u8 {
        1 << (self as u8)
    }
    fn present(self, value: u8) -> bool {
        value & self.mask() != 0
    }
}

#[derive(Default, Clone)]
pub struct FormattedText {
    text: SharedString,
    // A byte per source byte keeps split, merge, and selection cheap for
    // short text. All bytes of each scalar always carry the same mask.
    formats: Vec<u8>,
}
impl FormattedText {
    pub fn new(text: impl Into<SharedString>) -> Self {
        let text = text.into();
        Self {
            formats: vec![0; text.len()],
            text,
        }
    }
    pub fn value(&self) -> &str {
        &self.text
    }
    fn valid(&self, r: &Range<usize>) -> bool {
        !r.is_empty() && self.text.get(r.clone()).is_some()
    }
    pub fn active(&self, r: Range<usize>, format: TextFormat) -> bool {
        self.valid(&r) && self.formats[r].iter().all(|&v| format.present(v))
    }
    /// Toggle on a nonempty selection. Mixed selections become fully
    /// formatted. Empty, reversed and non-boundary ranges are ignored.
    pub fn toggle(&mut self, r: Range<usize>, format: TextFormat) -> bool {
        if !self.valid(&r) {
            return false;
        }
        let remove = self.active(r.clone(), format);
        for v in &mut self.formats[r] {
            if format == TextFormat::Clear {
                *v = 0
            } else if remove {
                *v &= !format.mask()
            } else {
                *v |= format.mask()
            }
        }
        true
    }
    /// Apply an exact editor transaction. The replacement inherits the first
    /// replaced character, or the preceding character at the insertion point.
    pub fn replace(&mut self, range: Range<usize>, insert: &str) -> bool {
        if self.text.get(range.clone()).is_none() {
            return false;
        }
        let at = if range.is_empty() {
            range.start.saturating_sub(1)
        } else {
            range.start
        };
        let inherited = self.formats.get(at).copied().unwrap_or_default();
        let mut text = self.text.to_string();
        text.replace_range(range.clone(), insert);
        self.text = text.into();
        self.formats
            .splice(range, std::iter::repeat_n(inherited, insert.len()));
        true
    }
    /// Convenience for editors that only expose a new value. Infer one
    /// contiguous edit, retaining the common prefix and suffix. For ambiguous
    /// repeated text prefer `replace` with the exact edited range.
    pub fn sync(&mut self, text: &str) {
        if text == self.value() {
            return;
        }
        let old = self.value();
        let prefix = old
            .chars()
            .zip(text.chars())
            .take_while(|(a, b)| a == b)
            .map(|(a, _)| a.len_utf8())
            .sum::<usize>();
        let suffix = old[prefix..]
            .chars()
            .rev()
            .zip(text[prefix..].chars().rev())
            .take_while(|(a, b)| a == b)
            .map(|(a, _)| a.len_utf8())
            .sum::<usize>();
        self.replace(
            prefix..old.len() - suffix,
            &text[prefix..text.len() - suffix],
        );
    }
    fn runs(&self) -> Vec<(Range<usize>, HighlightStyle)> {
        let mut result = vec![];
        let mut start = 0;
        while start < self.text.len() {
            let style = self.formats[start];
            let end = self.formats[start..]
                .iter()
                .position(|&v| v != style)
                .map_or(self.text.len(), |n| start + n);
            if style != 0 {
                result.push((
                    start..end,
                    HighlightStyle {
                        font_weight: TextFormat::Bold.present(style).then_some(FontWeight::BOLD),
                        font_style: TextFormat::Italic
                            .present(style)
                            .then_some(FontStyle::Italic),
                        underline: TextFormat::Underline
                            .present(style)
                            .then_some(UnderlineStyle {
                                thickness: px(1.3),
                                ..Default::default()
                            }),
                        strikethrough: TextFormat::Strike.present(style).then_some(
                            StrikethroughStyle {
                                thickness: px(1.3),
                                color: None,
                            },
                        ),
                        background_color: TextFormat::Highlight
                            .present(style)
                            .then(|| tint(0xffc400, 105).into()),
                        ..Default::default()
                    },
                ));
            }
            start = end;
        }
        result
    }
    pub fn styled(&self) -> StyledText {
        StyledText::new(self.text.clone()).with_highlights(self.runs())
    }
}

/// A compact formatting bar. Pass the current selection and apply the action
/// to that range in the owner. The toolbar never needs clipboard access.
#[derive(gpui::IntoElement)]
pub struct FormattingBar {
    id: &'static str,
    labels: [&'static str; 6],
    enabled: bool,
    selected: [bool; 6],
    run: Handler<TextFormat>,
}
impl FormattingBar {
    pub fn new(
        id: &'static str,
        text: &FormattedText,
        range: Range<usize>,
        run: impl Fn(&TextFormat, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            run: Rc::new(run),
            enabled: text.valid(&range),
            labels: [
                "Bold",
                "Italic",
                "Underline",
                "Strikethrough",
                "Highlight",
                "Clear formatting",
            ],
            selected: TextFormat::ALL.map(|f| text.active(range.clone(), f)),
        }
    }
    pub fn labels(mut self, labels: [&'static str; 6]) -> Self {
        self.labels = labels;
        self
    }
}
impl RenderOnce for FormattingBar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::get(cx);
        let cells = TextFormat::ALL.into_iter().enumerate().map(|(i, action)| {
            let title = self.labels[i];
            let key = (self.id, i);
            let run = self.run.clone();
            let selected = self.selected[i];
            let btn = if self.enabled {
                tap(key)
                    .relative()
                    .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
                    .on_click(move |_, w, cx| run(&action, w, cx))
            } else {
                row().id(key).role(Role::Button).opacity(0.42)
            };
            btn.size(px(34.))
                .rounded_full()
                .when(self.enabled, |d| d.with_feedback(p.feedback()))
                .justify_center()
                .aria_label(title)
                .when(selected, |b| b.aria_selected(true).bg(tint(p.blue, 33)))
                .child(icon(
                    action.glyph(),
                    17.,
                    if selected { p.blue } else { p.ink },
                ))
                .tooltip(move |w, cx| gpui::component::tooltip::Tooltip::new(title).build(w, cx))
                .a11y_disabled(!self.enabled)
        });
        targets(self.id, crate::surfaces::toolbar(p).children(cells))
            .id(self.id)
            .role(Role::Group)
    }
}

#[cfg(test)]
mod tests {
    use super::{FormattedText, TextFormat::*};
    #[test]
    fn formats_split_and_merge_only_on_scalar_boundaries() {
        let mut v = FormattedText::new("風🍃 a");
        assert!(!v.toggle(1..2, Bold));
        assert!(!v.replace(2..5, "x"));
        assert!(!v.toggle(3..3, Bold));
        assert!(v.toggle(0..7, Bold));
        assert!(v.toggle(3..7, Italic));
        assert_eq!(v.runs().len(), 2);
        v.sync("風向🍃 a");
        assert!(v.active(6..10, Italic));
        assert!(v.active(0..10, Bold));
        v.toggle(0..10, Italic);
        assert_eq!(v.runs()[0].0, 0..10);
        v.toggle(0..10, Italic);
        assert!(!v.active(0..10, Italic));
        assert!(v.active(0..10, Bold));
        v.toggle(0..10, Clear);
        assert!(v.runs().is_empty());
        v.sync("");
        assert!(v.value().is_empty());
    }
    #[test]
    fn exact_edit_distinguishes_identical_adjacent_letters() {
        let mut v = FormattedText::new("aaa");
        v.toggle(1..2, Underline);
        v.replace(0..1, "");
        assert!(v.active(0..1, Underline));
        assert!(!v.active(1..2, Underline));
    }
}
