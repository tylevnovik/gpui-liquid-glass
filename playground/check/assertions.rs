use super::*;
use stage::Shape;

impl Driver<'_> {
    fn inspector_bounds(&self) -> Result<()> {
        let screen = self.w.viewport_size();
        let b = &self.cx.global::<Preview>().rects["inspector"];
        ensure!(b.len() >= 12);
        for r in b {
            ensure!(
                r.left() >= px(0.)
                    && r.right() <= screen.width
                    && r.bottom() <= screen.height
                    && r.top() >= px(0.),
                "Clipped inspector control {r:?} at {screen:?}"
            );
        }
        for pair in b.windows(2) {
            ensure!(
                pair[1].top() >= pair[0].bottom() - px(0.6),
                "Overlapping controls {pair:?}"
            );
        }
        Ok(())
    }

    fn optics(&mut self) -> Result<()> {
        let original = Tuning::current(self.cx);
        let b = self.rect("loupe", 0)?;
        let picture = self.w.render_to_image()?;
        let scale = self.w.scale_factor();
        let inset = |v: Pixels| (f32::from(v) * scale).round() as u32;
        let x = inset(b.left())..inset(b.right()).min(picture.width());
        let y = inset(b.top())..inset(b.bottom()).min(picture.height());
        for (id, value) in [
            ("refraction", 0.),
            ("blur", 10.),
            ("highlights", 0.),
            ("dispersion", 0.),
        ] {
            let mut next = original;
            match id {
                "refraction" => next.optics.refraction = value,
                "blur" => next.optics.blur = value,
                "highlights" => next.optics.highlights = value,
                _ => next.optics.dispersion = value,
            }
            next.apply(self.cx);
            self.draw(0.025);
            let changed = self.w.render_to_image()?;
            let mut count = 0usize;
            for row in y.clone() {
                for col in x.clone() {
                    let a = picture.get_pixel(col, row);
                    let b = changed.get_pixel(col, row);
                    if (0..3).any(|i| a[i].abs_diff(b[i]) >= 3) {
                        count += 1;
                    }
                }
            }
            println!("{id} changed {count} pixels inside the lens");
            ensure!(count > 60, "No measurable effect for {id}");
        }
        original.apply(self.cx);
        self.draw(0.016);
        Ok(())
    }

    pub(super) fn verify(&mut self) -> Result<()> {
        ensure!(
            appearance::current(self.cx).glass,
            "Verification requires system transparency and D3D11"
        );
        self.inspector_bounds()?;
        self.save("light")?;
        let home = self.at("loupe", 0)?;
        self.dispatch(Action::Move, home);
        self.dispatch(Action::Down, home);
        self.draw(0.016);
        ensure!(
            self.view.read(self.cx).stage.is_held(),
            "Lens did not capture"
        );
        let end = home - point(px(226.), px(55.));
        for i in 1..=22 {
            self.dispatch(Action::Drag, home + (end - home) * (i as f32 / 22.));
            self.draw(1. / 60.);
        }
        self.save("held")?;
        ensure!(self.at("loupe", 0)?.x < home.x - px(150.));
        self.dispatch(Action::Up, end);
        self.draw(0.016);
        ensure!(!self.view.read(self.cx).stage.is_held(), "Missed release");
        let mut overshoot = 0.;
        for _ in 0..75 {
            self.draw(1. / 60.);
            overshoot = f32::max(overshoot, f32::from(self.at("loupe", 0)?.x - home.x));
        }
        println!("Lens overshoot {overshoot:.2} logical pixels");
        ensure!(overshoot > 1. && (self.at("loupe", 0)?.x - home.x).abs() < px(1.));
        self.click(self.at("scenes", 3)?);
        self.settle();
        ensure!(
            self.view.read(self.cx).stage.scene == Scene::Grid,
            "Scene selection failed"
        );
        self.save("grid")?;
        self.optics()?;
        self.click(self.at("shapes", 1)?);
        self.settle();
        ensure!(
            self.view.read(self.cx).stage.shape == Shape::Tile,
            "Wrong shape"
        );
        self.save("tile")?;
        self.key("left")?;
        ensure!(
            self.view.read(self.cx).stage.shape == Shape::Circle,
            "Shape group ignored the keyboard"
        );
        self.key("end")?;
        ensure!(
            self.view.read(self.cx).stage.shape == Shape::Capsule,
            "End did not select the last segment"
        );
        self.key("home")?;
        self.click(self.at("shapes", 2)?);
        self.click(self.at("scenes", 1)?);
        self.settle();
        ensure!(self.view.read(self.cx).stage.shape == Shape::Capsule);
        self.save("sunset")?;
        let grab = self.on_rail("refraction", 0.5)?;
        self.dispatch(Action::Move, grab);
        self.dispatch(Action::Down, grab);
        self.draw(0.016);
        self.dispatch(Action::Drag, self.on_rail("refraction", 0.90)?);
        self.draw(0.04);
        ensure!(
            Tuning::current(self.cx).optics.refraction > 1.65,
            "Slider did not scrub"
        );
        self.save("scrub")?;
        self.key("escape")?;
        ensure!(
            Tuning::current(self.cx).optics.refraction == 1.,
            "Escape did not roll back"
        );
        self.dispatch(Action::Up, grab);
        self.draw(0.016);
        self.click(self.on_rail("blur", 0.81)?);
        ensure!(Tuning::current(self.cx).optics.blur > 7.);
        self.key("home")?;
        ensure!(Tuning::current(self.cx).optics.blur == 0.);
        self.key("right")?;
        ensure!(Tuning::current(self.cx).optics.blur > 0.);
        self.click(self.at("reset-button", 0)?);
        self.settle();
        ensure!(self.view.read(self.cx).dialog.active(), "No reset dialog");
        self.save("dialog")?;
        self.key("escape")?;
        self.settle();
        ensure!(
            !self.view.read(self.cx).dialog.active()
                && Tuning::current(self.cx) != Tuning::default(),
            "Reset cancellation failed"
        );
        self.click(self.at("reset-button", 0)?);
        self.settle();
        self.click(self.at("dialog-actions", 1)?);
        self.draw(0.5);
        ensure!(
            Tuning::current(self.cx) == Tuning::default(),
            "Reset did not commit"
        );
        self.save("notice")?;
        self.settle();
        self.click(self.at("view", 1)?);
        self.settle();
        ensure!(
            self.view.read(self.cx).page == Page::Controls,
            "Controls page missing"
        );
        self.gallery_frames(false)?;
        self.click(self.at("view", 1)?);
        self.settle();
        self.save("controls")?;
        self.check_long_picker()?;
        let card = self.rect("preset-card", 0)?;
        self.click(self.at("picker", 0)?);
        self.settle();
        self.save("menu")?;
        ensure!(
            self.rect("preset-card", 0)? == card,
            "Menu shifted document"
        );
        self.click(self.at("sheet-options", 3)?);
        self.draw(0.055);
        self.save("closing")?;
        self.settle();
        ensure!(
            Tuning::current(self.cx).dynamics.damping == 0.64,
            "Preset did not change"
        );
        self.click(self.at("modes", 2)?);
        self.settle();
        ensure!(Palette::get(self.cx).dark, "Dark mode unavailable");
        self.save("controls-dark")?;
        self.click(self.at("view", 0)?);
        self.click(self.at("shapes", 0)?);
        self.click(self.at("scenes", 0)?);
        self.settle();
        self.save("dark")?;
        self.click(self.at("animate", 1)?);
        ensure!(self.cx.reduce_motion(), "Motion switch failed");
        self.key("space")?;
        ensure!(!self.cx.reduce_motion(), "Space did not turn motion on");
        self.key("space")?;
        ensure!(self.cx.reduce_motion(), "Space did not turn motion off");
        self.click(self.at("shapes", 2)?);
        ensure!(
            self.rect("loupe", 0)?.size.width > self.rect("loupe", 0)?.size.height * 1.8,
            "Reduced motion did not snap"
        );
        self.click(self.at("view", 1)?);
        self.click(self.at("material", 1)?);
        self.settle();
        ensure!(!Palette::get(self.cx).glass);
        self.save("solid")?;
        self.click(self.at("material", 1)?);
        self.click(self.at("view", 0)?);
        self.settle();
        ensure!(Palette::get(self.cx).glass);
        println!(
            "Verified lens, four optical parameters, rails, keyboard, menus, dialog, notification, dark theme, reduced motion and solid fallback"
        );
        Ok(())
    }
    pub(super) fn compact(&mut self) -> Result<()> {
        self.draw(0.);
        self.draw(0.016);
        let screen = self.w.viewport_size();
        ensure!(
            screen.width <= px(885.) && screen.height <= px(645.),
            "Unexpected compact size {screen:?}"
        );
        self.inspector_bounds()?;
        self.save("compact")?;
        self.click(self.at("view", 1)?);
        self.settle();
        self.save("compact-controls")?;
        self.gallery_frames(true)?;
        Ok(())
    }
}
