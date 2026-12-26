//! Deterministic hidden-window workload. Run with --release --features capture.
//! The image pass includes synchronous readback. Neither timing is a display FPS.
use anyhow::{Result, ensure};
use gpui_liquid_glass::{
    Glass, GraphView, Mode, Motion, Optics, Palette, Settings, Tuning, capture,
    gpui::{prelude::*, *},
    graph::{Edge, GraphScene, Node},
    motion::{
        Slide,
        liquid::{Liquid, Target},
    },
    surfaces::{Scene as Field, elevated_lens},
};
use gpui_renderer_d3d11::glass::{self, profile};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Case {
    Field,
    Strips,
    Layers,
    Springs,
    Graph,
    Resize,
}

struct Probe {
    case: Case,
    tick: usize,
    graph: GraphView,
    resting: Vec<(Slide, Liquid)>,
}

impl Probe {
    fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            case: Case::Field,
            tick: 0,
            graph: GraphView::new(cx),
            resting: (0..256).map(|_| Default::default()).collect(),
        }
    }

    fn diagram(&self, p: Palette) -> Div {
        let n = 80;
        let nodes = (0..n)
            .map(|i| Node {
                id: i.to_string(),
                caption: format!("N{i}"),
                tip: format!("Reference {i}"),
                color: p.blue,
                active: i == self.tick % n,
                seed: i == 0,
            })
            .collect();
        let edges = (1..n)
            .flat_map(|i| {
                [
                    Edge(i / 2, i, 0.6, format!("Parent of {i}")),
                    Edge(i, (i + 9) % n, 0.2, format!("Peer of {i}")),
                ]
            })
            .collect();
        let width = if self.case == Case::Resize {
            800. + (self.tick % 5) as f32
        } else {
            800.
        };
        self.graph.build(
            p,
            GraphScene {
                nodes,
                edges,
                width,
                directed: true,
            },
            std::convert::identity,
            |_, _, _| {},
        )
    }
}
impl Render for Probe {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::get(cx);
        let mut root = div().relative().size_full().bg(Field::Grid.background(p));
        match self.case {
            Case::Field => {}
            Case::Graph | Case::Resize => {
                root = root.p(px(40.)).child(self.diagram(p));
            }
            Case::Springs => {
                for (i, (s, lens)) in self.resting.iter_mut().enumerate() {
                    std::hint::black_box(s.width(46., w, cx));
                    std::hint::black_box(lens.frame(
                        Target {
                            center: i as f32,
                            length: 46.,
                            held: false,
                            sideways: 0.,
                        },
                        w,
                        cx,
                    ));
                }
            }
            Case::Strips => {
                // Many non-overlapping sampling regions with ordinary content between them.
                for i in 0..48 {
                    let x = 18.25 + (i % 6) as f32 * 174.;
                    let y = 16.5 + (i / 6) as f32 * 88.;
                    root = root.child(
                        div()
                            .absolute()
                            .left(px(x))
                            .top(px(y))
                            .w(px(137.))
                            .h(px(42.))
                            .rounded(px(17.))
                            .bg(p.material(
                                if i % 2 == 0 {
                                    Glass::ScrollEdge
                                } else {
                                    Glass::Regular
                                },
                                p.sheet_fill(),
                            ))
                            .child(
                                div()
                                    .absolute()
                                    .inset_0()
                                    .m(px(15.))
                                    .rounded_full()
                                    .bg(p.shade(64)),
                            ),
                    );
                }
            }
            Case::Layers => {
                // Overlapping reads must see the earlier layers. Clip at both viewport edges.
                for (i, bg) in [
                    Glass::Sidebar.background(p.dark),
                    glass::effect(20., 1.6),
                    Glass::Frosted.background(p.dark),
                    Glass::Lift.background(p.dark),
                    Glass::Menu.background(p.dark),
                    Glass::menu_label_blur(1.),
                    glass::scroll_edge(2, true),
                ]
                .into_iter()
                .enumerate()
                {
                    let at = i as f32;
                    root = root.child(
                        div()
                            .absolute()
                            .left(px(-22.3 + at * 136.))
                            .top(px(52.7 + at * 87.))
                            .w(px(307.))
                            .h(px(193.))
                            .rounded(px(21.))
                            .bg(bg),
                    );
                }
                root = root.child(
                    div()
                        .absolute()
                        .left(px(368.))
                        .top(px(177.))
                        .size(px(322.))
                        .child(elevated_lens(p, 0.74, 1., 12.)),
                );
            }
        }
        root
    }
}

