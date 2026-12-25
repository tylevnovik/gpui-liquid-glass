//! Window-level transient surfaces. Keep a controlled presentation mounted
//! even when hidden so closing pixels can finish after the commit.
use super::*;
use crate::motion::menu::{Frame, Motion as Entrance};
use gpui::base::FocusTrapElement;

mod actions;
mod sheet;
pub use actions::{ActionSheet, ActivityView, SheetAction};
pub use sheet::{Detent, Sheet};

/// GPUI Kit handles Tab in its root key binding, before control key handlers.
struct Modal {
    open: bool,
    spring: Entrance,
    previous: Option<FocusHandle>,
    focus: FocusHandle,
}
impl Modal {
    fn new(cx: &App) -> Self {
        Self {
            open: false,
            spring: Default::default(),
            previous: None,
            focus: cx.focus_handle(),
        }
    }
}
struct Layer {
    id: &'static str,
    state: Entity<Modal>,
    frame: Frame,
    viewport: Size<Pixels>,
    open: bool,
}
fn present(id: &'static str, open: bool, w: &mut Window, cx: &mut App) -> Option<Layer> {
    let state = w.use_keyed_state((ElementId::from(id), "modal"), cx, |_, cx| Modal::new(cx));
    let frame = state.update(cx, |s, cx| {
        if open != s.open {
            s.open = open;
            s.spring.toward(open);
            if open {
                s.previous = w.focused(cx);
                w.focus(&s.focus, cx);
            } else if let Some(prev) = s.previous.take() {
                w.focus(&prev, cx);
            }
        }
        s.spring.draw(w, cx)
    })?;
    Some(Layer {
        id,
        state,
        frame,
        viewport: w.viewport_size(),
        open,
    })
}

/// Paint above the entire window, even inside a scrolling document. Layout
/// of the trigger and its scroll container stays fixed.
pub(crate) fn window_layer(body: impl IntoElement, w: &Window) -> Div {
    let area = w.viewport_size();
    div().absolute().top_0().left_0().size_0().child(
        deferred(
            anchored()
                .position(point(px(0.), px(0.)))
                .snap_to_window()
                .child(div().relative().w(area.width).h(area.height).child(body)),
        )
        .with_priority(32),
    )
}
impl Layer {
    fn cover(
        self,
        title: SharedString,
        content: impl IntoElement,
        dismiss: Handler<()>,
        w: &Window,
        cx: &App,
    ) -> Div {
        let Self {
            id,
            frame,
            state,
            open,
            ..
        } = self;
        let modal = state.read(cx);
        let p = Palette::get(cx);
        let tap_out = dismiss.clone();
        let backdrop = div()
            .absolute()
            .inset_0()
            .id((ElementId::from(id), "dimmer"))
            .bg(tint(
                0x030715,
                ((if p.dark { 108. } else { 62. }) * frame.depth) as u8,
            ))
            .on_mouse_down(MouseButton::Left, |_, w, cx| {
                w.prevent_default();
                cx.stop_propagation()
            })
            .on_click(move |_, w, cx| {
                if open {
                    tap_out(&(), w, cx)
                }
                cx.stop_propagation()
            });
        let content = div()
            .absolute()
            .inset_0()
            .occlude()
            .id(id)
            .role(Role::Dialog)
            .aria_label(title)
            .track_focus(&modal.focus)
            .tab_group()
            .child(backdrop)
            .child(content)
            .on_key_down(move |e, w, cx| {
                if e.keystroke.key == "escape" && open && !e.is_held {
                    dismiss(&(), w, cx);
                    w.prevent_default();
                }
                cx.stop_propagation()
            })
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .when(!open, |d| d.child(div().absolute().inset_0().occlude()));
        window_layer(content.focus_trap(id, &modal.focus), w)
    }
}
