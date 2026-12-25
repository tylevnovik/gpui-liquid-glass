use super::*;
use glass::{FontFamilies, FontPicker, Stepper};
pub(super) struct Typography {
    pub face: SharedString,
    pub query: Entity<InputState>,
    pub size: i64,
    pub all: bool,
    standard: FontFamilies,
    installed: Option<FontFamilies>,
    loading: bool,
}
impl Typography {
    pub fn new(w: &mut Window, cx: &mut Context<Gallery>) -> Self {
        Self {
            face: "Georgia".into(),
            query: cx.new(|cx| InputState::new(w, cx).placeholder("Search fonts")),
            size: 36,
            all: false,
            standard: FontFamilies::new([
                "Arial",
                "Calibri",
                "Cambria",
                "Consolas",
                "Courier New",
                "Georgia",
                "Segoe UI",
                "Tahoma",
                "Times New Roman",
                "Verdana",
            ]),
            installed: None,
            loading: false,
        }
    }
}
impl Gallery {
    fn toggle_fonts(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let s = &mut self.type_demo;
        s.all = !s.all;
        s.query.update(cx, |q, cx| q.set_value("", w, cx));
        if s.all && s.installed.is_none() && !s.loading {
            s.loading = true;
            let task = FontFamilies::installed(cx);
            let id = s.query.entity_id();
            cx.spawn(async move |g, cx| {
                let families = task.await;
                let _ = g.update(cx, |g, cx| {
                    if g.type_demo.query.entity_id() == id {
                        g.type_demo.installed = Some(families);
                        g.type_demo.loading = false;
                        cx.notify()
                    }
                });
            })
            .detach();
        }
        cx.notify()
    }
    pub(super) fn font_demo(&self, p: Palette, cx: &Context<Self>) -> Div {
        let s = &self.type_demo;
        let f = Form::new(p);
        let families = if s.all {
            s.installed.as_ref().unwrap_or(&s.standard)
        } else {
            &s.standard
        };
        let picker = FontPicker::new(
            "font-picker",
            &s.face,
            families,
            &s.query,
            cx.listener(|g, name: &SharedString, _, cx| {
                g.type_demo.face = name.clone();
                cx.notify()
            }),
        )
        .track_scroll(&self.document.scroll)
        .top_inset(60.);
        let step = Stepper::new(
            "font-size",
            "Text size",
            s.size,
            14..=64,
            cx.listener(|g, &size, _, cx| {
                g.type_demo.size = size;
                cx.notify()
            }),
        )
        .step(2);
        let installed = Switch::new(
            "local-fonts",
            "Installed fonts",
            s.all,
            cx.listener(|g, _, w, cx| g.toggle_fonts(w, cx)),
        );
        let count = if s.loading && s.all {
            String::from("Loading…")
        } else {
            format!("{} families", families.len())
        };
        f.stack()
            .child(
                f.card().child(
                    row()
                        .child(bold("Typeface", 16., p.ink))
                        .child(gap())
                        .child(picker),
                ),
            )
            .child(
                f.card()
                    .child(
                        col()
                            .justify_center()
                            .gap(px(14.))
                            .min_h(px(132.))
                            .child(
                                text("In the shifting light", s.size as f32, p.ink)
                                    .font_family(s.face.clone())
                                    .line_height(px(s.size as f32 * 1.22)),
                            )
                            .child(f.hint(format!("{}   ·   {} pt", s.face, s.size))),
                    )
                    .child(glass::components::hairline(p))
                    .child(
                        row()
                            .child(bold("Size", 15., p.ink))
                            .child(gap())
                            .child(step),
                    )
                    .child(row().child(f.hint(count)).child(gap()).child(installed)),
            )
    }
}
