use super::*;
use gpui_liquid_glass::{
    Palette, Placement, Tabs, appearance, button,
    components::{bold, col, gap, icon, row, text},
    drop_zone,
    gpui::{
        assets::IconName as Icon,
        component::{TitleBar, input::Input},
    },
    surfaces::panel,
    tool,
};
use std::sync::Arc;

pub(super) struct Artwork {
    pub(super) scenes: [Option<Arc<RenderImage>>; 2],
    receipt: Arc<Image>,
    logo: Arc<Image>,
}

impl Artwork {
    pub(super) fn new(cx: &mut Context<Scanner>) -> Self {
        let scene = include_str!("assets/bay.svg");
        let night = scene.replacen(
            "<defs>",
            concat!(
                "<style>",
                include_str!("assets/night.css"),
                "</style><defs>"
            ),
            1,
        );
        let svg = |data: &[u8]| Arc::new(Image::from_bytes(ImageFormat::Svg, data.to_vec()));
        // Decode on the worker pool. Keep both variants so a theme switch never
        // replaces a loaded backdrop with a blank frame.
        for (index, source) in [svg(scene.as_bytes()), svg(night.as_bytes())]
            .into_iter()
            .enumerate()
        {
            let renderer = cx.svg_renderer();
            let decode = cx
                .background_executor()
                .spawn(async move { source.to_image_data(renderer) });
            cx.spawn(async move |view, cx| {
                if let Ok(scene) = decode.await {
                    let _ = view.update(cx, |this, cx| {
                        this.art.scenes[index] = Some(scene);
                        cx.notify();
                    });
                }
            })
            .detach();
        }
        Self {
            scenes: [None, None],
            receipt: svg(include_bytes!("assets/receipt.svg")),
            logo: svg(include_bytes!("assets/icon.svg")),
        }
    }
}

fn action(id: &'static str, glyph: Icon, label: &str, primary: bool, cx: &App) -> Stateful<Div> {
    button(id, glyph, label, primary, cx)
        .h(px(40.))
        .px(px(18.))
        .gap(px(8.))
        .justify_center()
}

fn center() -> Div {
    col()
        .w_full()
        .flex_1()
        .items_center()
        .justify_center()
        .gap(px(14.))
}

impl Scanner {
    fn header(&self, p: Palette, w: &Window, cx: &App) -> impl IntoElement {
        let bar = row()
            .size_full()
            .pl(px(18.))
            .gap(px(10.))
            .child(img(self.art.logo.clone()).size(px(30.)))
            .child(bold(TITLE, 16., p.ink))
            .child(gap())
            .child(
                tool(
                    "theme",
                    if p.dark { Icon::Sun } else { Icon::Moon },
                    "Switch theme",
                    false,
                    cx,
                )
                .occlude()
                .on_click(|_, w, cx| appearance::flip(w, cx)),
            );
        #[cfg(windows)]
        let bar = bar.child(gpui_liquid_glass::components::captions(w.is_maximized(), p));
        TitleBar::new()
            .window_controls(!cfg!(windows))
            .h(px(56.))
            .pl_0()
            .pr_0()
            .bg(rgba(0))
            .border_color(rgba(0))
            .child(bar)
    }

    fn sources(&self, p: Palette, cx: &Context<Self>) -> Tabs {
        let items = [
            (Icon::Image, "Photo", Tab::Photo),
            (Icon::ScanLine, "Camera", Tab::Camera),
            (Icon::Keyboard, "Manual", Tab::Manual),
        ];
        Tabs::icon_labels(
            "source",
            p,
            items.map(|(icon, label, tab)| (icon, label, tab == self.tab, tab)),
            false,
            cx.listener(|this, &tab: &Tab, w, cx| this.select(tab, w, cx)),
        )
    }

    fn photo(&self, p: Palette, cx: &Context<Self>) -> Div {
        let zone = drop_zone(
            "receipt-drop",
            "Drop one receipt image",
            p,
            cx.listener(Self::accept),
        )
        .w_full()
        .flex_1()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .child(img(self.art.receipt.clone()).w(px(162.)).h(px(121.)))
        .child(bold("Drop a receipt photo", 22., p.ink))
        .child(text("or press Ctrl + V to paste an image", 13.5, p.muted));
        let actions = row()
            .gap(px(12.))
            .child(
                action("sample", Icon::Play, "Try sample", true, cx)
                    .on_click(cx.listener(|this, _, w, cx| this.scan("1042", w, cx))),
            )
            .child(
                action("choose", Icon::FolderOpen, "Choose file", false, cx)
                    .on_click(cx.listener(|this, _, w, cx| this.choose(cx, w))),
            );
        #[cfg(feature = "capture")]
        let actions = actions.on_children_prepainted(|bounds, _, cx| {
            gpui_liquid_glass::capture::record("photo-actions", &bounds, cx)
        });
        center()
            .gap(px(8.))
            .pt(px(6.))
            .pb(px(20.))
            .child(zone)
            .child(actions)
    }

