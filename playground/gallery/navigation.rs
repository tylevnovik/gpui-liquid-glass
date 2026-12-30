use super::*;
use glass::{
    ActionButton, BarAction, ButtonStyle, CompactPath, ImageView, NavigationBar, PageChange,
    PageControl, TabBar, TabItem, Toolbar,
};
use std::sync::Arc;

pub(super) struct Destinations {
    pub tab: usize,
    pub inline: bool,
    pub read: bool,
    pub depth: usize,
    pub narrow: bool,
    pub command: Option<&'static str>,
    pub page: usize,
    pub preview: Option<usize>,
    pub zoom: f32,
    pub fill: bool,
    pub(super) scene: Option<Arc<RenderImage>>,
}
impl Default for Destinations {
    fn default() -> Self {
        Self {
            tab: 0,
            inline: false,
            read: false,
            depth: 1,
            narrow: false,
            command: None,
            page: 0,
            preview: None,
            zoom: 1.,
            fill: true,
            scene: None,
        }
    }
}

const PATH: [&str; 4] = ["Library", "Asia", "Japan", "Kyoto"];
const SECTIONS: [(Icon, &str, &str); 4] = [
    (Icon::House, "Home", "Good morning"),
    (Icon::Map, "Explore", "Places nearby"),
    (Icon::Heart, "Saved", "Saved places"),
    (Icon::Inbox, "Inbox", "Two invitations"),
];

impl Gallery {
    pub(super) fn prepare_artwork(cx: &mut Context<Self>) {
        let renderer = cx.svg_renderer();
        let decode = cx.background_executor().spawn(async move {
            Image::from_bytes(
                ImageFormat::Svg,
                include_bytes!("../../examples/receipt_scanner/assets/bay.svg").to_vec(),
            )
            .to_image_data(renderer)
        });
        cx.spawn(async move |view, cx| {
            let scene = decode.await.ok();
            let _ = view.update(cx, |s, cx| {
                s.navigation_demo.scene = scene;
                cx.notify()
            });
        })
        .detach();
    }
    #[cfg(feature = "capture")]
    pub(crate) fn artwork_ready(&self) -> bool {
        self.navigation_demo.scene.is_some()
    }

