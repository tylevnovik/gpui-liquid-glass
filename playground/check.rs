//! Native window verification. All pointer and key sequences go through GPUI.
//! Named output paths are supplied explicitly. No desktop capture or input injection.
use super::*;
use anyhow::{Context as _, Result, ensure};
use glass::capture::{self, Preview};
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

mod assertions;
mod film;
mod renderer;

pub enum Capture {
    Snapshot(PathBuf),
    Verify(PathBuf),
    Gallery(PathBuf),
    Tour(PathBuf),
    Film(PathBuf),
    ComponentFilm(PathBuf),
}
impl Capture {
    pub fn from_args() -> Option<Self> {
        let mut args = std::env::args_os().skip(1);
        let command = args.next();
        let mut output = || {
            args.next()
                .map(PathBuf::from)
                .expect("Pass an output directory after the option")
        };
        match command.as_deref().and_then(|s| s.to_str()) {
            Some("--tour") => Some(Self::Tour(output())),
            Some("--gallery") => Some(Self::Gallery(output())),
            Some("--verify") => Some(Self::Verify(output())),
            Some("--component-film") => Some(Self::ComponentFilm(output())),
            Some("--film") => Some(Self::Film(output())),
            _ => std::env::var_os("GLASS_SNAPSHOT").map(|p| Self::Snapshot(p.into())),
        }
    }
}
pub async fn run(
    handle: AnyWindowHandle,
    view: Entity<Playground>,
    request: Capture,
    cx: &mut AsyncApp,
) -> Result<()> {
    if let Capture::Snapshot(path) = request {
        return capture::save_window_at(handle, path, (WIDTH, HEIGHT), cx).await;
    }
    if matches!(request, Capture::Verify(_)) {
        renderer::verify(cx).await?;
    }
    let ready = |cx: &mut AsyncApp| cx.update(|cx| view.read(cx).gallery.read(cx).artwork_ready());
    for _ in 0..200 {
        if ready(cx) {
            break;
        }
        cx.background_executor()
            .timer(Duration::from_millis(50))
            .await;
    }
    ensure!(
        ready(cx),
        "The image view did not load its embedded artwork"
    );
    let tour = matches!(request, Capture::Tour(_));
    let components = matches!(request, Capture::ComponentFilm(_));
    let gallery = matches!(request, Capture::Gallery(_));
    // A development-only second pass over the same controls without backdrop reads.
    let solid = (gallery || tour) && std::env::var_os("GLASS_SOLID").is_some();
    let (dir, movie) = match request {
        Capture::Tour(dir) | Capture::Gallery(dir) => (dir, false),
        Capture::Verify(dir) => (dir, false),
        Capture::Film(dir) | Capture::ComponentFilm(dir) => (dir, true),
        _ => unreachable!(),
    };
    std::fs::create_dir_all(&dir)?;
    capture::resize(handle, (WIDTH, HEIGHT), cx).await?;
    let start = Instant::now() + Duration::from_secs(1);
    cx.update(|cx| {
        handle.update(cx, |_, w, cx| {
            let mut driver = Driver {
                w,
                cx,
                view: &view,
                out: &dir,
                now: start,
            };
            if solid {
                appearance::set_material(glass::Surface::Solid, driver.w, driver.cx);
                ensure!(!Palette::get(driver.cx).glass);
            }
            driver.draw(0.);
            driver.draw(0.2);
            if components {
                driver.component_film()
            } else if movie {
                driver.film()
            } else if tour {
                driver.tour(false)
            } else if gallery {
                driver.gallery_frames(false)
            } else {
                driver.verify()
            }
        })
    })??;
    let web_tour = tour
        && std::env::var("GLASS_TOUR")
            .unwrap_or_default()
            .split(',')
            .any(|word| "web view".contains(&word.trim().to_lowercase()));
    if (!movie && !gallery && !tour) || web_tour {
        let mut phase = 0;
        let deadline = Instant::now() + Duration::from_secs(20);
        for tick in 0u64.. {
            let done = cx.update(|cx| {
                handle.update(cx, |_, w, cx| {
                    let mut d = Driver {
                        w,
                        cx,
                        view: &view,
                        out: &dir,
                        now: start + Duration::from_secs(1680) + Duration::from_millis(40 * tick),
                    };
                    d.web_step(&mut phase)
                })
            })??;
            if done {
                break;
            }
            ensure!(
                Instant::now() < deadline,
                "Web reader timed out in step {phase}"
            );
            cx.background_executor()
                .timer(Duration::from_millis(40))
                .await;
        }
    }
    if !movie && !tour {
        // Each update is a real transaction. Input observers and IME
        // submission events run between steps, as they do with a user.
        for phase in 0..=11 {
            cx.update(|cx| {
                handle.update(cx, |_, w, cx| {
                    let mut d = Driver {
                        w,
                        cx,
                        view: &view,
                        out: &dir,
                        now: start + Duration::from_secs(1800 + phase * 24),
                    };
                    d.draw(0.02);
                    d.gallery_input(phase)
                })
            })??;
        }
    }
    if !movie {
        capture::resize(handle, (880., 640.), cx).await?;
        cx.update(|cx| {
            handle.update(cx, |_, w, cx| {
                let mut driver = Driver {
                    w,
                    cx,
                    view: &view,
                    out: &dir,
                    now: start + Duration::from_secs(2500),
                };
                if tour {
                    driver.tour(true)
                } else if gallery {
                    appearance::set_mode(glass::Mode::Dark, driver.w, driver.cx);
                    appearance::set_motion(Motion::Reduced, driver.w, driver.cx);
                    if solid {
                        ensure!(!Palette::get(driver.cx).glass)
                    }
                    driver.draw(0.);
                    driver.gallery_frames(true)
                } else {
                    driver.compact()
                }
            })
        })??;
    }
    capture::set_frame_time(None);
    #[cfg(windows)]
    if std::env::var("GLASS_CHECK_BACKDROP").as_deref() == Ok("1") {
        let pairs = gpui_renderer_d3d11::glass::profile::checked_pairs();
        ensure!(pairs.frames > 0, "No paired renderer checks ran");
        println!(
            "Verified {} pixel-identical pairs against separate backdrop draws",
            pairs.frames
        );
        println!(
            "Backdrop bytes {} -> {}, quad draws {} -> {}",
            pairs.reference_bytes, pairs.actual_bytes, pairs.reference_draws, pairs.actual_draws
        );
        ensure!(
            pairs.actual_bytes <= pairs.reference_bytes
                && pairs.actual_draws <= pairs.reference_draws,
            "The optimized pass costs more than the unbatched reference"
        );
    }
    println!("Native checks finished in {}", dir.display());
    Ok(())
}

