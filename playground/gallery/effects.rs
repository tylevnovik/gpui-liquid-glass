use super::*;
use glass::{BarAction, GlassGroup, Slider, VisualEffectView};
pub(super) struct OpticsBench {
    pub page: usize,
    pub saved: [bool; 4],
    pub separation: f32,
    pub fusion: f32,
    pub blur: f32,
    pub chroma: f32,
    pub opacity: f32,
    pub grid: bool,
}
impl Default for OpticsBench {
    fn default() -> Self {
        Self {
            page: 0,
            saved: [false; 4],
            separation: 0.18,
            fusion: 0.8,
            blur: 0.62,
            chroma: 0.75,
            opacity: 0.32,
            grid: false,
        }
    }
}
enum Nav {
    Back,
    Save,
    Next,
}
impl Gallery {
    fn optical_slider(
        &self,
        id: &'static str,
        label: &'static str,
        value: f32,
        readout: String,
        write: fn(&mut OpticsBench, f32),
        cx: &Context<Self>,
    ) -> Div {
        let p = Palette::get(cx);
        row()
            .gap(px(15.))
            .child(text(label, 14., p.ink).w(px(116.)))
            .child(
                Slider::new(
                    id,
                    label,
                    value,
                    cx.listener(move |g, &v, _, cx| {
                        write(&mut g.effects, v);
                        cx.notify()
                    }),
                )
                .width(230.),
            )
            .child(bold(readout, 13., p.ink).w(px(68.)).text_right())
    }
    pub(super) fn group_demo(&self, p: Palette, cx: &Context<Self>) -> Div {
        let f = Form::new(p);
        let s = &self.effects;
        let saved = s.saved[s.page];
        let actions = [
            BarAction::new("previous-scene", Icon::ChevronLeft, "Previous", Nav::Back),
            BarAction::new(
                "favorite-scene",
                Icon::Heart,
                if saved { "Unsave" } else { "Save" },
                Nav::Save,
            )
            .selected(saved),
            BarAction::new("next-scene", Icon::ChevronRight, "Next", Nav::Next),
        ];
        let distance = s.separation * 44.;
        let spacing = s.fusion * 30.;
        let group = GlassGroup::new(
            "combine",
            actions,
            cx.listener(|g, cmd, _, cx| {
                let s = &mut g.effects;
                match cmd {
                    Nav::Back => s.page = (s.page + 3) % 4,
                    Nav::Next => s.page = (s.page + 1) % 4,
                    Nav::Save => s.saved[s.page] = !s.saved[s.page],
                }
                cx.notify()
            }),
        )
        .diameter(66.)
        .gap(distance)
        .spacing(spacing);
        let scene = Scene::ALL[s.page];
        let toggle = Switch::new(
            "combine-open",
            "Separate",
            s.separation > 0.6,
            cx.listener(|g, _, _, cx| {
                let s = &mut g.effects;
                s.separation = if s.separation > 0.6 { 0.18 } else { 0.92 };
                cx.notify()
            }),
        );
        f.stack()
            .child(
                row()
                    .w_full()
                    .h(px(211.))
                    .justify_center()
                    .rounded(p.radius(10., 23.))
                    .bg(scene.background(p))
                    .child(group),
            )
            .child(
                f.card()
                    .child(
                        row()
                            .child(bold(scene.name(), 16., p.ink))
                            .child(gap())
                            .child(f.hint(if saved { "Saved" } else { "Not saved" }))
                            .child(div().w(px(24.)))
                            .child(toggle),
                    )
                    .child(self.optical_slider(
                        "separation",
                        "Button gap",
                        s.separation,
                        format!("{distance:.0} pt"),
                        |s, v| s.separation = v,
                        cx,
                    ))
                    .child(self.optical_slider(
                        "merge",
                        "Merge below",
                        s.fusion,
                        format!("{spacing:.0} pt"),
                        |s, v| s.fusion = v,
                        cx,
                    )),
            )
    }
    pub(super) fn effect_demo(&self, p: Palette, cx: &Context<Self>) -> Div {
        let f = Form::new(p);
        let s = &self.effects;
        let blur = s.blur * 20.;
        let gain = s.chroma * 2.;
        let wash = s.opacity;
        let scene = if s.grid { Scene::Grid } else { Scene::Sunset };
        let grid = Switch::new(
            "filter-grid",
            "Test grid",
            s.grid,
            cx.listener(|g, _, _, cx| {
                g.effects.grid = !g.effects.grid;
                cx.notify()
            }),
        );
        let label = row()
            .absolute()
            .left(px(16.))
            .bottom(px(16.))
            .gap(px(7.))
            .bg(tint(0x151522, 194))
            .rounded_full()
            .h(px(33.))
            .px(px(13.))
            .child(icon(Icon::Layers, 16., 0xffffff))
            .child(bold("Live backdrop", 13., 0xffffff));
        let pane = VisualEffectView::new(label)
            .blur(blur)
            .saturation(gain)
            .tint(tint(p.sheet, (wash * 255.) as u8))
            .corner_radius(24.);
        let sample = div().w(relative(0.62)).h(px(156.)).child(pane);
        f.stack()
            .child(probe(
                "filter-surface",
                row()
                    .w_full()
                    .h(px(218.))
                    .justify_center()
                    .rounded(p.radius(10., 23.))
                    .bg(scene.background(p))
                    .child(sample),
            ))
            .child(
                f.card()
                    .child(
                        row()
                            .child(bold("Backdrop", 16., p.ink))
                            .child(gap())
                            .child(grid),
                    )
                    .child(self.optical_slider(
                        "fx-blur",
                        "Blur",
                        s.blur,
                        format!("{blur:.1} pt"),
                        |s, v| s.blur = v,
                        cx,
                    ))
                    .child(self.optical_slider(
                        "fx-chroma",
                        "Saturation",
                        s.chroma,
                        format!("{gain:.2}×"),
                        |s, v| s.chroma = v,
                        cx,
                    ))
                    .child(self.optical_slider(
                        "fx-wash",
                        "Tint",
                        s.opacity,
                        format!("{:.0}%", wash * 100.),
                        |s, v| s.opacity = v,
                        cx,
                    )),
            )
    }
}
