use super::*;

impl Driver<'_> {
    pub(super) fn check_buttons(&mut self) -> Result<()> {
        self.hit("tone-prominent", 0)?;
        ensure!(self.gallery().basic.last == Some("Share"));
        self.hit("tone-disabled", 0)?;
        ensure!(self.gallery().basic.last == Some("Share"));
        self.hit("busy-button", 0)?;
        self.hit("tone-plain", 0)?;
        ensure!(self.gallery().basic.busy && self.gallery().basic.last == Some("Share"));
        Ok(())
    }
    pub(super) fn check_stepper(&mut self) -> Result<()> {
        self.hit("copies", 2)?;
        ensure!(self.gallery().basic.copies == 3);
        self.key("shift-up")?;
        ensure!(self.gallery().basic.copies == 13, "Fast step failed");
        self.hit("copies", 0)?;
        ensure!(self.gallery().basic.copies == 12);
        self.hit("rating", 4)?;
        ensure!(self.gallery().basic.stars == 5);
        self.key("left")?;
        ensure!(self.gallery().basic.stars == 4);
        self.hit("rating", 3)?;
        ensure!(self.gallery().basic.stars == 0);
        Ok(())
    }
    pub(super) fn check_progress(&mut self) -> Result<()> {
        self.hit("toggle-transfer", 0)?;
        ensure!(self.gallery().basic.progress > 0.62);
        self.hit("toggle-transfer", 0)?;
        ensure!(self.gallery().basic.started.is_none());
        self.hit("unknown", 0)?;
        ensure!(self.gallery().basic.unknown);
        self.save("example-progress")?;
        Ok(())
    }
    pub(super) fn check_segments(&mut self) -> Result<()> {
        let a = self.at("visit-period", 1)?;
        let b = self.at("visit-period", 2)?;
        self.dispatch(Pointer::Down, a);
        self.draw(0.03);
        self.dispatch(Pointer::Drag, b);
        self.draw(0.09);
        self.key("escape")?;
        self.dispatch(Pointer::Up, b);
        self.settle();
        ensure!(self.gallery().selection.period == 1);
        let last = self.rect("visit-period", 2)?;
        self.click(point(last.left(), last.center().y));
        self.settle();
        ensure!(
            self.gallery().selection.period == 2,
            "A joined edge went to the previous tab"
        );
        self.hit("visit-view", 2)?;
        self.hit("lock-period", 1)?;
        self.hit("visit-view", 0)?;
        self.hit("visit-period", 0)?;
        let s = &self.gallery().selection;
        ensure!(
            s.period == 2 && s.mode == 2 && s.lock,
            "Locked segment activated"
        );
        self.save("example-locked")?;
        Ok(())
    }
    pub(super) fn check_switches(&mut self) -> Result<()> {
        let rail = self.rect("volume-slider", 0)?;
        let initial = self.gallery().selection.level;
        let thumb = self.on_rail("volume-slider", initial)?;
        self.click(thumb + point(px(9.), px(0.)));
        self.settle();
        ensure!(
            self.gallery().selection.level == initial,
            "A stationary grab changed the slider"
        );
        let a = rail.center();
        let b = point(rail.right() - px(12.), a.y);
        self.dispatch(Pointer::Down, a);
        self.draw(0.03);
        self.dispatch(Pointer::Drag, b);
        self.draw(0.12);
        ensure!(self.gallery().selection.level > 0.9);
        self.key("escape")?;
        self.dispatch(Pointer::Up, b);
        self.settle();
        ensure!((self.gallery().selection.level - 0.65).abs() < 0.001);
        self.hit("volume-slider", 0)?;
        self.key("right")?;
        self.hit("volume-mute", 1)?;
        ensure!(
            self.gallery().selection.muted && (self.gallery().selection.level - 0.55).abs() < 0.01
        );
        Ok(())
    }
    pub(super) fn check_labels(&mut self) -> Result<()> {
        let body = self.rect("trail-content", 0)?;
        self.hit("label-size", 3)?;
        self.hit("label-center", 1)?;
        ensure!(self.gallery().labels.center && self.gallery().labels.size == 3);
        let large = self.rect("trail-content", 0)?;
        ensure!(large.size.height > body.size.height);
        self.save("example-reading-size")?;
        self.hit("label-limit", 1)?;
        ensure!(
            self.gallery().labels.limit
                && self.rect("trail-content", 0)?.size.height < large.size.height
        );
        Ok(())
    }
    pub(super) fn check_lockups(&mut self) -> Result<()> {
        let fixed = self.rect("posters", 0)?;
        let center = self.at("posters", 1)?;
        self.dispatch(Pointer::Move, center);
        self.draw(0.04);
        self.settle();
        ensure!(self.rect("posters", 0)? == fixed && self.gallery().labels.artwork == 0);
        self.hit("posters", 1)?;
        ensure!(self.gallery().labels.artwork == 1);
        self.key("tab")?;
        self.key("enter")?;
        self.settle();
        ensure!(self.gallery().labels.artwork == 2);
        self.save("example-lockups")?;
        self.hit("album-captions", 1)?;
        ensure!(self.gallery().labels.short);
        Ok(())
    }
}