fn percentiles(samples: &mut [Duration]) -> (u128, u128) {
    samples.sort_unstable();
    let percentile = |p: usize| samples[(samples.len() * p).div_ceil(100) - 1].as_micros();
    (percentile(50), percentile(95))
}

impl Case {
    fn check(self, stats: profile::Frame, scale: f32) -> Result<()> {
        match self {
            Self::Field => ensure!(
                stats.texture_bytes == 0 && stats.copies == 0,
                "Field allocated a backdrop: {stats:?}"
            ),
            Self::Strips => {
                ensure!(
                    stats.copies == 48 && stats.quad_draws < 48,
                    "Expected one copy per strip and shared draws: {stats:?}"
                );
                if scale == 1. {
                    ensure!(
                        stats.copied_bytes <= 2_320_000 && stats.quad_draws <= 10,
                        "Strip cost regression at 100% scaling: {stats:?}"
                    );
                }
            }
            Self::Layers => ensure!(stats.copies == 8, "Lost an overlapping layer: {stats:?}"),
            _ => ensure!(stats.copies == 0, "Unexpected copy in {self:?}"),
        }
        Ok(())
    }
}

fn measure(
    view: &Entity<Probe>,
    out: Option<&std::path::Path>,
    w: &mut Window,
    cx: &mut App,
) -> Result<()> {
    ensure!(
        Palette::get(cx).glass,
        "Enable Windows transparency to measure glass"
    );
    Tuning {
        optics: Optics {
            refraction: 2.,
            blur: 10.,
            dispersion: 2.,
            highlights: 2.,
        },
        ..Default::default()
    }
    .apply(cx);
    let mut now = Instant::now();
    println!(
        "case,draw_p50_us,draw_p95_us,readback_pass_p50_us,readback_pass_p95_us,texture_bytes,copied_bytes,copies,quad_draws"
    );
    for case in [
        Case::Field,
        Case::Strips,
        Case::Layers,
        Case::Springs,
        Case::Graph,
        Case::Resize,
    ] {
        let mut draw = Vec::new();
        let mut readback = Vec::new();
        for tick in 0..110 {
            now += Duration::from_secs_f64(1. / 60.);
            capture::set_frame_time(Some(now));
            w.simulate_next_frame(cx);
            view.update(cx, |v, _| {
                v.case = case;
                v.tick = tick;
            });
            w.refresh();
            let start = Instant::now();
            w.draw(cx).clear(cx);
            let built = start.elapsed();
            let start = Instant::now();
            let image = w.render_to_image()?;
            let painted = start.elapsed();
            if tick >= 10 {
                draw.push(built);
                readback.push(painted);
            }
            if tick == 109
                && let Some(path) = out
            {
                image.save(path.join(format!("{case:?}.png")))?;
            }
        }
        let stats = profile::last_frame();
        case.check(stats, w.scale_factor())?;
        let (d50, d95) = percentiles(&mut draw);
        let (r50, r95) = percentiles(&mut readback);
        println!(
            "{case:?},{d50},{d95},{r50},{r95},{},{},{},{}",
            stats.texture_bytes, stats.copied_bytes, stats.copies, stats.quad_draws
        );
    }
    if std::env::var("GLASS_CHECK_BACKDROP").as_deref() == Ok("1") {
        let pairs = profile::checked_pairs();
        ensure!(pairs.frames >= 660, "Missing comparison frames: {pairs:?}");
        eprintln!("Same-frame validation {pairs:?}. Ignore readback timings in this mode.");
    }
    capture::set_frame_time(None);
    Ok(())
}

#[path = "frame_cost/timers.rs"]
mod timers;

fn main() {
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--timers")) {
        timers::run();
        return;
    }
    let out = std::env::args_os().nth(1).map(PathBuf::from);
    let settings = Settings {
        mode: Mode::Light,
        motion: Motion::Full,
        ..Default::default()
    };
    capture::run(settings, Probe::new, async move |handle, view, cx| {
        if let Some(path) = &out {
            capture::fresh_output(path)?;
        }
        cx.update(|cx| handle.update(cx, |_, w, cx| measure(&view, out.as_deref(), w, cx)))?
    });
}
