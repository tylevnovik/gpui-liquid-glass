//! A small usable form, with a measured glass rim and session-local presets.
use super::*;
#[cfg(feature = "capture")]
mod replay;
use glass::{
    Choice, Dynamics, Mode, Optics, Picker, PickerStyle, Question, Surface, Switch, button,
    components::hairline,
    gpui::component::input::{Input, InputState},
};

pub enum Command {
    Reset,
    Delete(usize),
}
struct Preset {
    name: String,
    hint: &'static str,
    values: Tuning,
}

pub struct Presets {
    name: Entity<InputState>,
    items: Vec<Preset>,
    selected: usize,
}
const BUILT_INS: usize = 4;

fn factory() -> Vec<Preset> {
    [
        ("Balanced", "Everyday", Tuning::default()),
        (
            "Crystal",
            "Crisp edges",
            Tuning {
                optics: Optics {
                    refraction: 1.38,
                    blur: 0.4,
                    highlights: 1.20,
                    dispersion: 0.58,
                },
                dynamics: Dynamics::default(),
            },
        ),
        (
            "Frost",
            "Diffuse",
            Tuning {
                optics: Optics {
                    refraction: 0.68,
                    blur: 9.5,
                    highlights: 0.72,
                    dispersion: 0.24,
                },
                dynamics: Dynamics {
                    stiffness: 0.87,
                    damping: 1.32,
                },
            },
        ),
        (
            "Jelly",
            "More bounce",
            Tuning {
                optics: Optics {
                    refraction: 1.67,
                    blur: 1.3,
                    highlights: 1.1,
                    dispersion: 1.57,
                },
                dynamics: Dynamics {
                    stiffness: 0.71,
                    damping: 0.64,
                },
            },
        ),
    ]
    .into_iter()
    .map(|(name, hint, values)| Preset {
        name: name.to_string(),
        hint,
        values,
    })
    .collect()
}

impl Presets {
    pub fn new(w: &mut Window, cx: &mut Context<Playground>) -> Self {
        Self {
            name: cx.new(|cx| InputState::new(w, cx).placeholder("Preset name")),
            items: factory(),
            selected: 0,
        }
    }
    fn add(&mut self, name: &str, values: Tuning) -> Result<(), &'static str> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 22 || name.chars().any(char::is_control) {
            return Err("Use a name with 1 to 22 characters");
        }
        if self
            .items
            .iter()
            .any(|item| item.name.to_lowercase() == name.to_lowercase())
        {
            return Err("Choose a different name");
        }
        self.selected = self.items.len();
        self.items.push(Preset {
            name: name.into(),
            hint: "This session",
            values,
        });
        Ok(())
    }
}

impl Playground {
    pub fn ask_reset(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.dialog.open(
            Question::new(
                "Reset parameters?",
                "Restore the six reference values. Your saved presets will stay available.",
                "Reset",
            ),
            Command::Reset,
            w,
            cx,
        );
        cx.notify();
    }
    pub fn answer(&mut self, accept: bool, w: &mut Window, cx: &mut Context<Self>) {
        match self.dialog.answer(accept, w, cx) {
            Some(Command::Reset) => {
                self.presets.selected = 0;
                Tuning::default().apply(cx);
                self.stage.pulse();
                self.notice.done("Parameters reset");
            }
            Some(Command::Delete(i)) if i >= BUILT_INS && i < self.presets.items.len() => {
                self.presets.items.remove(i);
                self.presets.selected = 0;
                self.notice.done("Preset removed");
            }
            _ => {}
        }
        cx.notify();
    }
    fn save(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let name = self.presets.name.read(cx).value();
        match self.presets.add(&name, Tuning::current(cx)) {
            Ok(()) => {
                self.presets.name.update(cx, |s, cx| s.set_value("", w, cx));
                self.notice.done("Preset saved for this session");
            }
            Err(text) => self.notice.attention(text),
        }
        cx.notify();
    }

