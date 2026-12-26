//! Tables with a persistent identity column, bounded column groups and detail rows.
//! Resolve sorting and expansion against stable keys in the owning data source.
use crate::components::*;
use gpui_kit::{component::tooltip::Tooltip, prelude::*, *};

pub struct ColumnGroup<'a, T> {
    pub name: String,
    /// Offset among non-identity columns, independent of window width.
    pub start: Option<usize>,
    pub default: bool,
    pub columns: Vec<&'a T>,
}

/// Group columns without dropping any fields. The optional default group picks
/// priority indices first, then shows them in their original source order.
pub fn column_groups<'a, T>(
    columns: &'a [T],
    capacity: usize,
    identity: usize,
    priority: impl IntoIterator<Item = usize>,
    primary_name: &str,
    describe: impl Fn(&[&T]) -> String,
) -> Vec<ColumnGroup<'a, T>> {
    let per = capacity.max(2);
    if columns.len() <= per {
        return vec![ColumnGroup {
            name: String::new(),
            start: None,
            default: true,
            columns: columns.iter().collect(),
        }];
    }
    let id = identity.min(columns.len() - 1);
    let data: Vec<_> = (0..columns.len()).filter(|&i| i != id).collect();
    let stride = per - 1;
    let mut primary = Vec::new();
    for index in priority {
        if index != id && index < columns.len() && !primary.contains(&index) {
            primary.push(index);
            if primary.len() == stride {
                break;
            }
        }
    }
    primary.sort_unstable();
    let mut groups = Vec::new();
    let fields = |chunk: &[usize]| {
        std::iter::once(&columns[id])
            .chain(chunk.iter().map(|&i| &columns[i]))
            .collect::<Vec<_>>()
    };
    for (i, indices) in data.chunks(stride).enumerate() {
        let columns = fields(indices);
        groups.push(ColumnGroup {
            name: describe(&columns[1..]),
            start: Some(i * stride),
            default: indices == primary || (i == 0 && primary.is_empty()),
            columns,
        });
    }
    if !groups.iter().any(|g| g.default) {
        groups.insert(
            0,
            ColumnGroup {
                name: primary_name.to_string(),
                start: None,
                default: true,
                columns: fields(&primary),
            },
        );
    }
    groups
}

/// Preserve the first visible data column across a resize.
pub fn active_group<T>(
    groups: &[ColumnGroup<'_, T>],
    offset: Option<usize>,
    capacity: usize,
) -> usize {
    let stride = capacity.max(2) - 1;
    let start = offset.map(|n| n / stride * stride);
    start
        .and_then(|s| groups.iter().position(|g| g.start == Some(s)))
        .or_else(|| groups.iter().position(|g| g.default))
        .unwrap_or(0)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Direction {
    #[default]
    Unsorted,
    Ascending,
    Descending,
}
impl Direction {
    pub fn toggle(self) -> Self {
        if self == Self::Ascending {
            Self::Descending
        } else {
            Self::Ascending
        }
    }
}

pub struct Header {
    pub name: String,
    pub subtitle: Option<SharedString>,
    pub description: String,
    pub direction: Direction,
}

pub struct DataTable {
    p: Palette,
}
impl DataTable {
    pub fn new(p: Palette) -> Self {
        Self { p }
    }
    pub fn capacity(width: f32) -> usize {
        ((width / 126.) as usize).clamp(4, 9)
    }
    pub fn labels(&self, names: &[&str]) -> Div {
        let mut d = self.header_row();
        for n in names {
            d = d.child(text((*n).to_owned(), 12., self.p.muted).flex_1());
        }
        d
    }
    /// A quiet heading. The first data row supplies the rule beneath it.
    pub fn header_row(&self) -> Div {
        self.tr().border_t_0()
    }

    /// The rule starts a record, so an optional detail belongs to the same
    /// row and the last record needs no trailing line.
    pub fn tr(&self) -> Div {
        row()
            .flex_shrink_0()
            .gap(px(7.))
            .min_h(px(34.))
            .py(px(5.))
            .px(px(8.))
            .w_full()
            .border_t_1()
            .border_color(self.p.shade(15))
    }
    pub fn cell(&self, s: impl Into<SharedString>) -> Div {
        text(s, 12.5, self.p.ink).flex_1()
    }
    pub fn table(&self) -> Div {
        col().w_full().flex_shrink_0()
    }
    pub fn kv(&self, k: impl Into<SharedString>, v: impl Into<SharedString>) -> Div {
        self.tr()
            .child(text(k, 12., self.p.muted).w(px(144.)).flex_shrink_0())
            .child(self.cell(v))
    }

    /// The supplied control owns focus and the sort action. The table adds the
    /// column label, direction, secondary label, tooltip and feedback plane.
    pub fn header(&self, control: Stateful<Div>, spec: Header) -> Stateful<Div> {
        let Header {
            name,
            subtitle,
            description,
            direction,
        } = spec;
        let arrow = match direction {
            Direction::Unsorted => "",
            Direction::Ascending => " ↑",
            Direction::Descending => " ↓",
        };
        let ink = if direction == Direction::Unsorted {
            self.p.muted
        } else {
            self.p.blue
        };
        control
            .flex_1()
            .min_w_0()
            .relative()
            .py(px(4.))
            .rounded(self.p.radius(5., 7.))
            .tooltip(move |w, cx| Tooltip::new(description.clone()).build(w, cx))
            .with_feedback(self.p.row_feedback().confined())
            .child(
                col()
                    .flex_1()
                    .min_w_0()
                    .gap(px(1.))
                    .child(bold(format!("{name}{arrow}"), 12.5, ink).line_clamp(2))
                    .when_some(subtitle, |d, label| {
                        d.child(text(label, 11.5, self.p.muted).line_clamp(2))
                    }),
            )
    }
    /// Secondary information aligned with the label after a disclosure icon.
    pub fn detail(&self, value: impl Into<SharedString>, leading: f32) -> Div {
        text(value, 12.5, self.p.muted)
            .pl(px(8. + leading.max(0.)))
            .pr(px(8.))
            .line_height(px(19.))
    }

    /// Keep the detail immediately under its parent row. Render it lazily.
    pub fn append(
        &self,
        body: Div,
        line: Div,
        expanded: bool,
        detail: impl FnOnce() -> Div,
    ) -> Div {
        body.child(line).when(expanded, |d| {
            d.child(col().w_full().flex_shrink_0().pb(px(10.)).child(detail()))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[::core::prelude::v1::test]
    fn pinned_key_and_deduplicated_default_survive_resize() {
        let keys = ["one", "two", "key", "three", "four"];
        for capacity in 0..=6 {
            let g = column_groups(&keys, capacity, 2, [4, 4, 2, 85], "Main", |_| String::new());
            assert_eq!(g.iter().filter(|v| v.default).count(), 1);
            if capacity < keys.len() {
                assert!(g.iter().all(|v| v.columns[0] == &"key"));
                let values = g
                    .iter()
                    .filter(|v| v.start.is_some())
                    .flat_map(|v| v.columns[1..].iter().copied().copied());
                assert!(values.eq(["one", "two", "three", "four"]));
            }
        }
        let g = column_groups(&keys, 4, 2, [4], "Main", |_| String::new());
        assert_eq!(g.len(), 2);
        assert_eq!(active_group(&g, None, 4), 1);
        assert_eq!(active_group(&g, Some(2), 4), 0);
        assert_eq!(active_group(&g, Some(3), 4), 1);
        assert_eq!(active_group(&g, Some(40), 4), 1);
    }
}
