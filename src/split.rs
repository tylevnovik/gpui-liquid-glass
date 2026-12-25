//! Independent scrolling with optional shared keyboard selection.
use crate::{components::row, shell::TOOLBAR_HEIGHT};
use gpui_kit::{
    component::scroll::{Scrollbar, ScrollbarHandle},
    prelude::*,
    *,
};
/// The content scrolls behind the toolbar, but its thumb and hit area must
/// stay below it. Subtract the inset from both lengths to keep the same range.
#[derive(Clone)]
pub struct BelowToolbar(pub ScrollHandle);
impl ScrollbarHandle for BelowToolbar {
    fn viewport_bounds(&self) -> Bounds<Pixels> {
        let mut bounds = self.0.bounds();
        let inset = bounds.size.height.min(px(TOOLBAR_HEIGHT));
        bounds.origin.y += inset;
        bounds.size.height -= inset;
        bounds
    }
    fn content_size(&self) -> Size<Pixels> {
        (self.0.max_offset() + self.viewport_bounds().size.into()).into()
    }
    fn offset(&self) -> Point<Pixels> {
        self.0.offset()
    }
    fn set_offset(&self, offset: Point<Pixels>) {
        self.0.set_offset(offset);
    }
}

/// An independently scrollable column. Its content owns wheel events so
/// the outer page never also advances when the column is under the pointer.
#[derive(Default)]
pub struct Pane {
    pub scroll: ScrollHandle,
    pub glide: crate::motion::Glide,
}

impl Pane {
    pub fn reset(&mut self) {
        self.glide.cancel();
        self.scroll.set_offset(Default::default());
    }

    pub fn reveal(&mut self, row: usize) {
        self.glide.cancel();
        self.scroll.scroll_to_item(row);
    }

    // Intercept the wheel on a child. On the scroll container itself GPUI
    // would already have applied its default wheel delta before our spring.
    pub fn wheel<V: 'static>(&mut self, event: &ScrollEvent, cx: &mut Context<V>) {
        self.glide.wheel(event, &self.scroll, cx);
    }

    pub fn body(&self, content: Stateful<Div>) -> Div {
        let list = content
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll);
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .child(list)
            .child(Scrollbar::vertical(&self.scroll))
    }
}

impl Pane {
    pub fn tick(&mut self, w: &Window, cx: &App) {
        self.glide.tick(&self.scroll, w, cx);
    }
    /// Capture the wheel on the content before the scroll container consumes it.
    pub fn wrap<V: 'static>(
        &self,
        id: impl Into<ElementId>,
        content: Div,
        cx: &Context<V>,
        pane: fn(&mut V) -> &mut Pane,
    ) -> Div {
        self.body(
            div()
                .id(id)
                .child(content.on_scroll(cx.listener(move |v, e, _, cx| pane(v).wheel(e, cx)))),
        )
    }
}

/// A master/detail area. Give the primary view a width and let the detail fill
/// the remaining space. Mount separate Pane instances inside both slots.
#[derive(Default)]
pub struct SplitView {
    pub list: Pane,
    pub detail: Pane,
}
impl SplitView {
    pub fn tick(&mut self, w: &Window, cx: &App) {
        self.list.tick(w, cx);
        self.detail.tick(w, cx);
    }
    pub fn reveal(&mut self, index: usize) {
        self.list.reveal(index);
        self.detail.reset();
    }
    pub fn panes(list: impl IntoElement, detail: impl IntoElement) -> Div {
        row()
            .w_full()
            .flex_1()
            .min_h_0()
            .items_stretch()
            .gap(px(12.))
            .child(list)
            .child(detail)
    }
    pub fn navigate(key: &str, index: usize, count: usize) -> Option<usize> {
        let last = count.checked_sub(1)?;
        let i = index.min(last);
        match key {
            "up" => Some(i.saturating_sub(1)),
            "down" => Some((i + 1).min(last)),
            "home" => Some(0),
            "end" => Some(last),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::SplitView;
    #[test]
    fn selection_stays_in_a_filtered_directory() {
        assert_eq!(SplitView::navigate("down", 0, 0), None);
        assert_eq!(SplitView::navigate("up", 0, 3), Some(0));
        assert_eq!(SplitView::navigate("down", 7, 3), Some(2));
        assert_eq!(SplitView::navigate("end", 1, 7), Some(6));
        assert_eq!(SplitView::navigate("enter", 1, 7), None);
    }
}
