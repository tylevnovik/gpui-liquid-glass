//! Desktop selection controls. One Boolean per checkbox, one choice per group.
use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CheckState {
    #[default]
    Off,
    On,
    Mixed,
}
impl From<bool> for CheckState {
    fn from(value: bool) -> Self {
        if value { Self::On } else { Self::Off }
    }
}
impl CheckState {
    /// An empty set is unchecked. Selecting a mixed parent selects all children.
    pub fn aggregate(items: impl IntoIterator<Item = bool>) -> Self {
        let mut iter = items.into_iter();
        let Some(first) = iter.next() else {
            return Self::Off;
        };
        if iter.all(|v| v == first) {
            first.into()
        } else {
            Self::Mixed
        }
    }
    fn toggled(self) -> Toggled {
        match self {
            Self::Off => Toggled::False,
            Self::On => Toggled::True,
            Self::Mixed => Toggled::Mixed,
        }
    }
}
fn mark(
    id: ElementId,
    state: CheckState,
    radio: bool,
    p: Palette,
    w: &mut Window,
    cx: &mut App,
) -> Div {
    let spring = w.use_keyed_state(id, cx, |_, _| Slide::default());
    let t = spring.update(cx, |s, cx| s.pressure(state != CheckState::Off, w, cx));
    let alpha = t.clamp(0., 1.);
    let bg = p.action_fill();
    let size = 18. + (t - alpha) * 5.;
    row().w(px(21.)).h(px(23.)).justify_center().child(
        row()
            .justify_center()
            .size(px(size))
            .rounded(if radio { px(14.) } else { p.radius(4., 5.5) })
            .border_1()
            .border_color(if alpha < 0.25 { p.shade(104) } else { bg })
            .bg(p.control().blend(Rgba { a: alpha, ..bg }))
            .when(alpha > 0., |d| {
                d.child(row().opacity(alpha).when_else(
                    radio,
                    |d| {
                        d.child(
                            div()
                                .size(px((8.6 * t).max(1.)))
                                .rounded_full()
                                .bg(rgb(p.on_accent())),
                        )
                    },
                    |d| {
                        d.child(icon(
                            if state == CheckState::Mixed {
                                Symbol::Minus
                            } else {
                                Symbol::Check
                            },
                            (14.7 * t).max(1.),
                            p.on_accent(),
                        ))
                    },
                ))
            }),
    )
}

#[derive(gpui::IntoElement)]
pub struct Checkbox {
    id: ElementId,
    title: SharedString,
    value: CheckState,
    disabled: bool,
    change: Handler<bool>,
}
impl Checkbox {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        value: impl Into<CheckState>,
        change: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            value: value.into(),
            disabled: false,
            change: Rc::new(change),
        }
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}
impl RenderOnce for Checkbox {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::get(cx);
        let Self {
            id,
            title,
            value,
            disabled,
            change,
        } = self;
        let mark = mark(id.clone(), value, false, p, w, cx);
        let base = if disabled {
            row().id(id).opacity(0.45)
        } else {
            tap(id)
                .with_feedback(p.row_feedback())
                .on_click(move |_, w, cx| change(&(value != CheckState::On), w, cx))
        };
        base.relative()
            .min_h(px(34.))
            .px(px(6.))
            .rounded(px(9.))
            .gap(px(8.))
            .role(Role::CheckBox)
            .aria_label(title.clone())
            .aria_toggled(value.toggled())
            .child(mark)
            .child(text(title, 14., p.ink))
            .a11y_disabled(disabled)
    }
}

