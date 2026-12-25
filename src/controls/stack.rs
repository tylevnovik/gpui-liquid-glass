//! A stack lays out arranged views in source order. The main axis handles
//! distribution and spacing. Alignment always acts across that axis.
use super::*;

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum StackAlignment {
    #[default]
    Fill,
    Leading,
    Center,
    Trailing,
    FirstBaseline,
}
#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum StackDistribution {
    /// Preserve intrinsic sizes, leaving excess space to flexible children.
    #[default]
    Fill,
    /// Give each child a slot of equal length.
    Equal,
    /// Preserve child sizes and use all surplus space between children.
    EqualSpacing,
}
#[derive(gpui::IntoElement)]
pub struct StackView {
    id: &'static str,
    vertical: bool,
    spacing: f32,
    alignment: StackAlignment,
    distribution: StackDistribution,
    children: Vec<AnyElement>,
}
impl StackView {
    pub fn horizontal(id: &'static str) -> Self {
        Self {
            id,
            vertical: false,
            spacing: 0.,
            alignment: Default::default(),
            distribution: Default::default(),
            children: vec![],
        }
    }
    pub fn vertical(id: &'static str) -> Self {
        Self {
            vertical: true,
            ..Self::horizontal(id)
        }
    }
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = if spacing.is_finite() {
            spacing.max(0.)
        } else {
            0.
        };
        self
    }
    pub fn alignment(mut self, alignment: StackAlignment) -> Self {
        self.alignment = alignment;
        self
    }
    pub fn distribution(mut self, distribution: StackDistribution) -> Self {
        self.distribution = distribution;
        self
    }
}
impl ParentElement for StackView {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

fn align(d: Div, alignment: StackAlignment) -> Div {
    match alignment {
        StackAlignment::Fill => d.items_stretch(),
        StackAlignment::Leading => d.items_start(),
        StackAlignment::Center => d.items_center(),
        StackAlignment::Trailing => d.items_end(),
        StackAlignment::FirstBaseline => d.items_baseline(),
    }
}
impl RenderOnce for StackView {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            vertical,
            spacing,
            alignment,
            distribution,
            children,
        } = self;
        let gap = w
            .use_keyed_state((ElementId::from(id), "spacing"), cx, |_, _| {
                Slide::default()
            })
            .update(cx, |s, cx| s.width(spacing, w, cx))
            .max(0.);
        let axis = || if vertical { col() } else { row() };
        let mut stack = align(axis().size_full().gap(px(gap)), alignment);
        if distribution == StackDistribution::Equal {
            stack = stack.children(children.into_iter().map(|child| {
                align(axis().flex_1().min_h_0().justify_center(), alignment).child(child)
            }));
        } else {
            stack = stack
                .when(
                    distribution == StackDistribution::EqualSpacing && children.len() > 1,
                    |d| d.justify_between(),
                )
                .children(children);
        }
        targets(id, stack).id(id)
    }
}
