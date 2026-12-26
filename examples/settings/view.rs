//! Keep controls mounted while editing. Only the confirmation blocks input.
use super::*;
use gpui_liquid_glass::{
    ActionButton, ButtonStyle, Palette, Slider, Switch, Tabs, appearance,
    components::{bold, col, gap, hairline, icon, row, text},
    gpui::assets::IconName as Icon,
    surfaces::{Scene, metrics, panel},
};

impl Render for Preferences {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::get(cx);
        let small = w.viewport_size().width < px(490.) || w.viewport_size().height < px(560.);
        let draft = self.edit.draft;
        let dirty = self.edit.dirty();
        let size = f32::from(draft.size);
        let preview = col()
            .w_full()
            .h(px(if small { 118. } else { 138. }))
            .p(px(16.))
            .justify_center()
            .gap(px(8.))
            .rounded(p.radius(10., 17.))
            .bg(p.panel())
            .child(
                row()
                    .gap(px(6.))
                    .child(icon(Icon::Feather, 18., p.blue))
                    .child(bold(words::PREVIEW, 14., p.blue))
                    .child(gap())
                    .when(draft.location, |d| {
                        d.child(icon(Icon::MapPin, 14., p.muted)).child(text(
                            words::PLACE,
                            13.,
                            p.muted,
                        ))
                    }),
            )
            .child(
                text(words::EXCERPT, size, p.ink)
                    .whitespace_normal()
                    .line_height(px(size * 1.35)),
            );
        let covers = Tabs::icon_labels(
            "cover",
            p,
            [
                (Icon::Moon, Scene::Tide),
                (Icon::Sun, Scene::Sunset),
                (Icon::Compass, Scene::Alpine),
            ]
            .map(|(icon, scene)| {
                (
                    icon,
                    words::label(scene.name(), scene.chinese_name()),
                    draft.cover == scene,
                    scene,
                )
            }),
            false,
            cx.listener(|this, &scene: &Scene, _, cx| {
                this.edit.draft.cover = scene;
                cx.notify();
            }),
        );
        let scale = Slider::new(
            "size",
            words::SIZE,
            draft.scale(),
            cx.listener(|this, &value, _, cx| {
                this.edit.draft.set_scale(value);
                cx.notify();
            }),
        )
        .step(0.125)
        .width(if small { 154. } else { 210. });
        let location = Switch::new(
            "location",
            words::LOCATION,
            draft.location,
            cx.listener(|this, _, _, cx| {
                this.edit.draft.location = !this.edit.draft.location;
                cx.notify();
            }),
        )
        .accessory();
        let actions = row().gap(px(9.)).flex_shrink_0();
        #[cfg(feature = "capture")]
        let actions = actions.on_children_prepainted(|bounds, _, cx| {
            gpui_liquid_glass::capture::record("actions", &bounds, cx)
        });
        let actions = actions
            .child(
                ActionButton::new("discard", words::DISCARD, cx.listener(Self::discard))
                    .style(ButtonStyle::Gray)
                    .disabled(!dirty),
            )
            .child(
                ActionButton::new("apply", words::APPLY, cx.listener(Self::apply))
                    .icon(Icon::Check)
                    .style(ButtonStyle::Filled)
                    .disabled(!dirty),
            );
        let status = if dirty {
            words::UNSAVED
        } else if self.applied_once {
            words::APPLIED
        } else {
            "Ctrl+S"
        };
        let form = panel(p)
            .w_full()
            .max_w(px(454.))
            .gap(px(if small { metrics::GAP } else { 16. }))
            .child(
                row().child(bold(TITLE, 24., p.ink)).child(gap()).child(
                    ActionButton::new("theme", words::APPEARANCE, |_, w, cx| {
                        appearance::flip(w, cx)
                    })
                    .symbol_only(if p.dark { Icon::Sun } else { Icon::Moon })
                    .style(ButtonStyle::Gray),
                ),
            )
            .child(preview)
            .child(covers)
            .child(
                row()
                    .gap(px(8.))
                    .child(bold(words::SIZE, 14., p.ink))
                    .child(text(format!("{} px", draft.size), 13., p.muted))
                    .child(gap())
                    .child(scale),
            )
            .child(
                row()
                    .child(bold(words::LOCATION, 14., p.ink))
                    .child(gap())
                    .child(location),
            )
            .child(hairline(p))
            .child(
                row()
                    .child(text(status, 13., p.muted))
                    .child(gap())
                    .child(actions),
            )
            .child(text(words::LIFETIME, 12.5, p.muted));
        col()
            .id("preferences")
            .size_full()
            .relative()
            .p(px(if small { 12. } else { metrics::GUTTER }))
            .items_center()
            .justify_center()
            .bg(draft.cover.background(p))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .child(form)
            .children(self.confirm.layer(w, cx, Self::answer))
    }
}
