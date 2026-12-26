//! A movable lens. The stationary type under it is part of the scene texture.
use super::*;
use glass::{
    ControlStyle,
    components::{tap, tint},
    gpui::component::tooltip::Tooltip,
    motion::{
        Slide,
        liquid::{Liquid, Target},
    },
    surfaces::elevated_lens,
};
#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Shape {
    #[default]
    Circle,
    Tile,
    Capsule,
}

impl Shape {
    fn profile(self) -> (f32, f32, f32) {
        match self {
            Self::Circle => (1., 1., 1.),
            Self::Tile => (1.02, 1.02, 0.43),
            Self::Capsule => (1.42, 0.67, 1.),
        }
    }
}

struct Grab {
    offset: Point<Pixels>,
    current: Point<Pixels>,
}

pub(super) struct Stage {
    pub scene: Scene,
    pub shape: Shape,
    grab: Option<Grab>,
    x: Liquid,
    y: Liquid,
    corner: Slide,
    focus: FocusHandle,
    manual: Point<Pixels>,
}

impl Stage {
    pub fn new(cx: &App) -> Self {
        Self {
            scene: Scene::Tide,
            shape: Shape::Circle,
            grab: None,
            x: Liquid::default(),
            y: Liquid::default(),
            corner: Slide::default(),
            focus: cx.focus_handle().tab_stop(true),
            manual: Point::default(),
        }
    }
    pub fn is_held(&self) -> bool {
        self.grab.is_some()
    }
    pub fn release(&mut self, at: Option<Point<Pixels>>) {
        if let Some(grab) = self.grab.take() {
            let release = at.map_or(grab.current, |at| at - grab.offset);
            self.x.release(release.x.into());
            self.y.release(release.y.into());
        }
    }

    pub fn follow(&mut self, e: &MouseMoveEvent) {
        if e.pressed_button != Some(MouseButton::Left) {
            self.release(None);
        }
        if let Some(grab) = &mut self.grab {
            grab.current = e.position - grab.offset;
        }
    }

    pub fn pulse(&mut self) {
        self.x.press();
        self.y.press();
    }