    pub fn presets_view(
        &self,
        area: Size<Pixels>,
        p: Palette,
        lamp: [f32; 2],
        cx: &mut Context<Self>,
    ) -> Div {
        let tuning = Tuning::current(cx);
        let chosen = self.presets.selected;
        let custom = tuning != self.presets.items[chosen].values;
        let mut choices = Vec::new();
        if custom {
            choices.push(Choice::new("Custom", true, None).hint("Current values"));
        }
        for (i, item) in self.presets.items.iter().enumerate() {
            choices.push(
                Choice::new(item.name.clone(), !custom && chosen == i, Some(i)).hint(item.hint),
            );
        }
        let selector = Picker::new(
            "preset",
            "Preset",
            choices,
            cx.listener(|this, index: &Option<usize>, _, cx| {
                if let Some(i) = *index {
                    this.presets.selected = i;
                    this.presets.items[i].values.apply(cx);
                    cx.notify();
                }
            }),
        )
        .style(PickerStyle::Start)
        .top_inset(68.);
        let mode = appearance::current(cx).mode;
        let modes = Tabs::labels(
            "modes",
            p,
            [
                ("System", Mode::System),
                ("Light", Mode::Light),
                ("Dark", Mode::Dark),
            ]
            .map(|(name, target)| (name, mode == target, target)),
            false,
            |&target, w, cx| appearance::set_mode(target, w, cx),
        );
        let switch = Switch::new(
            "material",
            "Glass surfaces",
            p.glass,
            cx.listener(move |this, _, w, cx| {
                if !appearance::current(cx).can_glass {
                    this.notice.attention(
                        appearance::current(cx)
                            .reason
                            .unwrap_or("Glass unavailable"),
                    );
                } else {
                    let surface = if p.glass {
                        Surface::Solid
                    } else {
                        Surface::Glass
                    };
                    appearance::set_material(surface, w, cx);
                }
                cx.notify();
            }),
        );
        let remove = tool("remove", Icon::Trash, "Remove preset", false, cx).on_click(cx.listener(
            move |this, _, w, cx| {
                let name = &this.presets.items[chosen].name;
                this.dialog.open(
                    Question::new(
                        "Remove preset?",
                        format!("“{name}” will be removed from this session."),
                        "Remove",
                    )
                    .destructive(),
                    Command::Delete(chosen),
                    w,
                    cx,
                );
                cx.notify();
            },
        ));
        let show = button("preview", Icon::Circle, "View lens", false, cx).on_click(cx.listener(
            |this, _, _, cx| {
                this.page = Page::Lens;
                this.stage.pulse();
                cx.notify();
            },
        ));
        let save = button("save", Icon::Plus, "Save", true, cx)
            .on_click(cx.listener(|this, _, w, cx| this.save(w, cx)));
        let name = Input::new(&self.presets.name)
            .cleanable(true)
            .appearance(false)
            .h(px(34.))
            .px(px(11.))
            .rounded(p.radius(6., 17.))
            .text_size(px(13.))
            .bg(p.control());
        let content = col()
            .w(px(420.))
            .p(px(28.))
            .gap(px(18.))
            .child(
                row()
                    .gap(px(10.))
                    .child(icon(Icon::Layers, 22., p.blue))
                    .child(bold("Style presets", 23., p.ink)),
            )
            .child(
                row()
                    .w_full()
                    .gap(px(8.))
                    .child(selector)
                    .child(gap())
                    .when(chosen >= BUILT_INS && !custom, |d| d.child(remove)),
            )
            .child(
                col()
                    .gap(px(9.))
                    .child(text(
                        "Save the current settings for this session.",
                        13.,
                        p.muted,
                    ))
                    .child(
                        row()
                            .gap(px(9.))
                            .child(div().flex_1().min_w_0().child(name))
                            .child(probe("save-preset", save)),
                    ),
            )
            .child(hairline(p))
            .child(
                row()
                    .w_full()
                    .child(bold("Appearance", 14., p.ink))
                    .child(gap())
                    .child(modes),
            )
            .child(row().w_full().child(switch).child(gap()).child(show));
        col()
            .absolute()
            .left_0()
            .top_0()
            .w(area.width)
            .h(area.height)
            .items_center()
            .justify_center()
            .child(probe("preset-card", self.light.panel(p, lamp, content)))
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn stock_presets_can_be_replayed() {
        let items = super::factory();
        assert_eq!(items.len(), super::BUILT_INS);
        for preset in items {
            assert_eq!(preset.values, preset.values.normalized());
        }
    }
}
