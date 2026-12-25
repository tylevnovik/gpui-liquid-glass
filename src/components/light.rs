//! A diffuse backdrop and a separate edge reflection on the measured card.
use super::*;

use std::{cell::Cell, rc::Rc};

/// One input, two optical surfaces. Measure the card in prepaint so the
/// background knows its silhouette in this frame, including during entry.
#[derive(Default)]
pub struct Light {
    pointer: Option<Point<Pixels>>,
    card: Rc<Cell<Bounds<Pixels>>>,
    x: crate::motion::Slide,
    y: crate::motion::Slide,
}

impl Light {
    pub fn backdrop(&self, p: Palette, lamp: [f32; 2]) -> impl IntoElement + use<> {
        let card = self.card.clone();
        canvas(
            |_, _, _| (),
            move |bounds, _, w, _| {
                let panel = card.get();
                let width = bounds.size.width.max(px(1.));
                let height = bounds.size.height.max(px(1.));
                // A borderless quad carries the normalized panel bounds. Its
                // background remains a single draw, with no GPU readback.
                let silhouette = Hsla {
                    h: (panel.left() - bounds.left()) / width,
                    s: (panel.top() - bounds.top()) / height,
                    l: (panel.right() - bounds.left()) / width,
                    a: (panel.bottom() - bounds.top()) / height,
                };
                let field = p.lit(Glass::Welcome, lamp, p.base());
                w.paint_quad(fill(bounds, field).border_color(silhouette));
            },
        )
        .absolute()
        .inset_0()
    }

    pub fn position(&mut self, w: &Window, cx: &App) -> [f32; 2] {
        let size = w.viewport_size();
        let width = f32::from(size.width).max(1.);
        let height = f32::from(size.height).max(1.);
        let goal = self
            .pointer
            .unwrap_or(point(px(width * 0.3), px(height * 0.38)));
        [
            self.x.follow(goal.x.into(), w, cx) / width,
            self.y.follow(goal.y.into(), w, cx) / height,
        ]
    }
    pub fn point_to<T: 'static>(&mut self, pointer: Option<Point<Pixels>>, cx: &mut Context<T>) {
        if self.pointer != pointer {
            self.pointer = pointer;
            cx.notify();
        }
    }
}
impl Light {
    /// Mark the card that occludes the diffuse light and catches the specular rim.
    pub fn panel(&self, p: Palette, lamp: [f32; 2], contents: impl IntoElement) -> Div {
        let card = self.card.clone();
        col()
            .relative()
            .rounded(px(34.))
            .shadow(p.floating_shadow(true))
            .bg(p.lit(Glass::SignIn, lamp, p.sheet_fill()))
            .child(contents)
            .on_children_prepainted(move |boxes, _, _| {
                if let Some(bounds) = boxes.first() {
                    card.set(*bounds);
                }
            })
    }
}
