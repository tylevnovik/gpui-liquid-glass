//! A short decision list and a host-defined activity chooser. A choice is
//! returned as `Some(action)` and all dismissal routes return `None`.
use super::*;

pub struct SheetAction<T> {
    key: SharedString,
    title: SharedString,
    icon: Symbol,
    value: T,
    danger: bool,
    color: Option<u32>,
}
impl<T> SheetAction<T> {
    pub fn new(
        key: impl Into<SharedString>,
        title: impl Into<SharedString>,
        icon: Symbol,
        value: T,
    ) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            icon,
            value,
            danger: false,
            color: None,
        }
    }
    pub fn destructive(mut self) -> Self {
        self.danger = true;
        self
    }
    pub fn color(mut self, color: u32) -> Self {
        self.color = Some(color);
        self
    }
}

#[derive(gpui::IntoElement)]
pub struct ActionSheet<T: Clone + 'static> {
    id: &'static str,
    title: SharedString,
    message: Option<SharedString>,
    cancel: Option<SharedString>,
    open: bool,
    choices: Vec<SheetAction<T>>,
    run: Handler<Option<T>>,
}
impl<T: Clone + 'static> ActionSheet<T> {
    /// Keep the set of decisions small. Use a picker for a long list.
    pub fn new(
        id: &'static str,
        title: impl Into<SharedString>,
        open: bool,
        choices: impl IntoIterator<Item = SheetAction<T>>,
        run: impl Fn(&Option<T>, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            title: title.into(),
            open,
            choices: choices.into_iter().collect(),
            run: Rc::new(run),
            message: None,
            cancel: None,
        }
    }
    pub fn message(mut self, text: impl Into<SharedString>) -> Self {
        self.message = Some(text.into());
        self
    }
    pub fn cancel_label(mut self, title: impl Into<SharedString>) -> Self {
        self.cancel = Some(title.into());
        self
    }
}
impl<T: Clone + 'static> RenderOnce for ActionSheet<T> {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            title,
            message,
            cancel,
            open,
            choices,
            run,
        } = self;
        let Some(layer) = present(id, open, w, cx) else {
            return div().absolute().size_0();
        };
        let p = Palette::get(cx);
        let area = layer.viewport;
        let f = layer.frame;
        let width = px(394.).min((area.width - px(26.)).max(px(1.)));
        let cancel = cancel.unwrap_or_else(|| crate::components::Labels::get(cx).cancel.into());
        let mut actions = col().w_full();
        let last = choices.len().saturating_sub(1);
        for (i, action) in choices.into_iter().enumerate() {
            let dispatch = run.clone();
            let color = if action.danger { p.minus } else { p.ink };
            let button = tap((ElementId::from(id), action.key))
                .relative()
                .w_full()
                .min_h(px(49.))
                .py(px(8.))
                .gap(px(8.))
                .rounded_t(px(0.))
                .rounded_b(if i == last { p.radius(5., 19.) } else { px(0.) })
                .px(px(14.))
                .aria_label(action.title.clone())
                .with_feedback(p.row_feedback().confined())
                .child(icon(action.icon, 19., color))
                .child(text(action.title, 16., color).text_center().flex_1())
                .child(div().w(px(19.)))
                .when(i > 0, |d| {
                    d.child(
                        div()
                            .absolute()
                            .left(px(14.))
                            .right(px(14.))
                            .top_0()
                            .h(px(1.))
                            .bg(p.shade(24)),
                    )
                })
                .on_click(move |_, w, cx| {
                    if open {
                        dispatch(&Some(action.value.clone()), w, cx);
                    }
                    cx.stop_propagation()
                });
            actions = actions.child(button)
        }
        let group = col()
            .w_full()
            .p(px(7.))
            .occlude()
            .child(
                col()
                    .gap(px(4.))
                    .py(px(12.))
                    .px(px(12.))
                    .child(
                        bold(title.clone(), 15., p.ink)
                            .text_center()
                            .line_height(px(21.)),
                    )
                    .when_some(message, |d, t| {
                        d.child(text(t, 13., p.muted).text_center().line_height(px(18.)))
                    }),
            )
            .child(targets(id, actions));
        let end = run.clone();
        let button = tap((id, 0usize))
            .relative()
            .w_full()
            .h(px(51.))
            .flex_shrink_0()
            .glass_surface(p, Glass::Frosted, p.radius(11., 26.), rgb(p.sheet))
            .shadow(crate::components::menu::shadow(p, f))
            .occlude()
            .justify_center()
            .aria_label(cancel.clone())
            .with_feedback(p.feedback())
            .child(bold(cancel, 16., p.blue))
            .on_click(move |_, w, cx| {
                if open {
                    end(&None, w, cx);
                }
                cx.stop_propagation()
            });
        let holder = div().w_full().child(button);
        #[cfg(feature = "capture")]
        let holder = holder.on_children_prepainted(move |b, _, cx| {
            crate::capture::record(&format!("{id}-cancel"), &b, cx)
        });
        let boxes = col()
            .absolute()
            .w(width)
            .left((area.width - width) * 0.5)
            .bottom(px(18. - 92. * (1. - f.height)))
            .gap(px(9.))
            .opacity((f.depth * 1.45).clamp(0., 1.))
            .child(
                div()
                    .w_full()
                    .glass_surface(p, Glass::Frosted, p.radius(12., 26.), rgb(p.sheet))
                    .shadow(crate::components::menu::shadow(p, f))
                    .max_h((area.height - px(108.)).max(px(90.)))
                    .child(
                        div()
                            .w_full()
                            .max_h((area.height - px(108.)).max(px(90.)))
                            .id((ElementId::from(id), "choices"))
                            .overflow_y_scroll()
                            .child(group),
                    ),
            )
            .child(holder);
        layer.cover(
            title,
            boxes,
            Rc::new(move |_, w, cx| run(&None, w, cx)),
            w,
            cx,
        )
    }
}