    fn source_body(&self, p: Palette, cx: &Context<Self>) -> Div {
        match self.tab {
            Tab::Photo => self.photo(p, cx),
            Tab::Camera => center()
                .child(icon(Icon::Camera, 52., p.blue))
                .child(bold("Simulated camera", 22., p.ink))
                .child(text(
                    "Use a sample frame to try the scanner.",
                    13.5,
                    p.muted,
                ))
                .child(
                    action("simulate", Icon::ScanLine, "Simulate scan", true, cx)
                        .on_click(cx.listener(|this, _, w, cx| this.scan("1042", w, cx))),
                ),
            Tab::Manual => center()
                .px(px(16.))
                .child(icon(Icon::ReceiptText, 44., p.blue))
                .child(bold("Enter a sample number", 22., p.ink))
                .child(
                    Input::new(&self.field)
                        .cleanable(true)
                        .h(px(44.))
                        .text_size(px(14.)),
                )
                .child(
                    action("submit", Icon::ArrowRight, "Continue", true, cx)
                        .on_click(cx.listener(|this, _, w, cx| this.submit(w, cx))),
                ),
        }
    }

    fn body(&self, p: Palette, show_footer: bool, cx: &Context<Self>) -> Div {
        match &self.stage {
            Stage::Ready => col()
                .size_full()
                .items_center()
                .child(self.sources(p, cx))
                .child(self.source_body(p, cx))
                .child(
                    row()
                        .when(!show_footer, |footer| footer.invisible())
                        .gap(px(6.))
                        .child(icon(Icon::ShieldCheck, 14., p.muted))
                        .child(text(
                            "Offline demo · No uploads or camera access",
                            12.,
                            p.muted,
                        )),
                ),
            Stage::Reading(percent) => center()
                .child(icon(Icon::ScanLine, 46., p.blue))
                .child(bold(format!("Simulating scan · {percent}%"), 21., p.ink))
                .child(
                    div()
                        .w(px(224.))
                        .h(px(6.))
                        .rounded_full()
                        .bg(p.shade(22))
                        .child(
                            div()
                                .h_full()
                                .w(relative(*percent as f32 / 100.))
                                .rounded_full()
                                .bg(rgb(p.blue)),
                        ),
                )
                .child(
                    action("cancel", Icon::X, "Cancel", false, cx)
                        .on_click(cx.listener(|this, _, w, cx| this.reset(w, cx))),
                ),
            Stage::Complete(id) => center()
                .child(icon(Icon::CircleCheck, 46., p.plus))
                .child(text("Sample receipt", 15., p.muted))
                .child(bold(format!("DEMO-{id}"), 30., p.ink))
                .child(
                    action("again", Icon::RotateCcw, "Scan another", true, cx)
                        .on_click(cx.listener(|this, _, w, cx| this.reset(w, cx))),
                ),
        }
    }
}

impl Render for Scanner {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::get(cx);
        let compact = w.viewport_size().height < px(530.);
        let notice = self
            .feedback
            .layer(Placement::Workspace { sidebar: 0. }, w, cx, |this| {
                &mut this.feedback
            });
        let scene = self.art.scenes[p.dark as usize]
            .clone()
            .or_else(|| self.art.scenes[!p.dark as usize].clone());
        col()
            .relative()
            .size_full()
            .overflow_hidden()
            .bg(p.base())
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .children(scene.map(|scene| {
                img(scene)
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Cover)
            }))
            .child(self.header(p, w, cx))
            .child(
                col()
                    .w_full()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .px(px(14.))
                    .pb(px(if compact { 8. } else { 30. }))
                    .child(
                        panel(p)
                            .w_full()
                            .max_w(px(444.))
                            .h(px(if compact { 402. } else { 422. }))
                            .p(px(if compact { 18. } else { 24. }))
                            .gap_0()
                            .items_center()
                            .child(self.body(
                                p,
                                notice.is_none() || w.viewport_size().height >= px(570.),
                                cx,
                            )),
                    ),
            )
            .children(notice)
    }
}
