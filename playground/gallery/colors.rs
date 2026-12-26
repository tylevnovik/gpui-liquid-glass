use super::*;
use glass::{ColorWell, Slider};

pub(super) struct Paint {
    pub tones: [Rgba; 2],
    pub angle: f32,
}
impl Default for Paint {
    fn default() -> Self {
        Self {
            tones: [rgb(0x126ce8), rgb(0xf98bb7)],
            angle: 0.33,
        }
    }
}
impl Gallery {
    pub(super) fn colors_demo(&self, p: Palette, cx: &Context<Self>) -> Div {
        let colors = self.colors.tones;
        let f = Form::new(p);
        let well = |i: usize, id: &'static str, label: &'static str| {
            let c = colors[i];
            let well = ColorWell::new(
                id,
                label,
                c,
                cx.listener(move |s, &c, _, cx| {
                    s.colors.tones[i] = c;
                    cx.notify()
                }),
            )
            .track_scroll(&self.document.scroll)
            .top_inset(64.);
            row().gap(px(10.)).child(well).child(
                // The popover follows the well. Keep the centred pair stationary
                // as hexadecimal digits and one- to three-digit percentages change.
                col()
                    .w(px(112.))
                    .gap(px(2.))
                    .child(bold(label, 13., p.ink))
                    .child(
                        text(
                            format!(
                                "#{:02X}{:02X}{:02X} · {:.0}%",
                                (c.r * 255.).round() as u8,
                                (c.g * 255.).round() as u8,
                                (c.b * 255.).round() as u8,
                                c.a * 100.
                            ),
                            12.,
                            p.muted,
                        )
                        .whitespace_nowrap(),
                    ),
            )
        };
        let angle = self.colors.angle * 360.;
        let surface = div()
            .h(px(202.))
            .rounded(p.radius(10., 21.))
            .bg(linear_gradient(
                angle,
                linear_color_stop(colors[0], 0.),
                linear_color_stop(colors[1], 1.),
            ));
        let swap = tool("swap", Icon::ArrowLeftRight, "Swap colors", false, cx).on_click(
            cx.listener(|s, _, _, cx| {
                s.colors.tones.swap(0, 1);
                cx.notify()
            }),
        );
        let angle_bar = Slider::new(
            "gradient-angle",
            "Angle",
            self.colors.angle,
            cx.listener(|s, &a, _, cx| {
                s.colors.angle = a;
                cx.notify()
            }),
        )
        .width(206.);
        f.card()
            .gap(px(16.))
            .child(
                row()
                    .w_full()
                    .justify_center()
                    .gap(px(24.))
                    .child(well(0, "start-ink", "Start"))
                    .child(probe("swap-colors", swap))
                    .child(well(1, "end-ink", "End")),
            )
            .child(surface)
            .child(
                row()
                    .justify_center()
                    .gap(px(10.))
                    .child(f.hint("Angle"))
                    .child(angle_bar)
                    .child(bold(format!("{angle:.0}°"), 14., p.ink).w(px(40.))),
            )
    }
}
