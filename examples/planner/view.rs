//! The summary and primary action stay outside the scrolling detail.
//! On compact windows only the current pane is mounted.
use super::*;
use gpui_liquid_glass::{
    ActionButton, ButtonStyle, ControlStyle, Palette, Tabs, appearance,
    components::{bold, col, focus_ring, gap, hairline, icon, row, text, tint},
    gpui::{assets::IconName as Icon, component::tooltip::Tooltip},
    motion,
    surfaces::{metrics, search_field, sidebar},
};

fn target(_id: impl AsRef<str> + 'static, element: impl IntoElement) -> Div {
    let d = div().flex_shrink_0().child(element);
    #[cfg(feature = "capture")]
    let d = d.on_children_prepainted(move |bounds, _, cx| {
        gpui_liquid_glass::capture::record(_id.as_ref(), &bounds, cx);
    });
    d
}

impl Planner {
    fn header(&self, compact: bool, p: Palette, cx: &Context<Self>) -> Div {
        let back = compact && self.reading;
        row()
            .h(px(42.))
            .flex_shrink_0()
            .gap(px(10.))
            .px(px(4.))
            .when_else(
                back,
                |d| {
                    d.child(target(
                        "back",
                        ActionButton::new("return", "返回列表", cx.listener(Self::back))
                            .style(ButtonStyle::Gray)
                            .symbol_only(Icon::ArrowLeft),
                    ))
                },
                |d| d.child(icon(content::MARK, 24., p.blue)),
            )
            .child(bold(content::TITLE, 22., p.ink).truncate())
            .when(!compact, |d| {
                d.child(text(content::EDITION, 14., p.muted).truncate())
            })
            .child(gap())
            .child(
                row()
                    .gap(px(7.))
                    .flex_shrink_0()
                    .child(icon(Icon::BookmarkCheck, 17., p.blue))
                    .child(bold(format!("已选 {} 场", self.data.count()), 14., p.ink))
                    .child(text(format!("·  {} 分钟", self.data.minutes), 14., p.muted)),
            )
            .child(
                ActionButton::new("appearance", "切换明暗主题", |_, w, cx| {
                    appearance::flip(w, cx)
                })
                .symbol_only(if p.dark { Icon::Sun } else { Icon::Moon })
                .style(ButtonStyle::Plain),
            )
    }

    fn entry(&self, i: usize, p: Palette, w: &Window, cx: &Context<Self>) -> Div {
        let s = self.data.visible[i];
        let chosen = self.data.contains(s);
        let active = self.data.cursor == i;
        let label = format!("{}  {}  {}  {}", DAYS[s.day], s.hours(), s.title, s.room);
        let color = if active { p.blue } else { p.ink };
        let item = row()
            .id((ElementId::from("slot"), s.id))
            .relative()
            .w_full()
            .h(px(68.))
            .px(px(12.))
            .gap(px(12.))
            .role(Role::ListBoxOption)
            .aria_label(label.clone())
            .aria_selected(active)
            .rounded(p.radius(7., 15.))
            .cursor_pointer()
            .when(active, |d| d.bg(rgb(p.selected)))
            .when(
                active && self.focus.is_focused(w) && w.last_input_was_keyboard(),
                |d| d.shadow(focus_ring(p.blue)),
            )
            .with_feedback(p.row_feedback())
            .child(
                col()
                    .w(px(46.))
                    .flex_shrink_0()
                    .gap(px(4.))
                    .child(bold(s.starts_at(), 15., color))
                    .child(text(
                        if self.data.scope == Scope::Mine {
                            DAYS[s.day].into()
                        } else {
                            format!("{} 分", s.duration())
                        },
                        12.,
                        p.muted,
                    )),
            )
            .child(
                div()
                    .h(px(35.))
                    .w(px(2.))
                    .flex_shrink_0()
                    .rounded_full()
                    .bg(rgb(if active { p.blue } else { p.divider })),
            )
            .child(
                col()
                    .flex_1()
                    .gap(px(4.))
                    .child(bold(s.title, 15., color).truncate())
                    .child(text(format!("{}  ·  {}", s.room, s.by), 12.5, p.muted).truncate()),
            )
            .when(chosen, |d| d.child(icon(Icon::CircleCheck, 18., p.blue)))
            .tooltip(move |w, cx| Tooltip::new(label.clone()).build(w, cx))
            .on_click(cx.listener(move |this, _, w, cx| this.select(i, true, w, cx)));
        #[cfg(feature = "capture")]
        let item = target(format!("slot/{}", s.id), item);
        div().w_full().h(px(72.)).child(item)
    }

