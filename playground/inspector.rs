use super::*;
use glass::{
    Slider, Switch, button,
    components::{hairline, tint},
    surfaces::panel,
};
use stage::Shape;

#[derive(Clone, Copy, Debug)]
enum Parameter {
    Refraction,
    Blur,
    Highlights,
    Dispersion,
    Stiffness,
    Damping,
}
impl Parameter {
    fn spec(self) -> (&'static str, &'static str, f32, f32) {
        match self {
            Self::Refraction => ("refraction", "Refraction", 0., 2.),
            Self::Blur => ("blur", "Blur radius", 0., 10.),
            Self::Highlights => ("highlights", "Highlights", 0., 2.),
            Self::Dispersion => ("dispersion", "Dispersion", 0., 2.),
            Self::Stiffness => ("stiffness", "Stiffness", 0.4, 2.),
            Self::Damping => ("damping", "Damping", 0.45, 2.),
        }
    }
    fn value(self, t: &mut Tuning) -> &mut f32 {
        match self {
            Self::Refraction => &mut t.optics.refraction,
            Self::Blur => &mut t.optics.blur,
            Self::Highlights => &mut t.optics.highlights,
            Self::Dispersion => &mut t.optics.dispersion,
            Self::Stiffness => &mut t.dynamics.stiffness,
            Self::Damping => &mut t.dynamics.damping,
        }
    }
    fn update(self, t: &mut Tuning, position: f32) {
        let (_, _, min, max) = self.spec();
        *self.value(t) = ((min + (max - min) * position) * 100.).round() / 100.;
    }
    fn control(self, width: f32, p: Palette, cx: &mut Context<Playground>) -> Div {
        let (id, label, min, max) = self.spec();
        let value = *self.value(&mut Tuning::current(cx));
        let fraction = (value - min) / (max - min);
        let display = match self {
            Self::Blur => format!("{value:.2} px"),
            _ => format!("{value:.2}×"),
        };
        let caption = row()
            .w_full()
            .child(text(label, 13.5, p.ink).font_weight(FontWeight::MEDIUM))
            .child(gap())
            .child(text(display, 12.5, p.muted).font_family("Consolas"));
        let slider = Slider::new(
            id,
            label,
            fraction,
            cx.listener(move |_, &f: &f32, _, cx| {
                let mut t = Tuning::current(cx);
                self.update(&mut t, f);
                t.apply(cx);
            }),
        )
        .width(width)
        .step(0.05 / (max - min));
        col().w_full().flex_shrink_0().child(caption).child(slider)
    }
}

fn code(t: Tuning) -> String {
    let o = t.optics;
    let d = t.dynamics;
    format!(
        "gpui_liquid_glass::Tuning {{
    optics: gpui_liquid_glass::Optics {{
        refraction: {:.2},
        blur: {:.2},
        highlights: {:.2},
        dispersion: {:.2},
    }},
    dynamics: gpui_liquid_glass::Dynamics {{
        stiffness: {:.2},
        damping: {:.2},
    }},
}}.apply(cx);",
        o.refraction, o.blur, o.highlights, o.dispersion, d.stiffness, d.damping
    )
}

impl Playground {
    pub fn inspector(&self, width: f32, tall: bool, p: Palette, cx: &mut Context<Self>) -> Div {
        use Parameter::*;
        let inset = if tall { 22. } else { 16. };
        let sw = width - inset * 2.;
        let shapes = Tabs::labels(
            "shapes",
            p,
            [
                ("Circle", Shape::Circle),
                ("Tile", Shape::Tile),
                ("Capsule", Shape::Capsule),
            ]
            .map(|(name, s)| (name, self.stage.shape == s, s)),
            false,
            cx.listener(|this, &s: &Shape, _, cx| {
                this.page = Page::Lens;
                this.stage.shape = s;
                this.stage.pulse();
                cx.notify();
            }),
        );
        let reset = tool("reset", Icon::RotateCcw, "Reset parameters", false, cx)
            .on_click(cx.listener(|this, _, w, cx| this.ask_reset(w, cx)));
        let copy = button("copy", Icon::Copy, "Copy Rust", true, cx).on_click(cx.listener(
            |this, _, _, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(code(Tuning::current(cx))));
                this.notice.done("Rust snippet copied");
                cx.notify();
            },
        ));
        let replay = button("play", Icon::Play, "Pulse", false, cx).on_click(cx.listener(
            |this, _, _, cx| {
                if cx.reduce_motion() {
                    this.notice.attention("Enable motion to preview a pulse");
                } else {
                    this.page = Page::Lens;
                    this.stage.pulse();
                }
                cx.notify();
            },
        ));
        let motion = Switch::new(
            "animate",
            "Animate",
            !cx.reduce_motion(),
            cx.listener(|this, _, w, cx| {
                let next = if cx.reduce_motion() {
                    Motion::Full
                } else {
                    Motion::Reduced
                };
                appearance::set_motion(next, w, cx);
                this.stage.pulse();
                cx.notify();
            }),
        );
        let heading = |glyph, label: &'static str| {
            row()
                .gap(px(7.))
                .child(icon(glyph, 17., p.blue))
                .child(bold(label, 16., p.ink))
        };
        let content = panel(p)
            .w(px(width))
            .h_full()
            .p(px(inset))
            .gap_0()
            .justify_between()
            .child(
                row()
                    .w_full()
                    .child(bold("Inspector", 22., p.ink))
                    .child(gap())
                    .child(probe("reset-button", reset)),
            )
            .child(row().justify_center().w_full().child(shapes))
            .child(hairline(p).bg(tint(p.ink, 28)))
            .child(heading(Icon::Aperture, "Optics"))
            .child(Refraction.control(sw, p, cx))
            .child(Blur.control(sw, p, cx))
            .child(Highlights.control(sw, p, cx))
            .child(Dispersion.control(sw, p, cx))
            .child(hairline(p).bg(tint(p.ink, 28)))
            .child(
                row()
                    .w_full()
                    .child(heading(Icon::Activity, "Motion"))
                    .child(gap())
                    .child(motion),
            )
            .child(Stiffness.control(sw, p, cx))
            .child(Damping.control(sw, p, cx))
            .child(
                row()
                    .w_full()
                    .child(probe("pulse-button", replay))
                    .child(gap())
                    .child(probe("copy-button", copy)),
            );
        #[cfg(feature = "capture")]
        let content =
            content.on_children_prepainted(|b, _, cx| glass::capture::record("inspector", &b, cx));
        content
    }
}

#[cfg(test)]
mod tests {
    use super::{Parameter::*, Tuning, code};
    #[test]
    fn slider_ranges_and_export_agree() {
        for parameter in [Refraction, Blur, Highlights, Dispersion, Stiffness, Damping] {
            let mut t = Tuning::default();
            let (id, _, min, max) = parameter.spec();
            for (f, expected) in [(0., min), (1., max)] {
                parameter.update(&mut t, f);
                assert_eq!(t, t.normalized());
                assert_eq!(*parameter.value(&mut t), expected);
                assert!(code(t).contains(&format!("{id}: {expected:.2},")));
            }
        }
    }
}