/// Radio buttons share one tab stop. Arrow keys move and select a choice.
/// Use fixed indices for a stable set of alternatives.
#[derive(gpui::IntoElement)]
pub struct RadioGroup {
    id: &'static str,
    title: SharedString,
    labels: Vec<SharedString>,
    selection: Option<usize>,
    horizontal: bool,
    disabled: Vec<usize>,
    change: Handler<usize>,
}
impl RadioGroup {
    pub fn new(
        id: &'static str,
        title: impl Into<SharedString>,
        labels: impl IntoIterator<Item = impl Into<SharedString>>,
        selection: Option<usize>,
        change: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            title: title.into(),
            labels: labels.into_iter().map(Into::into).collect(),
            selection,
            horizontal: false,
            disabled: vec![],
            change: Rc::new(change),
        }
    }
    pub fn horizontal(mut self) -> Self {
        self.horizontal = true;
        self
    }
    pub fn disable(mut self, index: usize) -> Self {
        self.disabled.push(index);
        self
    }
}
fn step(available: &[usize], current: usize, key: &str) -> Option<usize> {
    let i = available.iter().position(|&a| a == current)?;
    match key {
        "left" | "up" => available.get(i.checked_sub(1).unwrap_or(available.len() - 1)),
        "right" | "down" => available.get((i + 1) % available.len()),
        "home" => available.first(),
        "end" => available.last(),
        _ => None,
    }
    .copied()
}
impl RenderOnce for RadioGroup {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::get(cx);
        let Self {
            id,
            title,
            labels,
            selection,
            horizontal,
            disabled,
            change,
        } = self;
        let enabled = Rc::new(
            (0..labels.len())
                .filter(|i| !disabled.contains(i))
                .collect::<Vec<_>>(),
        );
        let stop = selection
            .filter(|i| enabled.contains(i))
            .or_else(|| enabled.first().copied());
        let focus = w.use_keyed_state(id, cx, |_, _| Vec::<FocusHandle>::new());
        let handles = focus.update(cx, |v, cx| {
            v.resize_with(labels.len(), || cx.focus_handle());
            for (i, h) in v.iter_mut().enumerate() {
                *h = h.clone().tab_stop(Some(i) == stop);
            }
            Rc::new(v.clone())
        });
        let base = if horizontal {
            row().flex_wrap().gap(px(10.))
        } else {
            col()
        };
        let mut base = base;
        for (i, label) in labels.into_iter().enumerate() {
            let selected = Some(i) == selection;
            let off = disabled.contains(&i);
            let key = ElementId::from((id, i));
            let bulb = mark(key.clone(), selected.into(), true, p, w, cx);
            let click = change.clone();
            let keys = change.clone();
            let rows = handles.clone();
            let enabled = enabled.clone();
            let button = row()
                .relative()
                .min_h(px(35.))
                .px(px(6.))
                .rounded(px(9.))
                .gap(px(8.))
                .id(key)
                .role(Role::RadioButton)
                .aria_label(label.clone())
                .aria_toggled(CheckState::from(selected).toggled())
                .when_else(
                    off,
                    |d| d.opacity(0.45),
                    |d| {
                        d.cursor_pointer()
                            .track_focus(&handles[i])
                            .focus_visible(move |s| s.shadow(focus_ring(p.blue)))
                            .with_feedback(p.row_feedback())
                            .on_click(move |_, w, cx| {
                                if !selected {
                                    click(&i, w, cx)
                                }
                            })
                            .on_key_down(move |e, w, cx| {
                                if let Some(n) = step(&enabled, i, &e.keystroke.key) {
                                    rows[n].focus(w, cx);
                                    if Some(n) != selection {
                                        keys(&n, w, cx);
                                    }
                                    w.prevent_default();
                                    cx.stop_propagation();
                                }
                            })
                    },
                )
                .child(bulb)
                .child(text(label, 14., p.ink))
                .a11y_disabled(off);
            base = base.child(button);
        }
        targets(id, base)
            .id(id)
            .role(Role::RadioGroup)
            .aria_label(title)
    }
}

#[cfg(test)]
mod tests {
    use super::{CheckState, step};
    #[test]
    fn mixed_and_empty_selection() {
        assert_eq!(CheckState::aggregate([]), CheckState::Off);
        assert_eq!(CheckState::aggregate([true, true]), CheckState::On);
        assert_eq!(
            CheckState::aggregate([false, true, true]),
            CheckState::Mixed
        );
    }
    #[test]
    fn skips_disabled_and_wraps() {
        let available = [1, 3, 5];
        assert_eq!(step(&available, 1, "left"), Some(5));
        assert_eq!(step(&available, 1, "right"), Some(3));
        assert_eq!(step(&[], 2, "home"), None);
    }
}