/// An activity chooser for application-provided destinations and commands.
/// The component neither reads data nor contacts a sharing service.
#[derive(gpui::IntoElement)]
pub struct ActivityView<T: Clone + 'static> {
    id: &'static str,
    title: SharedString,
    open: bool,
    preview: AnyElement,
    destinations: Vec<SheetAction<T>>,
    commands: Vec<SheetAction<T>>,
    run: Handler<Option<T>>,
}
impl<T: Clone + 'static> ActivityView<T> {
    pub fn new(
        id: &'static str,
        title: impl Into<SharedString>,
        open: bool,
        preview: impl IntoElement,
        run: impl Fn(&Option<T>, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            title: title.into(),
            open,
            preview: preview.into_any_element(),
            destinations: vec![],
            commands: vec![],
            run: Rc::new(run),
        }
    }
    pub fn destinations(mut self, items: impl IntoIterator<Item = SheetAction<T>>) -> Self {
        self.destinations = items.into_iter().collect();
        self
    }
    pub fn commands(mut self, items: impl IntoIterator<Item = SheetAction<T>>) -> Self {
        self.commands = items.into_iter().collect();
        self
    }
}
impl<T: Clone + 'static> RenderOnce for ActivityView<T> {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            title,
            open,
            preview,
            destinations,
            commands,
            run,
        } = self;
        let p = Palette::get(cx);
        let mut grid = row().flex_wrap().gap(px(9.)).justify_center();
        let multiple = !destinations.is_empty();
        for item in destinations {
            let action = run.clone();
            let tone = if item.danger {
                p.minus
            } else {
                item.color.unwrap_or(p.blue)
            };
            grid = grid.child(
                tap((ElementId::from(id), item.key))
                    .relative()
                    .flex_col()
                    .gap(px(7.))
                    .w(px(97.))
                    .py(px(8.))
                    .rounded(px(17.))
                    .aria_label(item.title.clone())
                    .with_feedback(p.row_feedback())
                    .child(
                        row()
                            .justify_center()
                            .size(px(53.))
                            .rounded(px(14.))
                            .bg(rgb(p.sheet))
                            .child(icon(item.icon, 28., tone)),
                    )
                    .child(text(item.title, 13., p.ink).text_center().w_full())
                    .on_click(move |_, w, cx| {
                        if open {
                            action(&Some(item.value.clone()), w, cx)
                        }
                    }),
            );
        }
        #[cfg(feature = "capture")]
        let grid = grid.on_children_prepainted(move |b, _, cx| {
            crate::capture::record(&format!("{id}-destinations"), &b, cx)
        });
        let radius = p.radius(10., 18.);
        let mut actions = col().w_full().bg(p.panel()).rounded(radius);
        let last = commands.len().saturating_sub(1);
        let has_commands = !commands.is_empty();
        for (i, item) in commands.into_iter().enumerate() {
            let action = run.clone();
            let color = if item.danger { p.minus } else { p.ink };
            actions = actions.child(
                tap((ElementId::from(id), item.key))
                    .w_full()
                    .relative()
                    .rounded_t(if i == 0 { radius } else { px(0.) })
                    .rounded_b(if i == last { radius } else { px(0.) })
                    .min_h(px(44.))
                    .px(px(16.))
                    .gap(px(8.))
                    .aria_label(item.title.clone())
                    .with_feedback(p.row_feedback().confined())
                    .when(i > 0, |d| {
                        d.child(
                            div()
                                .absolute()
                                .left(px(16.))
                                .top_0()
                                .right_0()
                                .h(px(1.))
                                .bg(p.shade(24)),
                        )
                    })
                    .child(text(item.title, 15., color).flex_1())
                    .child(icon(item.icon, 18., color))
                    .on_click(move |_, w, cx| {
                        if open {
                            action(&Some(item.value.clone()), w, cx)
                        }
                    }),
            );
        }
        #[cfg(feature = "capture")]
        let actions = actions.on_children_prepainted(move |b, _, cx| {
            crate::capture::record(&format!("{id}-commands"), &b, cx)
        });
        let body = col()
            .w_full()
            .gap(px(13.))
            .child(preview)
            .when(multiple, |d| d.child(grid))
            .when(has_commands, |d| d.child(actions));
        Sheet::new(
            id,
            title,
            open.then_some(Detent::Medium),
            body,
            move |d, w, cx| {
                if d.is_none() && open {
                    run(&None, w, cx)
                }
            },
        )
        .medium_height(416.)
        .width(522.)
        .expandable(false)
        .close_label(crate::components::Labels::get(cx).close)
    }
}
