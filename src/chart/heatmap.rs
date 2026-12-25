//! A sparse categorical matrix. A missing pair has no hit target. A pair
//! with an unknown value remains inspectable and uses a neutral fill.
use super::{brief, precise};
use crate::components::*;
use gpui_kit::{component::tooltip::Tooltip, prelude::*, *};
use std::{collections::HashMap, rc::Rc};

#[derive(Clone, Debug)]
pub struct HeatCell {
    pub row: String,
    pub column: String,
    pub value: Option<f64>,
    pub display: String,
}
impl HeatCell {
    pub fn new(row: impl Into<String>, column: impl Into<String>, value: Option<f64>) -> Self {
        let value = value.filter(|v| v.is_finite());
        Self {
            row: row.into(),
            column: column.into(),
            value,
            display: value.map_or_else(|| "—".to_owned(), precise),
        }
    }
    pub fn formatted(mut self, display: impl Into<String>) -> Self {
        self.display = display.into();
        self
    }
}

#[derive(Default)]
struct Matrix<'a> {
    rows: Vec<&'a str>,
    columns: Vec<&'a str>,
    indices: HashMap<(&'a str, &'a str), usize>,
    max: f64,
}
impl<'a> Matrix<'a> {
    fn from_cells(cells: &'a [HeatCell]) -> Self {
        let mut m = Self::default();
        for (i, item) in cells.iter().enumerate() {
            let pair = (item.row.as_str(), item.column.as_str());
            if !m.rows.contains(&pair.0) {
                m.rows.push(pair.0)
            }
            if !m.columns.contains(&pair.1) {
                m.columns.push(pair.1)
            }
            m.indices.insert(pair, i);
        }
        m.max = m
            .indices
            .values()
            .filter_map(|&i| cells[i].value)
            .fold(0., |max, v| max.max(v.abs()));
        m
    }
    fn intensity(&self, v: f64) -> u8 {
        if self.max == 0. {
            22
        } else {
            (22. + 233. * v.abs().ln_1p() / self.max.ln_1p()).round() as u8
        }
    }
}

/// Rows and columns follow first appearance. The last cell wins for duplicate pairs.
pub struct HeatMap {
    id: ElementId,
    cells: Vec<HeatCell>,
    axis: SharedString,
    height: f32,
    selection: Option<usize>,
    named: bool,
}
impl HeatMap {
    pub fn new(id: impl Into<ElementId>, cells: Vec<HeatCell>) -> Self {
        Self {
            id: id.into(),
            cells,
            axis: "Row → Column".into(),
            height: 18.,
            selection: None,
            named: false,
        }
    }
    pub fn axis(mut self, name: impl Into<SharedString>) -> Self {
        self.axis = name.into();
        self
    }
    pub fn named_columns(mut self) -> Self {
        self.named = true;
        self
    }
    pub fn row_height(mut self, px: f32) -> Self {
        if px.is_finite() {
            self.height = px.clamp(18., 56.)
        }
        self
    }
    pub fn mark(mut self, index: Option<usize>) -> Self {
        self.selection = index;
        self
    }
    pub fn build(
        self,
        p: Palette,
        change: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Div {
        let change = Rc::new(change);
        let cells = &self.cells;
        let matrix = Matrix::from_cells(cells);
        let mut map = col().gap(px(2.)).w_full().flex_shrink_0();
        if cells.is_empty() {
            return map;
        }
        let mut header = row().gap(px(2.)).child(
            text(self.axis, 12., p.muted)
                .truncate()
                .w(px(127.))
                .flex_shrink_0(),
        );
        for (i, &y) in matrix.columns.iter().enumerate() {
            let name = y.to_owned();
            let label = if self.named {
                name.clone()
            } else {
                (i + 1).to_string()
            };
            header = header.child(
                div()
                    .id((self.id.clone(), format!("column-{i}")))
                    .flex_1()
                    .min_w_0()
                    .text_center()
                    .child(text(label, 11., p.muted).truncate())
                    .tooltip(move |w, cx| Tooltip::new(name.clone()).build(w, cx)),
            );
        }
        map = map.child(header);
        for &x in &matrix.rows {
            let band = row().gap(px(2.)).h(px(self.height)).flex_shrink_0();
            #[cfg(feature = "capture")]
            let band = band.on_children_prepainted({
                let probe = format!("heat-row-{x}");
                move |b, _, cx| {
                    if b.len() > 1 {
                        crate::capture::record(&probe, &b[1..], cx);
                    }
                }
            });
            let mut band = band.child(
                text(brief(x, 18), 11.5, p.muted)
                    .truncate()
                    .w(px(127.))
                    .flex_shrink_0(),
            );
            for &y in &matrix.columns {
                if let Some(&i) = matrix.indices.get(&(x, y)) {
                    let cell = &cells[i];
                    let fill = cell.value.map_or(p.shade(25), |v| {
                        tint(if v >= 0. { p.blue } else { p.amber }, matrix.intensity(v))
                    });
                    let label = format!("{x}  →  {y}    {}", cell.display);
                    let change = change.clone();
                    let radius = px((self.height / 6.).clamp(2., 7.));
                    band = band.child(
                        tap((self.id.clone(), i.to_string()))
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .rounded(radius)
                            .bg(fill)
                            .aria_label(label.clone())
                            .relative()
                            .when(self.selection == Some(i), |d| {
                                d.border_2().border_color(rgb(p.ink))
                            })
                            .child(Feedback::outline(radius, p.ink))
                            .on_click(move |_, w, cx| {
                                cx.stop_propagation();
                                change(&i, w, cx);
                            })
                            .tooltip(move |w, cx| Tooltip::new(label.clone()).build(w, cx)),
                    );
                } else {
                    band = band.child(div().flex_1().min_w_0().h_full());
                }
            }
            map = map.child(band);
        }
        map
    }
}

#[cfg(test)]
mod tests {
    use super::{HeatCell, Matrix};
    #[test]
    fn sparse_unknowns_and_replaced_values_have_distinct_meaning() {
        let cells = [
            HeatCell::new("B", "Y", Some(30.)),
            HeatCell::new("A", "Y", Some(f64::NAN)),
            HeatCell::new("B", "X", Some(0.)),
            HeatCell::new("B", "Y", Some(-0.4)),
        ];
        let m = Matrix::from_cells(&cells);
        assert_eq!(m.rows, ["B", "A"]);
        assert_eq!(m.columns, ["Y", "X"]);
        assert_eq!(m.indices[&("B", "Y")], 3);
        assert_eq!(m.max, 0.4);
        assert!(!m.indices.contains_key(&("A", "X")));
        assert!(cells[m.indices[&("A", "Y")]].value.is_none());
        assert_eq!(m.intensity(-0.4), 255);
        assert_eq!(m.intensity(0.), 22);
    }
}
