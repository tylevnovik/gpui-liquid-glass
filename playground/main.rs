//! A native optical bench. All views use the library as a normal client.
#![cfg_attr(
    all(windows, not(debug_assertions), not(feature = "capture")),
    windows_subsystem = "windows"
)]

use std::sync::Arc;

use gpui_liquid_glass::{
    self as glass, Dialog, Motion, Notice, Palette, Placement, Settings, Tabs, Tuning, appearance,
    components::{bold, col, gap, icon, light::Light, row, rule, text},
    gpui::{
        self,
        assets::IconName as Icon,
        component::{Root, TitleBar},
        prelude::*,
        *,
    },
    surfaces::{Scene, toolbar},
    tool,
};

#[cfg(feature = "capture")]
mod check;
mod gallery;
mod inspector;
mod presets;
mod stage;

const TITLE: &str = "Glass Playground";
const WIDTH: f32 = 1280.;
const HEIGHT: f32 = 800.;

#[derive(Copy, Clone, PartialEq, Eq)]
enum Page {
    Lens,
    Controls,
    Components,
}

struct Playground {
    mark: Arc<RenderImage>,
    page: Page,
    gallery: Entity<gallery::Gallery>,
    stage: stage::Stage,
    light: Light,
    presets: presets::Presets,
    notice: Notice,
    dialog: Dialog<presets::Command>,
    #[cfg(feature = "capture")]
    pointer: Option<(Point<Pixels>, bool)>,
}

impl Playground {
    fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_window_activation(w, |this, w, cx| {
            if !w.is_window_active() {
                this.stage.release(None);
                this.light.point_to(None, cx);
                cx.notify();
            }
        })
        .detach();
        // Rasterize the vector once at up to 3x the header size. The default
        // image decoder would allocate a 2048-square texture for this SVG.
        let renderer = cx.svg_renderer();
        let side = DevicePixels(64);
        let mark = renderer
            .parse_svg(include_bytes!("../assets/gpui-liquid-glass.svg"))
            .and_then(|svg| renderer.render_parsed(&svg, SvgSize::Size(size(side, side))))
            .expect("valid embedded Playground mark");
        Self {
            mark,
            page: Page::Lens,
            gallery: cx.new(|cx| gallery::Gallery::new(w, cx)),
            stage: stage::Stage::new(cx),
            light: Light::default(),
            presets: presets::Presets::new(w, cx),
            notice: Notice::default(),
            dialog: Dialog::default(),
            #[cfg(feature = "capture")]
            pointer: None,
        }
    }

    fn header(&self, p: Palette, w: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pages = Tabs::segments(
            "view",
            p,
            [
                ("Lens", self.page == Page::Lens, Page::Lens),
                ("Controls", self.page == Page::Controls, Page::Controls),
                (
                    "Components",
                    self.page == Page::Components,
                    Page::Components,
                ),
            ],
            false,
            cx.listener(|this, &page: &Page, w, cx| {
                if this.page != page {
                    this.gallery
                        .update(cx, |g, cx| g.activate(page == Page::Components, w, cx));
                    this.light.point_to(None, cx);
                }
                this.stage.release(None);
                this.page = page;
                cx.notify();
            }),
        )
        .in_toolbar();
        let actions = toolbar(p).occlude().child(pages).child(rule(p)).child(
            tool(
                "theme",
                if p.dark { Icon::Sun } else { Icon::Moon },
                "Switch appearance",
                false,
                cx,
            )
            .on_click(|_, w, cx| appearance::flip(w, cx)),
        );
        let brand = toolbar(p)
            .px(px(14.))
            .gap(px(9.))
            .child(img(self.mark.clone()).size(px(21.)).flex_none())
            .child(bold(TITLE, 15., p.ink));
        let controls = row().h_full().flex_1().justify_end();
        #[cfg(windows)]
        let controls = {
            // Over the stage the image determines glyph contrast independently
            // of the theme used by the inspector.
            let mut chrome = p;
            if self.page == Page::Lens {
                chrome.ink = if !p.glass || self.stage.scene == Scene::Grid {
                    0xffffff
                } else {
                    0x091635
                };
            }
            controls.child(glass::components::captions(w.is_maximized(), chrome))
        };
        #[cfg(not(windows))]
        let _ = w;
        let content = row()
            .size_full()
            .child(row().flex_1().pl(px(20.)).child(brand))
            .child(probe("header-actions", actions))
            .child(controls);
        TitleBar::new()
            .window_controls(!cfg!(windows))
            .h(px(68.))
            .pl_0()
            .pr_0()
            .bg(rgba(0))
            .border_color(rgba(0))
            .child(content)
    }

    fn key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        if self.dialog.active() {
            if let Some(accept) = self.dialog.key(e, w, cx) {
                self.answer(accept, w, cx);
            }
        } else if e.keystroke.key == "escape" && self.stage.is_held() {
            self.stage.release(None);
            cx.stop_propagation();
            cx.notify();
        }
    }
}

