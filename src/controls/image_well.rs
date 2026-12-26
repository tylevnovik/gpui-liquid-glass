//! Transfer already-decoded images between wells. The host decides how to
//! import clipboard data or filesystem paths and whether to replace a value.
use super::*;
use crate::DropContent;
use std::sync::Arc;

#[derive(Clone)]
struct DragImage(Arc<RenderImage>);
impl Render for DragImage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(106.))
            .h(px(74.))
            .rounded(px(14.))
            .overflow_hidden()
            .shadow(Palette::get(cx).floating_shadow(true))
            .child(
                img(self.0.clone())
                    .object_fit(ObjectFit::Cover)
                    .size_full()
                    .rounded(px(14.)),
            )
    }
}
pub enum ImageWellEvent {
    Choose,
    Clear,
    Set(Arc<RenderImage>),
}

#[derive(gpui::IntoElement)]
pub struct ImageWell {
    id: &'static str,
    title: SharedString,
    image: Option<Arc<RenderImage>>,
    edit: Handler<ImageWellEvent>,
    import: Option<Handler<DropContent>>,
}
impl ImageWell {
    pub fn new(
        id: &'static str,
        title: impl Into<SharedString>,
        image: Option<Arc<RenderImage>>,
        edit: impl Fn(&ImageWellEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            title: title.into(),
            image,
            edit: Rc::new(edit),
            import: None,
        }
    }
    /// Enable external drag and paste. Inspect type and size and decode
    /// off the UI thread before supplying the image to the control.
    pub fn on_import(
        mut self,
        import: impl Fn(&DropContent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.import = Some(Rc::new(import));
        self
    }
}
impl RenderOnce for ImageWell {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            title,
            image,
            edit,
            import,
        } = self;
        let p = Palette::get(cx);
        let choose = edit.clone();
        let clear = edit.clone();
        let populated = image.is_some();
        let zone = if let Some(get) = import.clone() {
            crate::drop_zone(id, title.clone(), p, move |files, w, cx| get(files, w, cx))
        } else {
            col().id(id).border_2().border_color(rgba(0))
        };
        let well = zone
            .relative()
            .size_full()
            .cursor_pointer()
            .items_center()
            .justify_center()
            .bg(p.shade(if p.dark { 24 } else { 14 }))
            .rounded(p.radius(9., 18.))
            .overflow_hidden()
            .aria_label(title.clone())
            .role(Role::Button)
            .focusable()
            .tab_stop(true)
            .focus_visible(move |s| s.border_color(rgb(p.blue)))
            .drag_over::<DragImage>(move |s, _, _, _| s.border_color(rgb(p.blue)))
            .on_drop(move |drag: &DragImage, w, cx| {
                edit(&ImageWellEvent::Set(drag.0.clone()), w, cx)
            })
            .on_click(move |_, w, cx| choose(&ImageWellEvent::Choose, w, cx))
            .on_key_down(move |e, w, cx| {
                let k = &e.keystroke;
                if (k.key == "delete" || k.key == "backspace") && populated && !e.is_held {
                    clear(&ImageWellEvent::Clear, w, cx)
                } else if k.key == "v"
                    && (k.modifiers.control || k.modifiers.platform)
                    && !e.is_held
                    && let Some(accept) = &import
                {
                    if let Some(item) = cx
                        .read_from_clipboard()
                        .and_then(DropContent::from_clipboard)
                    {
                        accept(&item, w, cx)
                    }
                } else {
                    return;
                }
                w.prevent_default();
                cx.stop_propagation()
            });
        let well = if let Some(image) = image {
            well.on_drag(DragImage(image.clone()), |v, _, _, cx| {
                cx.new(|_| v.clone())
            })
            .child(
                img(image)
                    .object_fit(ObjectFit::Cover)
                    .size_full()
                    .rounded(p.radius(7., 16.)),
            )
        } else {
            well.gap(px(7.))
                .child(icon(Symbol::ImagePlus, 27., p.blue))
                .child(text(title, 14., p.blue))
        };
        targets(
            id,
            div()
                .size_full()
                .child(well.with_feedback(p.row_feedback())),
        )
    }
}
