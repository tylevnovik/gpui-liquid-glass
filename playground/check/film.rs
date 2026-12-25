//! A silent, deterministic sequence. The encoder runs after the native frames
//! have been read back, so compression speed cannot change the spring timing.
use super::*;
use std::f32::consts::PI;

struct Take<'a, 'b> {
    driver: &'a mut Driver<'b>,
    frame: usize,
    pos: At,
    pressed: bool,
}
impl Take<'_, '_> {
    fn tick(&mut self, action: Option<Action>, show: bool) -> Result<()> {
        let d = &mut self.driver;
        if let Some(action) = action {
            self.pressed = matches!(action, Action::Down | Action::Drag);
            d.dispatch(action, self.pos);
        }
        d.view.update(d.cx, |view, cx| {
            view.pointer = show.then_some((self.pos, self.pressed));
            cx.notify();
        });
        d.draw(1. / 60.);
        d.save(&format!("frame-{:05}", self.frame))?;
        self.frame += 1;
        if self.frame.is_multiple_of(120) {
            println!("{} native frames", self.frame);
        }
        Ok(())
    }
    fn pause(&mut self, count: usize, show: bool) -> Result<()> {
        for _ in 0..count {
            self.tick(None, show)?;
        }
        Ok(())
    }
    fn glide(&mut self, end: At, frames: usize, arch: f32) -> Result<()> {
        let start = self.pos;
        for i in 1..=frames {
            let t = i as f32 / frames as f32;
            let k = t * t * (3. - 2. * t);
            self.pos = start + (end - start) * k + point(px(0.), px(arch * (k * PI).sin()));
            self.tick(
                Some(if self.pressed {
                    Action::Drag
                } else {
                    Action::Move
                }),
                true,
            )?;
        }
        Ok(())
    }
    fn click(&mut self, name: &str, index: usize, frames: usize, after: usize) -> Result<()> {
        self.glide(self.driver.at(name, index)?, frames, -15.)?;
        self.tick(Some(Action::Down), true)?;
        self.pause(5, true)?;
        self.tick(Some(Action::Up), true)?;
        self.pause(after, true)
    }
    fn rail(&mut self, id: &str, from: f32, near: f32, to: f32) -> Result<()> {
        self.glide(self.driver.on_rail(id, from)?, 27, 16.)?;
        self.tick(Some(Action::Down), true)?;
        self.pause(6, true)?;
        self.glide(self.driver.on_rail(id, near)?, 29, -4.)?;
        self.glide(self.driver.on_rail(id, to)?, 36, 6.)?;
        self.tick(Some(Action::Up), true)?;
        self.pause(11, true)
    }
}

impl Driver<'_> {
    pub(super) fn film(&mut self) -> Result<()> {
        ensure!(
            appearance::current(self.cx).glass,
            "Recording requires Windows transparency"
        );
        let home = self.at("loupe", 0)?;
        let mut take = Take {
            driver: self,
            frame: 0,
            pos: home,
            pressed: false,
        };
        take.pause(10, false)?;
        take.tick(Some(Action::Move), true)?;
        take.pause(5, true)?;
        take.tick(Some(Action::Down), true)?;
        take.pause(6, true)?;
        // Sweep over both rows of type before releasing a long way from rest.
        for i in 1..=87 {
            let t = i as f32 / 87.;
            let k = t * t * (3. - 2. * t);
            take.pos = home
                + point(
                    px(-305. * k + 115. * (k * PI * 2.).sin()),
                    px(-118. * (k * PI * 2.2).sin()),
                );
            take.tick(Some(Action::Drag), true)?;
        }
        take.tick(Some(Action::Up), true)?;
        take.pause(15, true)?;
        take.pause(54, false)?;
        ensure!((take.driver.at("loupe", 0)?.x - home.x).abs() < px(1.));
        println!("Opening loop: {} frames", take.frame);

        take.click("scenes", 3, 27, 17)?;
        take.rail("refraction", 0.5, 0.03, 0.88)?;
        ensure!(Tuning::current(take.driver.cx).optics.refraction > 1.5);
        take.rail("blur", 0.3, 0.94, 0.07)?;
        take.click("shapes", 1, 22, 21)?;
        take.click("shapes", 2, 16, 20)?;
        take.click("scenes", 1, 35, 20)?;
        take.click("view", 1, 31, 16)?;
        ensure!(take.driver.view.read(take.driver.cx).page == Page::Controls);
        take.click("picker", 0, 30, 22)?;
        // The first menu entry is "Custom" after scrubbing the sliders.
        take.click("sheet-options", 4, 27, 25)?;
        ensure!(Tuning::current(take.driver.cx).dynamics.damping == 0.64);
        take.click("modes", 2, 24, 15)?;
        take.click("view", 2, 24, 25)?;
        ensure!(take.driver.view.read(take.driver.cx).page == Page::Components);
        take.click("chart-kind", 1, 20, 22)?;
        take.click("chart-kind", 2, 14, 20)?;
        take.click("heat-row-Noon", 5, 26, 24)?;
        take.click("component-list", gallery::Demo::Table.position(), 30, 19)?;
        take.click("sort", 1, 23, 12)?;
        take.click("route-1", 0, 19, 20)?;
        take.click("table-tabs", 2, 19, 20)?;
        take.click(
            "component-list",
            gallery::Demo::Pagination.position(),
            23,
            17,
        )?;
        take.click("pages", 1, 33, 12)?;
        take.rail("page-slider", 0.01, 0.92, 0.59)?;
        take.click("collapse", 0, 34, 20)?;
        take.click("view", 0, 31, 14)?;
        take.click("shapes", 0, 26, 14)?;
        take.click("scenes", 0, 30, 16)?;
        take.glide(home, 27, -12.)?;
        take.tick(Some(Action::Down), true)?;
        take.glide(home + point(px(-223.), px(111.)), 36, -96.)?;
        take.tick(Some(Action::Up), true)?;
        take.pause(23, true)?;
        take.pause(71, false)?;
        ensure!(Palette::get(take.driver.cx).dark);
        println!("Rendered {} frames at a logical 60 Hz", take.frame);
        Ok(())
    }
}