impl Render for Playground {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::get(cx);
        let s = w.viewport_size();
        let tall = s.height >= px(725.);
        let width = if s.width < px(1050.) { 302. } else { 330. };
        let margin = if tall { 22. } else { 14. };
        let area = size(
            (s.width - px(width + margin)).max(px(410.)),
            s.height.max(px(500.)),
        );
        let lamp = self.light.position(w, cx);
        let mut root = div()
            .size_full()
            .relative()
            .overflow_hidden()
            .bg(p.base())
            .text_color(rgb(p.ink))
            .font_family(appearance::interface_font(cx))
            .on_key_down(cx.listener(Self::key))
            .on_mouse_move(cx.listener(|this, e: &MouseMoveEvent, _, cx| {
                if this.page == Page::Controls {
                    this.light.point_to(Some(e.position), cx);
                } else if this.page == Page::Lens {
                    this.stage.follow(e);
                    cx.notify();
                }
            }))
            .on_mouse_exit(cx.listener(|this, _: &MouseExitEvent, _, cx| {
                this.stage.release(None);
                this.light.point_to(None, cx);
                cx.notify();
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, e: &MouseUpEvent, _, cx| {
                    if this.stage.is_held() {
                        this.stage.release(Some(e.position));
                        cx.notify();
                    }
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.stage.is_held() {
                        this.stage.release(None);
                        cx.notify();
                    }
                }),
            );
        match self.page {
            Page::Lens => {
                root = root
                    .bg(self.stage.scene.background(p))
                    .child(self.stage.render(area, p, w, cx));
            }
            Page::Controls => {
                root = root
                    .child(self.light.backdrop(p, lamp))
                    .child(self.presets_view(area, p, lamp, cx));
            }
            Page::Components => {
                root = root.child(
                    div()
                        .absolute()
                        .top(px(68.))
                        .bottom_0()
                        .left_0()
                        .right_0()
                        .child(self.gallery.clone()),
                );
            }
        }
        root = root
            .when(self.page != Page::Components, |el| {
                let inspector = self.inspector(width, tall, p, cx);
                el.child(
                    div()
                        .absolute()
                        .top(px(68.))
                        .bottom(px(margin))
                        .right(px(margin))
                        .child(inspector),
                )
            })
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top_0()
                    .child(self.header(p, w, cx)),
            )
            .children(
                self.notice
                    .layer(Placement::Bottom, w, cx, |this| &mut this.notice),
            )
            .children(self.dialog.layer(w, cx, Self::answer));
        #[cfg(feature = "capture")]
        if let Some((at, pressed)) = self.pointer {
            root = root.child(check::pointer(at, pressed));
        }
        root
    }
}

// Probe wrappers don't participate in input or change the layout.
fn probe(_id: &'static str, element: impl IntoElement) -> Div {
    let wrap = div().flex_shrink_0().child(element);
    #[cfg(feature = "capture")]
    let wrap = wrap.on_children_prepainted(move |b, _, cx| glass::capture::record(_id, &b, cx));
    wrap
}

fn main() {
    #[cfg(feature = "capture")]
    let capture = check::Capture::from_args();
    #[cfg(feature = "capture")]
    let hidden = capture.is_some();
    #[cfg(not(feature = "capture"))]
    let hidden = false;
    let settings = Settings {
        motion: if hidden { Motion::Full } else { Motion::System },
        mode: if hidden {
            glass::Mode::Light
        } else {
            glass::Mode::System
        },
        ..Settings::default()
    };
    gpui::application()
        .with_assets(gpui::assets::AllAssets)
        .run(move |cx| {
            gpui::init(cx);
            #[cfg(feature = "capture")]
            if hidden {
                cx.set_global(glass::capture::Preview::default());
            }
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();
            let mut options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(WIDTH), px(HEIGHT)),
                    cx,
                ))),
                window_min_size: Some(size(px(880.), px(640.))),
                show: !hidden,
                focus: !hidden,
                ..TitleBar::window_options()
            };
            if let Some(bar) = &mut options.titlebar {
                bar.title = Some(TITLE.into());
            }
            let task = cx.open_window(options, move |w, cx| {
                appearance::install(w, cx, settings);
                let view = cx.new(|cx| Playground::new(w, cx));
                cx.new(|cx| Root::new(view, w, cx).bg(rgba(0)))
            });
            cx.spawn(async move |cx| {
                let _handle = match task.await {
                    Ok(h) => h,
                    Err(err) => {
                        eprintln!("Cannot open Playground: {err:#}");
                        std::process::exit(1);
                    }
                };
                #[cfg(feature = "capture")]
                if let Some(request) = capture {
                    let view = cx.update(|cx| {
                        _handle.update(cx, |root, _, _| {
                            root.view()
                                .clone()
                                .downcast::<Playground>()
                                .expect("Playground")
                        })
                    })?;
                    if let Err(err) = check::run(_handle.into(), view, request, cx).await {
                        eprintln!("Capture failed: {err:#}");
                        std::process::exit(1);
                    }
                    cx.update(|cx| cx.quit());
                    return Ok(());
                }
                cx.update(|cx| cx.activate(true));
                Ok::<_, anyhow::Error>(())
            })
            .detach_and_log_err(cx);
        });
}
