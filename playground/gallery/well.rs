use super::*;
use glass::{ActionButton, ButtonStyle, ImageWell, ImageWellEvent};
pub(super) struct Wells {
    pub present: [bool; 2],
}
impl Default for Wells {
    fn default() -> Self {
        Self {
            present: [true, false],
        }
    }
}
impl Gallery {
    pub(super) fn well_demo(&self, p: Palette, cx: &Context<Self>) -> Div {
        let f = Form::new(p);
        let mut items = row().gap(px(22.));
        for (i, id, label) in [(0, "cover-a", "Cover"), (1, "cover-b", "Alternate")] {
            let on = self.wells.present[i];
            let picture = if on {
                self.navigation_demo.scene.clone()
            } else {
                None
            };
            let well = ImageWell::new(
                id,
                format!("Choose {label}"),
                picture,
                cx.listener(move |g, event, _, cx| {
                    g.wells.present[i] = match event {
                        ImageWellEvent::Set(image) => g
                            .navigation_demo
                            .scene
                            .as_ref()
                            .is_some_and(|scene| std::sync::Arc::ptr_eq(image, scene)),
                        ImageWellEvent::Clear => false,
                        ImageWellEvent::Choose => true,
                    };
                    cx.notify();
                }),
            );
            let clear = ActionButton::new(
                ("remove-image", i),
                "Clear",
                cx.listener(move |g, _, _, cx| {
                    g.wells.present[i] = false;
                    cx.notify()
                }),
            )
            .style(ButtonStyle::Plain)
            .disabled(!on);
            items = items.child(
                col()
                    .gap(px(7.))
                    .flex_1()
                    .min_w_0()
                    .child(
                        row()
                            .child(bold(label, 15., p.ink))
                            .child(gap())
                            .child(clear),
                    )
                    .child(div().h(px(191.)).child(well)),
            );
        }
        f.card().child(items).child(f.hint(
            "The sample stays in memory. The host can also enable external file drops and pasting.",
        ))
    }
}
