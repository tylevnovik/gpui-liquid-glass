//! One native window with a live preview and a separate commit action.
#![cfg_attr(
    all(windows, not(debug_assertions), not(feature = "capture")),
    windows_subsystem = "windows"
)]

use gpui_liquid_glass::{
    Choice, Mode, Notice, Palette, Picker, Placement, Settings, Tabs, appearance, button,
    components::{bold, col, gap, row, text},
    gpui::{assets::IconName as Icon, prelude::*, *},
    surfaces::{Scene, panel, toolbar},
};

struct Sample {
    scene: Scene,
    preview: Scene,
    toast: Notice,
}

impl Render for Sample {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::get(cx);
        let mode = appearance::current(cx).mode;
        let modes = Tabs::labels(
            "appearance",
            p,
            [
                ("Light", Mode::Light),
                ("System", Mode::System),
                ("Dark", Mode::Dark),
            ]
            .map(|(label, value)| (label, mode == value, value)),
            false,
            |&value, w, cx| appearance::set_mode(value, w, cx),
        );
        let scenes = Picker::new(
            "scene",
            "Scene",
            Scene::ALL
                .into_iter()
                .map(|s| Choice::new(s.name(), self.preview == s, s))
                .collect(),
            cx.listener(|this, &s: &Scene, _, cx| {
                this.preview = s;
                cx.notify();
            }),
        );
        let apply = button("apply", Icon::Check, "Apply", true, cx).on_click(cx.listener(
            |this, _, _, cx| {
                this.scene = this.preview;
                this.toast.done(format!("{} applied", this.scene.name()));
                cx.notify();
            },
        ));
        let message = self
            .toast
            .layer(Placement::Bottom, w, cx, |this| &mut this.toast);
        col()
            .relative()
            .size_full()
            .items_center()
            .justify_center()
            .gap(px(18.))
            .bg(self.scene.background(p))
            .child(toolbar(p).child(modes))
            .child(
                panel(p)
                    .w(px(364.))
                    .child(
                        row()
                            .w_full()
                            .child(bold("Backdrop", 22., p.ink))
                            .child(gap())
                            .child(text(self.scene.name(), 13., p.muted)),
                    )
                    .child(
                        div()
                            .w_full()
                            .h(px(128.))
                            .rounded(px(14.))
                            .bg(self.preview.background(p)),
                    )
                    .child(row().w_full().child(scenes).child(gap()).child(apply)),
            )
            .children(message)
    }
}

fn main() {
    gpui_liquid_glass::run("Backdrop", Settings::default(), |_, _| Sample {
        scene: Scene::Tide,
        preview: Scene::Sunset,
        toast: Notice::default(),
    });
}
