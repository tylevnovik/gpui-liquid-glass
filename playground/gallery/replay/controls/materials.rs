use super::*;

impl Driver<'_> {
    pub(super) fn check_group(&mut self) -> Result<()> {
        self.hit("combine", 1)?;
        ensure!(self.gallery().effects.saved[0]);
        self.hit("combine", 0)?;
        ensure!(self.gallery().effects.page == 3);
        let a = self.at("combine", 0)?;
        let mid = a + (self.at("combine", 1)? - a) * 0.5;
        self.click(mid);
        self.settle();
        ensure!(
            self.gallery().effects.page == 3 && !self.gallery().effects.saved[3],
            "The bridge is not a button"
        );
        self.hit("merge", 0)?;
        self.key("end")?;
        self.settle();
        self.save("example-joined")?;
        let before = self.sample_feedback(mid, 2, 10)?;
        self.key("home")?;
        self.settle();
        ensure!(self.gallery().effects.fusion == 0.);
        let after = self.sample_feedback(mid, 2, 10)?;
        let changed = before
            .iter()
            .zip(after)
            .filter(|(a, b)| a.abs_diff(*b) > 8)
            .count();
        println!("Glass neck changed {changed} samples in the gap");
        if Palette::get(self.cx).glass {
            ensure!(changed > 18, "No optical bridge")
        }
        self.save("example-separated")?;
        self.hit("combine-open", 1)?;
        ensure!(self.gallery().effects.separation > 0.8);
        self.hit("combine", 2)?;
        ensure!(self.gallery().effects.page == 0);
        Ok(())
    }
    pub(super) fn check_effects(&mut self) -> Result<()> {
        self.hit("filter-grid", 1)?;
        ensure!(self.gallery().effects.grid);
        let at = self.at("filter-surface", 0)?;
        for id in ["fx-blur", "fx-chroma", "fx-wash"] {
            self.hit(id, 0)?;
            self.key("home")?;
            self.settle();
            let before = self.sample_feedback(at, 76, 20)?;
            self.key("end")?;
            self.settle();
            let after = self.sample_feedback(at, 76, 20)?;
            let changed = before
                .iter()
                .zip(after)
                .filter(|(a, b)| a.abs_diff(*b) > 5)
                .count();
            println!("{id} changed {changed} channel samples");
            if Palette::get(self.cx).glass {
                ensure!(changed > 100, "No change for {id}")
            }
            if id == "fx-blur" {
                self.save("example-frost")?;
            }
        }
        let s = &self.gallery().effects;
        ensure!(s.blur == 1. && s.chroma == 1. && s.opacity == 1.);
        Ok(())
    }
    pub(super) fn check_viewer(&mut self) -> Result<()> {
        self.hit("large-preview", 1)?;
        ensure!(self.gallery().viewer.current == 1 && self.gallery().viewer.visits == 1);
        let a = self.at("large-preview", 0)?;
        let b = self.at("large-preview", 2)?;
        let out = a - point(px(0.), px(70.));
        for (end, hold, count) in [(b, false, 1), (out, true, 1), (b, true, 2)] {
            self.dispatch(Pointer::Move, a);
            self.draw(0.015);
            self.dispatch(Pointer::Down, a);
            self.draw(0.015);
            if hold {
                self.settle();
                ensure!(self.rect("large-preview-hud", 0)?.size.width > px(190.));
            }
            self.dispatch(Pointer::Drag, end);
            self.draw(0.016);
            if end == b && hold {
                self.settle();
                let hud = self.rect("large-preview-hud", 0)?;
                let button = self.rect("large-preview", 2)?;
                ensure!(
                    hud.bottom() < button.top() || hud.top() > button.bottom(),
                    "Viewer obscures commands"
                );
                self.save("example-viewer")?;
            }
            self.dispatch(Pointer::Up, end);
            self.settle();
            ensure!(
                self.gallery().viewer.visits == count,
                "Incorrect held release count {count}: {}",
                self.gallery().viewer.visits
            );
        }
        ensure!(self.gallery().viewer.current == 2);
        self.hit("large-preview", 4)?;
        ensure!(self.gallery().viewer.visits == 2);
        self.hit("short-hold", 1)?;
        ensure!(self.gallery().viewer.faster);
        Ok(())
    }
    pub(super) fn check_web(&mut self) -> Result<()> {
        self.hit("guide-prev", 0)?;
        ensure!(self.gallery().help.index == 0);
        self.hit("guide-next", 0)?;
        self.hit("try-tip", 0)?;
        ensure!(self.gallery().help.index == 1);
        self.save("example-reader")?;
        self.hit("guide-prev", 0)?;
        ensure!(self.gallery().help.index == 0);
        Ok(())
    }
}