// Each cut enters a page through the sidebar and waits for it to settle.
// Keep every intermediate frame of the actual interaction, including release.
impl Take<'_, '_> {
    fn cut(&mut self, page: gallery::Demo, start: &str) -> Result<()> {
        self.driver.demo(page)?;
        self.pos = self.driver.at(start, 0)? + point(px(-128.), px(38.));
        self.driver.dispatch(Action::Move, self.pos);
        self.pause(14, false)?;
        println!("Cut {page:?} at frame {}", self.frame);
        Ok(())
    }
    fn grab(&mut self, id: &str) -> Result<()> {
        self.glide(self.driver.at(id, 0)?, 24, -9.)?;
        self.tick(Some(Action::Down), true)?;
        self.pause(7, true)
    }
    fn release(&mut self) -> Result<()> {
        self.tick(Some(Action::Up), true)?;
        self.pause(17, true)?;
        self.pause(21, false)
    }
}

impl Driver<'_> {
    pub(super) fn component_film(&mut self) -> Result<()> {
        use gallery::Demo;
        ensure!(
            Palette::get(self.cx).glass,
            "Recording requires Windows transparency"
        );
        self.settle();
        self.click(self.at("view", 2)?);
        self.settle();
        let mut take = Take {
            driver: self,
            frame: 0,
            pos: At::default(),
            pressed: false,
        };
        take.cut(Demo::Group, "merge")?;
        take.rail("separation", 0.18, 0.96, 0.09)?;
        take.click("combine", 1, 23, 21)?;
        take.click("combine", 2, 18, 25)?;
        take.pause(13, false)?;

        take.cut(Demo::Tabs, "destinations")?;
        take.grab("destinations")?;
        take.glide(take.driver.at("destinations", 3)?, 34, -7.)?;
        take.glide(take.driver.at("destinations", 1)?, 22, 4.)?;
        take.release()?;

        take.cut(Demo::Picker, "latency-picker")?;
        let bars = take.driver.rect("latency-bars", 0)?;
        take.click("latency-picker", 0, 23, 26)?;
        take.click("sheet-options", 1, 30, 32)?;
        ensure!(bars == take.driver.rect("latency-bars", 0)?);
        take.click("latency-help", 0, 34, 35)?;
        take.pause(11, false)?;
        take.driver.key("escape")?;
        take.driver.settle();

        appearance::set_mode(glass::Mode::Dark, take.driver.w, take.driver.cx);
        take.driver.settle();
        take.cut(Demo::Colors, "start-ink")?;
        take.click("start-ink", 0, 22, 19)?;
        take.click("color-mode", 1, 23, 16)?;
        let spectrum = take.driver.rect("start-ink-spectrum", 0)?;
        let mid = spectrum.center();
        let delta = point(spectrum.size.width * 0.35, spectrum.size.height * 0.21);
        take.grab("start-ink-spectrum")?;
        take.glide(mid + delta, 29, -24.)?;
        take.glide(mid - delta, 34, 23.)?;
        take.release()?;
        take.driver.key("escape")?;
        take.driver.settle();

        take.cut(Demo::Sheets, "edit-sheet")?;
        take.click("edit-sheet", 0, 22, 29)?;
        take.click("print-copies", 2, 21, 14)?;
        take.grab("print")?;
        take.glide(point(take.pos.x, px(76.)), 32, -9.)?;
        take.release()?;
        take.click("print-head", 2, 29, 26)?;

        take.cut(Demo::Inspector, "show-inspector")?;
        take.click("show-inspector", 0, 24, 23)?;
        take.grab("photo-inspector")?;
        let end = take.pos + point(px(-146.), px(124.));
        take.glide(end, 35, 28.)?;
        take.release()?;
        ensure!(take.driver.at("photo-inspector", 0)? == end);
        take.click("inspected-photo", 2, 30, 23)?;
        take.click("photo-stars", 3, 32, 28)?;
        take.pause(41, false)?;
        println!(
            "Rendered {} component frames at a logical 60 Hz",
            take.frame
        );
        Ok(())
    }
}
