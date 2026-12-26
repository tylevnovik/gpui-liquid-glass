use super::*;

impl Driver<'_> {
    pub(super) fn check_alerts(&mut self) -> Result<()> {
        self.hit("ask-delete", 0)?;
        ensure!(self.gallery().panels.alert.active());
        self.save("example-alert")?;
        self.key("enter")?;
        ensure!(
            self.gallery().panels.alert.active(),
            "Unfocused alert auto-accepted"
        );
        self.key("escape")?;
        self.settle();
        ensure!(!self.gallery().panels.alert.active() && !self.gallery().panels.deleted);
        self.hit("ask-delete", 0)?;
        self.hit("dialog-actions", 0)?;
        ensure!(!self.gallery().panels.deleted);
        self.hit("ask-delete", 0)?;
        self.key("right")?;
        self.key("enter")?;
        ensure!(self.gallery().panels.deleted);
        for i in 0..4 {
            self.hit("notices", i)?;
        }
        ensure!(self.gallery().notice.failure().is_some());
        self.save("example-notice-error")?;
        self.hit("notice-parts", 2)?;
        ensure!(!self.gallery().notice.dismissible());
        Ok(())
    }
    pub(super) fn check_sheets(&mut self) -> Result<()> {
        use glass::Detent::*;
        self.hit("edit-sheet", 0)?;
        ensure!(self.gallery().panels.level == Some(Medium));
        self.save("example-medium")?;
        let shortcut = self.at("print-end", 0)?;
        self.hit("print-end", 0)?;
        let scroll = self.gallery().panels.print_scroll.clone();
        ensure!(
            scroll.offset().y < px(-1.)
                && (scroll.offset().y + scroll.max_offset().y).abs() < px(1.),
            "The sheet should have scrolled to the last page"
        );
        ensure!(
            self.at("print-end", 0)? == shortcut,
            "Header moved with body"
        );
        self.save("example-last-page")?;
        self.hit("print-top", 0)?;
        ensure!(
            scroll.offset().y == px(0.),
            "Options link should return to the top"
        );
        self.hit("print-copies", 2)?;
        ensure!(
            self.gallery().panels.draft == 1,
            "Stepper in sheet did not respond"
        );
        self.hit("include-notes", 1)?;
        self.hit("print-end", 0)?;
        let grab = self.at("print", 0)?;
        let top = point(grab.x, px(76.));
        for (event, at) in [
            (Pointer::Down, grab),
            (Pointer::Drag, top),
            (Pointer::Up, top),
        ] {
            self.dispatch(event, at);
            self.draw(0.05);
        }
        self.settle();
        ensure!(
            self.gallery().panels.level == Some(Large),
            "Drag to large detent failed"
        );
        self.save("example-large")?;
        self.key("down")?;
        self.settle();
        ensure!(self.gallery().panels.level == Some(Medium));
        self.key("escape")?;
        self.settle();
        ensure!(
            self.gallery().panels.level.is_none()
                && self.gallery().panels.saved == 0
                && !self.gallery().panels.private
        );
        self.key("space")?;
        self.settle();
        ensure!(
            self.gallery().panels.level == Some(Medium),
            "Focus was not restored to source"
        );
        ensure!(
            scroll.offset().y == px(0.),
            "Reopening should reset the draft's scroll"
        );
        self.hit("print-copies", 2)?;
        self.hit("print-head", 2)?;
        ensure!(self.gallery().panels.saved == 1 && self.gallery().panels.level.is_none());
        self.hit("edit-sheet", 0)?;
        let grab = self.at("print", 0)?;
        let down = grab + point(px(0.), px(211.));
        for (event, at) in [
            (Pointer::Down, grab),
            (Pointer::Drag, down),
            (Pointer::Up, down),
        ] {
            self.dispatch(event, at);
            self.draw(0.05);
        }
        self.settle();
        ensure!(
            self.gallery().panels.level.is_none(),
            "Sheet should dismiss below the threshold"
        );
        Ok(())
    }
    pub(super) fn check_actions(&mut self) -> Result<()> {
        self.hit("draft-trigger", 0)?;
        ensure!(self.gallery().shares.options);
        self.save("example-actions")?;
        self.hit("draft-actions", 0)?;
        ensure!(!self.gallery().shares.options && self.gallery().shares.pinned);
        self.hit("draft-trigger", 0)?;
        self.hit("draft-actions-cancel", 0)?;
        ensure!(!self.gallery().shares.options && !self.gallery().shares.archived);
        self.hit("draft-trigger", 0)?;
        self.click(point(px(122.), px(244.)));
        self.settle();
        ensure!(
            !self.gallery().shares.options && self.gallery().current == Demo::Actions,
            "Dismissal leaked through to the sidebar"
        );
        self.hit("draft-trigger", 0)?;
        self.key("tab")?;
        self.key("shift-tab")?;
        self.key("tab")?;
        self.key("shift-tab")?;
        self.key("enter")?;
        self.settle();
        ensure!(
            !self.gallery().shares.options && !self.gallery().shares.deleted,
            "Reverse Tab did not reach cancel"
        );
        self.hit("draft-trigger", 0)?;
        self.hit("draft-actions", 2)?;
        ensure!(self.gallery().shares.deleted);
        Ok(())
    }
    pub(super) fn check_activity(&mut self) -> Result<()> {
        self.hit("share-trigger", 0)?;
        self.save("example-share")?;
        self.hit("activities-destinations", 1)?;
        ensure!(
            self.gallery().shares.saved == [false, true, false] && !self.gallery().shares.sharing
        );
        self.hit("share-trigger", 0)?;
        self.hit("activities-commands", 1)?;
        ensure!(self.gallery().shares.favorite);
        self.hit("share-trigger", 0)?;
        self.key("escape")?;
        self.settle();
        ensure!(!self.gallery().shares.sharing);
        Ok(())
    }
    pub(super) fn check_context(&mut self) -> Result<()> {
        self.secondary("entry-commands")?;
        self.save("example-context")?;
        self.hit("entry-commands-items", 0)?;
        ensure!(self.gallery().commands.pin);
        self.key("shift-f10")?;
        self.settle();
        self.hit("entry-commands-items", 2)?;
        self.save("example-submenu")?;
        self.key("down")?;
        self.key("enter")?;
        self.settle();
        ensure!(self.gallery().commands.place == 1);
        self.hit("entry-more", 0)?;
        self.hit("entry-more-items", 1)?;
        ensure!(self.gallery().commands.copies == 1);
        self.secondary("entry-commands")?;
        self.key("end")?;
        self.key("escape")?;
        self.settle();
        ensure!(!self.gallery().commands.trashed);
        self.secondary("entry-commands")?;
        self.hit("entry-commands-items", 3)?;
        ensure!(self.gallery().commands.trashed);
        self.hit("restore-entry", 0)?;
        ensure!(!self.gallery().commands.trashed);
        Ok(())
    }
    pub(super) fn check_bar_menu(&mut self) -> Result<()> {
        self.hit("notebook-bar", 1)?;
        self.save("example-unavailable")?;
        self.hit("notebook-bar-items", 1)?;
        self.key("enter")?;
        self.settle();
        ensure!(self.gallery().menu_bar.pages.is_empty());
        self.key("left")?;
        self.settle();
        self.key("enter")?;
        self.settle();
        ensure!(self.gallery().menu_bar.pages == [1]);
        self.hit("notebook-bar", 0)?;
        let at = self.at("notebook-bar", 2)?;
        self.dispatch(Pointer::Move, at);
        self.settle();
        self.key("down")?;
        self.key("right")?;
        self.settle();
        self.save("example-menu-bar")?;
        self.hit("notebook-bar-items", 2)?;
        ensure!(self.gallery().menu_bar.cover == 2);
        self.hit("notebook-bar", 1)?;
        self.key("enter")?;
        self.settle();
        ensure!(self.gallery().menu_bar.pages.is_empty());
        self.hit("notebook-bar", 1)?;
        self.key("enter")?;
        self.settle();
        ensure!(
            self.gallery().menu_bar.pages == [1],
            "The first available item was not chosen"
        );
        Ok(())
    }
    pub(super) fn check_inspector(&mut self) -> Result<()> {
        self.hit("show-inspector", 0)?;
        ensure!(self.gallery().inspection.open);
        let at = self.at("photo-inspector", 0)?;
        let end = at + point(px(-146.), px(124.));
        self.dispatch(Pointer::Down, at);
        self.draw(0.04);
        self.dispatch(Pointer::Drag, end);
        self.draw(0.04);
        self.key("escape")?;
        self.dispatch(Pointer::Up, end);
        self.settle();
        ensure!(self.gallery().inspection.open && self.at("photo-inspector", 0)? == at);
        self.dispatch(Pointer::Down, at);
        self.draw(0.04);
        self.dispatch(Pointer::Drag, end);
        self.draw(0.04);
        self.dispatch(Pointer::Up, end);
        self.settle();
        // At 175% the 146-point gesture spans 255.5 device pixels. GPUI
        // snaps the header to the pixel grid. Check the actual snap error.
        let landed = self.at("photo-inspector", 0)?;
        let scale = self.w.scale_factor();
        let miss = (landed - end).map(|d| f32::from(d).abs() * scale);
        ensure!(
            miss.x <= 0.501 && miss.y <= 0.501,
            "Inspector missed {end:?} at {scale}x, landed at {landed:?}, device error {miss:?}"
        );
        self.hit("pin-photo", 1)?;
        self.hit("inspected-photo", 2)?;
        self.hit("photo-stars", 3)?;
        ensure!(
            self.gallery().inspection.pinned == [true, false, false]
                && self.gallery().inspection.stars == [0, 0, 4]
        );
        self.save("example-inspector")?;
        self.hit("photo-inspector", 0)?;
        self.key("home")?;
        self.settle();
        ensure!(self.at("photo-inspector", 0)? == at);
        self.key("escape")?;
        self.settle();
        ensure!(!self.gallery().inspection.open);
        self.hit("show-inspector", 0)?;
        self.hit("photo-inspector", 1)?;
        ensure!(!self.gallery().inspection.open);
        Ok(())
    }
}