    fn filters(&self, p: Palette, cx: &Context<Self>) -> Div {
        let scope = self.data.scope;
        let tabs = Tabs::icon_labels(
            "scope",
            p,
            [
                (
                    Icon::Sunrise,
                    DAYS[0],
                    scope == Scope::Day(0),
                    Scope::Day(0),
                ),
                (Icon::Sun, DAYS[1], scope == Scope::Day(1), Scope::Day(1)),
                (
                    Icon::Bookmark,
                    content::MINE,
                    scope == Scope::Mine,
                    Scope::Mine,
                ),
            ],
            false,
            cx.listener(Self::scope),
        );
        col()
            .gap(px(metrics::GAP))
            .flex_shrink_0()
            .child(tabs)
            .child(search_field(p, &self.query))
    }

    fn directory(&self, compact: bool, p: Palette, cx: &Context<Self>) -> Div {
        let count = self.data.visible.len();
        let list = uniform_list(
            "program",
            count,
            cx.processor(move |this, range: std::ops::Range<usize>, w, cx| {
                range.map(|i| this.entry(i, p, w, cx)).collect()
            }),
        )
        .size_full()
        .track_scroll(&self.list);
        let empty = if !self.data.query.trim().is_empty() {
            "没有匹配的场次"
        } else if self.data.scope == Scope::Mine {
            content::EMPTY
        } else {
            "当天没有场次"
        };
        sidebar(p)
            .when_else(compact, |d| d.flex_1(), |d| d.w(px(354.)))
            .child(self.filters(p, cx))
            .child(
                col()
                    .flex_1()
                    .id("sessions")
                    .role(Role::ListBox)
                    .aria_label("场次")
                    .when_else(
                        count > 0,
                        |d| d.child(target("list", list).size_full()),
                        |d| {
                            d.items_center()
                                .justify_center()
                                .gap(px(12.))
                                .child(icon(Icon::Search, 24., p.muted))
                                .child(bold(empty, 16., p.ink))
                                .child(target(
                                    "reset",
                                    ActionButton::new(
                                        "reset-filter",
                                        if self.data.browse_on_reset() {
                                            format!("浏览{}场次", DAYS[0])
                                        } else {
                                            "清空搜索".to_string()
                                        },
                                        cx.listener(Self::reset),
                                    ),
                                ))
                        },
                    ),
            )
            .child(
                row()
                    .px(px(9.))
                    .h(px(22.))
                    .flex_shrink_0()
                    .child(text(format!("{count} 场"), 12., p.muted))
                    .child(gap())
                    .child(text("Ctrl+F 搜索     Ctrl+1 / 2 / 3 切换", 12., p.muted)),
            )
    }