type At = Point<Pixels>;
use glass::capture::Pointer as Action;

pub(crate) struct Driver<'a> {
    pub(crate) w: &'a mut Window,
    pub(crate) cx: &'a mut App,
    pub(crate) view: &'a Entity<Playground>,
    out: &'a Path,
    now: Instant,
}

impl Driver<'_> {
    pub(crate) fn draw(&mut self, seconds: f64) {
        self.now += Duration::from_secs_f64(seconds);
        capture::set_frame_time(Some(self.now));
        self.w.refresh();
        self.w.draw(self.cx).clear(self.cx);
    }
    pub(crate) fn rect(&self, id: &str, index: usize) -> Result<Bounds<Pixels>> {
        self.cx
            .global::<Preview>()
            .rects
            .get(id)
            .and_then(|b| b.get(index).copied())
            .with_context(|| format!("Missing control {id} at {index}"))
    }
    pub(crate) fn at(&self, id: &str, index: usize) -> Result<At> {
        Ok(self.rect(id, index)?.center())
    }
    pub(crate) fn on_rail(&self, id: &str, fraction: f32) -> Result<At> {
        let b = self.rect(id, 0)?;
        Ok(point(
            b.left() + px(15.) + (b.size.width - px(30.)) * fraction,
            b.center().y,
        ))
    }
    pub(crate) fn dispatch(&mut self, action: Action, position: At) {
        action.dispatch(position, self.w, self.cx);
    }
    pub(crate) fn key(&mut self, key: &'static str) -> Result<()> {
        self.w.dispatch_event(
            PlatformInput::KeyDown(KeyDownEvent {
                keystroke: Keystroke::parse(key)?,
                is_held: false,
                prefer_character_input: false,
            }),
            self.cx,
        );
        self.draw(0.016);
        self.w.dispatch_event(
            PlatformInput::KeyUp(KeyUpEvent {
                keystroke: Keystroke::parse(key)?,
            }),
            self.cx,
        );
        self.draw(0.016);
        Ok(())
    }
    pub(crate) fn click(&mut self, at: At) {
        for action in [Action::Move, Action::Down, Action::Up] {
            self.dispatch(action, at);
            self.draw(0.018);
        }
    }
    pub(crate) fn settle(&mut self) {
        for _ in 0..8 {
            self.draw(0.15);
        }
    }
    pub(crate) fn save(&self, name: &str) -> Result<()> {
        let frame = self.w.render_to_image()?;
        ensure!(
            frame.width() > 600 && frame.height() > 400,
            "Empty native frame"
        );
        frame.save(self.out.join(format!("{name}.png")))?;
        Ok(())
    }
}

/// A small dot makes the contact position visible in silent recordings.
pub fn pointer(at: At, pressed: bool) -> Div {
    let d = if pressed { 14. } else { 19. };
    div()
        .absolute()
        .left(at.x - px(d / 2.))
        .top(at.y - px(d / 2.))
        .size(px(d))
        .rounded_full()
        .border_2()
        .border_color(rgb(0xffffff))
        .shadow_md()
        .bg(if pressed {
            rgba(0x007affec)
        } else {
            rgba(0x192648cc)
        })
}
