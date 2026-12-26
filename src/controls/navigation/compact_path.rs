//! A single-line path with a prefix menu. Hosts supply labels and typed
//! destinations, so no filesystem or URL parsing is needed here.
use super::*;
use gpui::component::tooltip::Tooltip;

const SEPARATOR: f32 = 17.;
const TRIGGER: f32 = 30.;

/// Keep the current destination readable and expose every hidden ancestor
/// in source order. Use [path_control] if the row may wrap instead.
pub struct CompactPath<T> {
    id: &'static str,
    parts: Vec<(SharedString, T)>,
    more: SharedString,
    scroll: Option<ScrollHandle>,
}

impl<T: Clone + 'static> CompactPath<T> {
    pub fn new(id: &'static str, parts: impl IntoIterator<Item = (SharedString, T)>) -> Self {
        Self {
            id,
            parts: parts.into_iter().collect(),
            more: "Earlier destinations".into(),
            scroll: None,
        }
    }

    /// Accessible name and tooltip for the ellipsis.
    pub fn more_label(mut self, label: impl Into<SharedString>) -> Self {
        self.more = label.into();
        self
    }

    pub fn track_scroll(mut self, scroll: &ScrollHandle) -> Self {
        self.scroll = Some(scroll.clone());
        self
    }

    /// Supply the width available for the whole group, at least 30 logical
    /// pixels for the menu. Ancestor slots are capped; tooltips retain full names.
    pub fn build(
        self,
        p: Palette,
        width: f32,
        open: impl Fn(&T, &mut Window, &mut App) + 'static,
    ) -> Div {
        let open = Rc::new(open);
        let widths: Vec<f32> = self.parts.iter().map(|(name, _)| slot(name)).collect();
        let first = visible_start(&widths, width);
        let mut path = row().min_w_0().max_w(px(width.max(TRIGGER))).h(px(32.));
        let separator = || {
            row()
                .justify_center()
                .w(px(SEPARATOR))
                .flex_shrink_0()
                .child(icon(Symbol::ChevronRight, 13., p.muted))
        };
        if first > 0 {
            let choices = self.parts[..first]
                .iter()
                .map(|(label, item)| Choice::command(label.to_string(), item.clone()))
                .collect();
            let run = open.clone();
            let mut menu = action_menu(
                format!("{}-ancestors", self.id),
                self.more.to_string(),
                choices,
                move |item, w, cx| run(item, w, cx),
            )
            .command_icon(Symbol::Ellipsis);
            if let Some(scroll) = self.scroll {
                menu = menu.track_scroll(&scroll);
            }
            path = path
                .child(menu)
                .when(width >= TRIGGER + SEPARATOR, |d| d.child(separator()));
        }
        for (index, (name, item)) in self.parts.into_iter().enumerate().skip(first) {
            if index + 1 == widths.len() {
                let label = name.clone();
                path = path.child(
                    bold(name, 13.5, p.ink)
                        .truncate()
                        .px(px(4.))
                        .id((self.id, index))
                        .tooltip(move |w, cx| Tooltip::new(label.clone()).build(w, cx)),
                );
            } else {
                let run = open.clone();
                let label = name.clone();
                path = path
                    .child(
                        tap((self.id, index))
                            .relative()
                            .aria_label(name.clone())
                            .px(px(6.))
                            .h(px(TRIGGER))
                            .max_w(px(widths[index]))
                            .flex_shrink_0()
                            .rounded_full()
                            .with_feedback(p.feedback())
                            .child(text(name, 13.5, p.ink).truncate())
                            .tooltip(move |w, cx| Tooltip::new(label.clone()).build(w, cx))
                            .on_click(move |_, w, cx| run(&item, w, cx)),
                    )
                    .child(separator());
            }
        }
        targets(self.id, path)
    }
}

// Conservative slot budgets keep the layout stable before the first paint.
// The actual text is shaped by GPUI and truncated within this same budget.
fn slot(name: &str) -> f32 {
    let content = name
        .chars()
        .take(24)
        .map(|c| match c {
            'i' | 'l' | '.' | '/' | ' ' => 5.,
            'A'..='Z' | 'm' | 'w' => 11.,
            c if c.is_ascii() => 8.,
            _ => 15.,
        })
        .sum::<f32>();
    (14. + content).clamp(30., 160.)
}

fn visible_start(widths: &[f32], width: f32) -> usize {
    let Some((&current, ancestors)) = widths.split_last() else {
        return 0;
    };
    let mut left = width.max(0.) - current;
    for (index, slot) in ancestors.iter().enumerate().rev() {
        let reserve = if index == 0 { 0. } else { TRIGGER + SEPARATOR };
        if left < slot + SEPARATOR + reserve {
            return index + 1;
        }
        left -= slot + SEPARATOR;
    }
    0
}

#[cfg(test)]
mod tests {
    use super::{CompactPath, slot, visible_start};

    #[test]
    fn only_ancestors_can_overflow() {
        assert_eq!(visible_start(&[], 50.), 0);
        assert_eq!(visible_start(&[160.], 34.), 0);
        let slots = [70., 52., 61., 55.];
        assert_eq!(visible_start(&slots, 20.), 3);
        assert_eq!(visible_start(&slots, 179.), 3);
        assert_eq!(visible_start(&slots, 180.), 2);
        assert_eq!(visible_start(&slots, 249.), 1);
        assert_eq!(visible_start(&slots, 289.), 0);
    }

    #[test]
    fn repeated_and_long_labels_keep_their_own_destination() {
        let path = CompactPath::new(
            "library",
            [
                ("文档".into(), 10),
                ("文档".into(), 20),
                ("文".repeat(200).into(), 30),
            ],
        );
        let widths = path
            .parts
            .iter()
            .map(|(label, _)| slot(label))
            .collect::<Vec<_>>();
        assert_eq!(widths, [44., 44., 160.]);
        let first = visible_start(&widths, 175.);
        assert_eq!(
            path.parts[..first]
                .iter()
                .map(|part| part.1)
                .collect::<Vec<_>>(),
            [10, 20]
        );
        assert_eq!(path.parts[first].1, 30);
    }
}