    fn document(&self, s: &'static Session, compact: bool, p: Palette, cx: &Context<Self>) -> Div {
        let chosen = self.data.contains(s);
        // At the split breakpoint the detail is only 418 px wide. Keep the
        // smaller rings until there is room beside the entire time range.
        let small = compact || self.viewport.is_some_and(|size| size.width < px(1000.));
        let hero = poster(s, small, p);
        let spacing = if compact { 18. } else { 30. };
        let article = col().w_full().child(hero).child(
            col()
                .p(px(spacing))
                .gap(px(12.))
                .flex_shrink_0()
                .child(
                    bold(s.title, if compact { 23. } else { 29. }, p.ink)
                        .whitespace_normal()
                        .line_height(px(if compact { 32. } else { 40. }))
                        .flex_shrink_0(),
                )
                .child(
                    row()
                        .gap(px(9.))
                        .child(text(content::CREDIT, 14., p.muted))
                        .child(bold(s.by, 14., p.ink).truncate()),
                )
                .child(
                    text(s.description, 16., p.ink)
                        .whitespace_normal()
                        .line_height(px(28.))
                        .mt(px(6.))
                        .flex_shrink_0(),
                ),
        );
        let pane = self
            .detail
            .wrap("synopsis", article, cx, |this| &mut this.detail);
        let button = ActionButton::new(
            "toggle",
            if chosen {
                content::REMOVE
            } else {
                content::ADD
            },
            cx.listener(Self::toggle),
        )
        .icon(if chosen {
            Icon::BookmarkCheck
        } else {
            Icon::Plus
        })
        .style(if chosen {
            ButtonStyle::Gray
        } else {
            ButtonStyle::Filled
        });
        col()
            .flex_1()
            .overflow_hidden()
            .rounded(p.radius(12., metrics::PANE_RADIUS))
            .bg(p.panel())
            .child(motion::enter(
                (ElementId::from("detail"), s.id),
                col().flex_1().child(pane),
            ))
            .child(hairline(p))
            .child(
                row()
                    .flex_shrink_0()
                    .h(px(68.))
                    .px(px(spacing))
                    .gap(px(10.))
                    .child(bold(format!("{} 分钟", s.duration()), 14., p.ink))
                    .when(chosen, |d| d.child(text("已加入", 13., p.blue)))
                    .child(gap())
                    .when(!compact, |d| d.child(text("Ctrl+Enter", 12., p.muted)))
                    .child(target("toggle", button)),
            )
    }
}

// A printed program motif. Keep text on a shaded field, controls on the document.
fn poster(s: &Session, compact: bool, p: Palette) -> Div {
    let pad = if compact { 18. } else { 30. };
    let radius = p.radius(12., metrics::PANE_RADIUS);
    let art = div()
        .absolute()
        .inset_0()
        .rounded_t(radius)
        .bg(s.art.background(p));
    let shade = div()
        .absolute()
        .inset_0()
        .rounded_t(radius)
        .bg(linear_gradient(
            90.,
            linear_color_stop(tint(0x10112b, 204), 0.),
            linear_color_stop(tint(0x10112b, 42), 1.),
        ));
    col()
        .relative()
        .w_full()
        .h(px(if compact { 132. } else { 194. }))
        .overflow_hidden()
        .rounded_t(radius)
        .flex_shrink_0()
        .justify_end()
        .p(px(pad))
        .gap(px(3.))
        .child(art)
        .child(shade)
        .children((0..7).map(|i| {
            let edge = if compact {
                96. + i as f32 * 17.
            } else {
                164. + i as f32 * 22.
            };
            div()
                .absolute()
                .right(px(38. - i as f32 * 5.))
                .top(px(12. - i as f32 * 12.))
                .size(px(edge))
                .rounded_full()
                .border_1()
                .border_color(tint(0xffffff, 113))
        }))
        .child(
            row()
                .gap(px(7.))
                .child(icon(Icon::MapPin, 16., 0xffffff))
                .child(bold(format!("{}   /   {}", DAYS[s.day], s.room), 15., 0xffffff).truncate()),
        )
        .child(bold(s.hours(), if compact { 32. } else { 43. }, 0xffffff))
}

impl Render for Planner {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let compact = w.viewport_size().width < px(COMPACT);
        if self.viewport != Some(w.viewport_size()) {
            self.viewport = Some(w.viewport_size());
            self.reveal();
        }
        let p = Palette::get(cx);
        let mut panes = row().items_stretch().flex_1().min_h_0().gap(px(18.));
        if !compact || !self.reading {
            panes = panes.child(self.directory(compact, p, cx));
        }
        if !compact || self.reading {
            self.detail.tick(w, cx);
            panes = panes.child(match self.data.selected() {
                Some(s) => self.document(s, compact, p, cx),
                None => col()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .gap(px(12.))
                    .rounded(p.radius(12., metrics::PANE_RADIUS))
                    .bg(p.panel())
                    .child(icon(content::MARK, 32., p.muted))
                    .child(text("选择场次查看详情", 15., p.muted)),
            });
        }
        col()
            .id("planner")
            .relative()
            .size_full()
            .p(px(if compact { 10. } else { metrics::GUTTER }))
            .gap(px(12.))
            .bg(p.base())
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .child(self.header(compact, p, cx))
            .child(panes)
            .children(self.confirm.layer(w, cx, Self::answer))
    }
}