    pub(super) fn tabs_demo(&self, p: Palette, cx: &Context<Self>) -> Div {
        let s = &self.navigation_demo;
        let form = Form::new(p);
        let tabs = SECTIONS
            .into_iter()
            .enumerate()
            .map(|(i, (glyph, name, _))| {
                let tab = TabItem::new(glyph, name, i);
                if i == 3 && !s.read {
                    tab.badge("2")
                } else {
                    tab
                }
            });
        let bar = TabBar::new("destinations", tabs, s.tab)
            .inline(s.inline)
            .build(
                p,
                cx.listener(|g, &i, _, cx| {
                    g.navigation_demo.tab = i;
                    if i == 3 {
                        g.navigation_demo.read = true;
                    }
                    cx.notify()
                }),
            );
        let label = if s.tab == 3 && s.read {
            "All caught up"
        } else {
            SECTIONS[s.tab].2
        };
        let heading = glass::motion::enter(
            ("destination-title", s.tab),
            col()
                .items_center()
                .gap(px(10.))
                .child(icon(SECTIONS[s.tab].0, 46., 0xffffff))
                .child(bold(label, 26., 0xffffff)),
        );
        form.stack()
            .child(
                col()
                    .h(px(315.))
                    .items_center()
                    .p(px(18.))
                    .rounded(p.radius(10., 26.))
                    .bg(Scene::ALL[s.tab].background(p))
                    .relative()
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .rounded(p.radius(10., 26.))
                            .bg(tint(0x041431, 69)),
                    )
                    .child(col().flex_1().justify_center().child(heading))
                    .child(col().w_full().max_w(px(484.)).child(bar)),
            )
            .child(row().child(gap()).child(Switch::new(
                "inline-tabs",
                "Inline labels",
                s.inline,
                cx.listener(|g, _, _, cx| {
                    g.navigation_demo.inline = !g.navigation_demo.inline;
                    cx.notify()
                }),
            )))
    }

    pub(super) fn bars_demo(&self, p: Palette, cx: &Context<Self>) -> Div {
        let s = &self.navigation_demo;
        let f = Form::new(p);
        let tools = Toolbar::new(
            "folder-commands",
            [
                BarAction::new("star", Icon::Star, "Favorite", "Favorite")
                    .selected(s.command == Some("Favorite")),
                BarAction::new("link", Icon::Link, "Copy link", "Copy link"),
                BarAction::new("pin", Icon::Pin, "Pin", "Pin"),
                BarAction::new("share", Icon::Share, "Share", "Share").priority(10),
                BarAction::new("archive", Icon::Archive, "Archive", "Archive"),
            ],
        )
        .track_scroll(&self.document.scroll)
        .build(
            p,
            if s.narrow { 150. } else { 200. },
            cx.listener(|g, &action, _, cx| {
                g.navigation_demo.command = Some(action);
                cx.notify()
            }),
        );
        let up = ActionButton::new(
            "up-folder",
            "Back",
            cx.listener(|g, _, _, cx| {
                g.navigation_demo.depth = g.navigation_demo.depth.saturating_sub(1);
                cx.notify()
            }),
        )
        .style(ButtonStyle::Glass)
        .symbol_only(Icon::ChevronLeft)
        .disabled(s.depth == 0);
        let nav = NavigationBar::new(PATH[s.depth])
            .collapse(if s.depth == 0 { 0. } else { 1. })
            .leading(probe("go-back", up))
            .trailing(tools)
            .build(p);
        let path = CompactPath::new(
            "folders",
            PATH.iter()
                .enumerate()
                .take(s.depth + 1)
                .map(|(i, name)| ((*name).into(), i)),
        )
        .track_scroll(&self.document.scroll)
        .build(
            p,
            if s.narrow { 142. } else { 370. },
            cx.listener(|g, &i, _, cx| {
                g.navigation_demo.depth = i;
                cx.notify()
            }),
        );
        let next = if s.depth + 1 == PATH.len() {
            "Open Library"
        } else {
            PATH[s.depth + 1]
        };
        let folder = ActionButton::new(
            "descend",
            next,
            cx.listener(|g, _, _, cx| {
                g.navigation_demo.depth = (g.navigation_demo.depth + 1) % PATH.len();
                cx.notify()
            }),
        )
        .icon(Icon::FolderOpen);
        f.stack().child(
            f.card()
                .gap(px(17.))
                .child(nav)
                .child(path)
                .child(glass::components::hairline(p))
                .child(
                    row()
                        .justify_center()
                        .h(px(85.))
                        .child(probe("next-folder", folder)),
                )
                .child(
                    row()
                        .child(f.hint(s.command.map_or_else(
                            || "No command selected".to_string(),
                            |v| format!("Preview · {v}"),
                        )))
                        .child(gap())
                        .child(Switch::new(
                            "short-toolbar",
                            "Narrow toolbar",
                            s.narrow,
                            cx.listener(|g, _, _, cx| {
                                g.navigation_demo.narrow = !g.navigation_demo.narrow;
                                cx.notify()
                            }),
                        )),
                ),
        )
    }

    pub(super) fn pages_demo(&self, p: Palette, cx: &Context<Self>) -> Div {
        let s = &self.navigation_demo;
        let i = s.preview.unwrap_or(s.page);
        let scene = Scene::ALL[i];
        let dots = PageControl::new(
            "dots",
            "Artwork",
            Scene::ALL.len(),
            s.page,
            cx.listener(|g, e, _, cx| {
                let s = &mut g.navigation_demo;
                match e {
                    PageChange::Preview(i) => s.preview = Some(*i),
                    PageChange::Select(i) => {
                        s.preview = None;
                        s.page = *i
                    }
                    PageChange::Cancel => s.preview = None,
                }
                cx.notify()
            }),
        );
        col()
            .h(px(325.))
            .items_center()
            .p(px(19.))
            .rounded(p.radius(12., 27.))
            .bg(scene.background(p))
            .child(
                col().flex_1().justify_center().items_center().child(
                    col()
                        .rounded(px(17.))
                        .px(px(22.))
                        .py(px(11.))
                        .items_center()
                        .bg(tint(0x081326, 137))
                        .child(bold(scene.name(), 25., 0xffffff))
                        .child(text(
                            format!("{} of {}", i + 1, Scene::ALL.len()),
                            13.,
                            0xffffff,
                        )),
                ),
            )
            .child(dots)
    }

    pub(super) fn image_demo(&self, p: Palette, cx: &Context<Self>) -> Div {
        let s = &self.navigation_demo;
        let Some(scene) = s.scene.clone() else {
            return row()
                .w_full()
                .h(px(290.))
                .justify_center()
                .child(glass::ActivityIndicator::new());
        };
        let image = ImageView::new("bay", "Fishing boats in the bay at sunset", scene).zoom(
            s.zoom,
            cx.listener(|g, &v, _, cx| {
                g.navigation_demo.zoom = v;
                cx.notify()
            }),
        );
        let fit = Switch::new(
            "image-fill",
            "Fill frame",
            s.fill,
            cx.listener(|g, _, _, cx| {
                g.navigation_demo.fill = !g.navigation_demo.fill;
                cx.notify()
            }),
        );
        let zoom = glass::Slider::new(
            "image-zoom",
            "Zoom",
            (s.zoom - 1.) / 4.,
            cx.listener(|g, &v, _, cx| {
                g.navigation_demo.zoom = 1. + 4. * v;
                cx.notify()
            }),
        )
        .width(180.);
        Form::new(p)
            .stack()
            .child(
                div()
                    .h(px(290.))
                    .rounded(px(16.))
                    .bg(p.shade(12))
                    .child(if s.fill { image.cover() } else { image }),
            )
            .child(
                row()
                    .gap(px(12.))
                    .child(fit)
                    .child(gap())
                    .child(zoom)
                    .child(bold(format!("{:.0}%", 100. * s.zoom), 13., p.ink).w(px(48.))),
            )
    }
}