    fn dock(&self, p: Palette, cx: &mut Context<Playground>) -> Div {
        let mut choices = row().gap(px(6.));
        for scene in Scene::ALL {
            let active = scene == self.scene;
            let thumb = tap(("scene", scene as usize))
                .justify_center()
                .aria_label(format!("{} background", scene.name()))
                .w(px(57.))
                .h(px(40.))
                .rounded(px(13.))
                .border_2()
                .border_color(if active { rgb(p.blue) } else { rgba(0) })
                .relative()
                .with_feedback(p.feedback())
                .child(
                    div()
                        .w(px(49.))
                        .h(px(32.))
                        .rounded(px(9.))
                        .bg(scene.background(p)),
                )
                .when(active, |d| {
                    d.child(
                        row()
                            .absolute()
                            .right(px(7.))
                            .bottom(px(6.))
                            .justify_center()
                            .rounded_full()
                            .size(px(14.))
                            .bg(tint(0x07132b, 188))
                            .child(icon(Icon::Check, 11., 0xffffff)),
                    )
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.stage.scene = scene;
                    cx.notify();
                }))
                .tooltip(move |w, cx| Tooltip::new(scene.name()).build(w, cx));
            choices = choices.child(thumb);
        }
        #[cfg(feature = "capture")]
        let choices =
            choices.on_children_prepainted(|b, _, cx| glass::capture::record("scenes", &b, cx));
        toolbar(p)
            .h(px(54.))
            .px(px(8.))
            .rounded(p.radius(10., 20.))
            .child(choices)
    }

    pub fn render(
        &mut self,
        area: Size<Pixels>,
        p: Palette,
        w: &Window,
        cx: &mut Context<Playground>,
    ) -> Div {
        let width = f32::from(area.width);
        let height = f32::from(area.height);
        let em = (width * 0.239).min(height * 0.27).min(248.);
        let diameter = (em * 1.14).clamp(145., 282.);
        let home = point(area.width * 0.626, area.height * 0.49);
        let dest = self.grab.as_ref().map_or(home + self.manual, |g| g.current);
        let (sx, sy, r) = self.shape.profile();
        let held = self.is_held();
        let goal = |v: Pixels, max: Pixels, scale: f32| Target {
            center: v.clamp(px(0.), max).into(),
            length: diameter * scale,
            sideways: 0.,
            held,
        };
        let x = self.x.frame(goal(dest.x, area.width, sx), w, cx);
        let y = self.y.frame(goal(dest.y, area.height, sy), w, cx);
        let center = point(px(x.center), px(y.center));
        let radius = self.corner.width(100. * r, w, cx) * 0.01;
        let pressure = 1. + x.lift * 0.046;
        let stretch = 1. + (x.strain - y.strain) * 0.42;
        let dx = x.length * pressure * stretch;
        let dy = y.length * pressure / stretch;
        let radius = radius.clamp(0.18, 1.);
        let hovered = held || (w.last_input_was_keyboard() && self.focus.is_focused(w));
        let piece = div()
            .absolute()
            .left(center.x - px(dx * 0.5))
            .top(center.y - px(dy * 0.5))
            .w(px(dx))
            .h(px(dy))
            .rounded(px(dx.min(dy) * 0.5 * radius))
            .child(elevated_lens(
                p,
                radius,
                0.045 - 0.04 * x.glass,
                7. + 3.6 * x.lift,
            ))
            .when(hovered && !held, |d| {
                d.border_2().border_color(rgb(0xffffff))
            })
            .id("loupe")
            .track_focus(&self.focus)
            .aria_label("Lens. Drag and release or use arrow keys. Home returns it to the center.")
            .cursor(if held {
                CursorStyle::ClosedHand
            } else {
                CursorStyle::OpenHand
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, e: &MouseDownEvent, w, cx| {
                    w.focus(&this.stage.focus, cx);
                    this.stage.pulse();
                    this.stage.grab = Some(Grab {
                        offset: e.position - center,
                        current: center,
                    });
                    w.prevent_default();
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .on_key_down(cx.listener(move |this, e: &KeyDownEvent, w, cx| {
                let d = &mut this.stage.manual;
                match e.keystroke.key.as_str() {
                    "left" => d.x -= px(20.),
                    "right" => d.x += px(20.),
                    "up" => d.y -= px(20.),
                    "down" => d.y += px(20.),
                    "home" | "enter" | "space" => *d = Point::default(),
                    _ => return,
                }
                d.x = d.x.clamp(-area.width * 0.44, area.width * 0.20);
                d.y = d.y.clamp(-area.height * 0.21, area.height * 0.21);
                this.stage.pulse();
                w.prevent_default();
                cx.stop_propagation();
                cx.notify();
            }));
        let layer = div().absolute().inset_0().child(piece);
        #[cfg(feature = "capture")]
        let layer =
            layer.on_children_prepainted(|b, _, cx| glass::capture::record("loupe", &b, cx));
        let word = |title: &'static str| {
            text(title, em, 0xffffff)
                .line_height(px(em * 0.89))
                .font_family("Segoe UI Variable Display")
                .font_weight(FontWeight::BOLD)
                .whitespace_nowrap()
        };
        let title = col()
            .absolute()
            .inset_0()
            .pb(px(40.))
            .items_center()
            .justify_center()
            .child(word("Liquid"))
            .child(word("Glass"));
        let hint = row()
            .gap(px(7.))
            .child(icon(Icon::Hand, 16., 0xffffff))
            .child(bold("Drag and release", 13., 0xffffff));
        col()
            .absolute()
            .left_0()
            .top_0()
            .w(area.width)
            .h(area.height)
            .child(title)
            .child(layer)
            .child(
                col()
                    .absolute()
                    .bottom(px(22.))
                    .w_full()
                    .items_center()
                    .gap(px(14.))
                    .child(hint)
                    .child(self.dock(p, cx)),
            )
    }
}
