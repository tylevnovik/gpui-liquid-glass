use super::*;

impl Driver<'_> {
    pub(super) fn check_prefs(&mut self) -> Result<()> {
        self.hit("silent-mode", 1)?;
        self.hit("preview-policy", 0)?;
        self.hit("sheet-options", 1)?;
        ensure!(self.gallery().prefs.silent && self.gallery().prefs.priority == 1);
        self.hit("alert-details", 0)?;
        ensure!(self.gallery().prefs.expanded);
        self.save("example-disclosure")?;
        self.hit("all-alerts-row", 0)?;
        ensure!(self.gallery().prefs.channels == [true; 3]);
        self.hit("all-alerts-row", 0)?;
        ensure!(self.gallery().prefs.channels == [false; 3]);
        self.hit("sound-options", 2)?;
        ensure!(
            self.gallery().prefs.sound == 1,
            "Disabled choice changed sound"
        );
        self.hit("sound-options", 1)?;
        self.key("right")?;
        ensure!(
            self.gallery().prefs.sound == 3,
            "Arrow did not skip disabled radio"
        );
        self.key("right")?;
        ensure!(self.gallery().prefs.sound == 0);
        self.hit("alert-details", 0)?;
        self.key("right")?;
        ensure!(
            self.gallery().prefs.expanded,
            "Disclosure lost keyboard focus"
        );
        Ok(())
    }
    pub(super) fn check_edit(&mut self) -> Result<()> {
        self.hit("albums", 0)?;
        ensure!(self.gallery().inbox.selected == Some(0));
        let first = self.at("albums", 0)?;
        let left = first - point(px(110.), px(0.));
        for (event, at) in [
            (Pointer::Down, first),
            (Pointer::Drag, left),
            (Pointer::Up, left),
        ] {
            self.dispatch(event, at);
            self.draw(0.03);
        }
        self.settle();
        self.save("example-swipe")?;
        self.hit("albums-actions", 0)?;
        ensure!(
            self.gallery().inbox.favorites[0],
            "Swipe did not star first album"
        );
        self.hit("albums", 0)?;
        self.key("left")?;
        self.settle();
        self.hit("albums-actions", 1)?;
        self.save("example-swipe-options")?;
        self.hit("row-overflow", 1)?;
        ensure!(
            self.gallery().inbox.albums == [1, 2, 3] && self.gallery().inbox.selected.is_none()
        );
        self.hit("edit-undo", 0)?;
        ensure!(
            self.gallery().inbox.albums == [0, 1, 2, 3] && self.gallery().inbox.selected == Some(0)
        );
        let row = self.rect("albums", 0)?;
        let grip = point(row.right() - px(24.), row.center().y);
        let to = point(grip.x, self.at("albums", 2)?.y);
        for cancel in [true, false] {
            self.dispatch(Pointer::Down, grip);
            self.draw(0.03);
            self.dispatch(Pointer::Drag, to);
            self.settle();
            if cancel {
                self.save("example-reorder")?;
                self.key("escape")?;
            }
            self.dispatch(Pointer::Up, to);
            self.settle();
            if cancel {
                ensure!(self.gallery().inbox.albums == [0, 1, 2, 3]);
            }
        }
        ensure!(
            self.gallery().inbox.albums == [1, 2, 0, 3] && self.gallery().inbox.selected == Some(0)
        );
        self.hit("albums", 2)?;
        self.key("ctrl-up")?;
        ensure!(self.gallery().inbox.albums == [1, 0, 2, 3]);
        // Catch the row before the keyboard reorder has settled. A held
        // row is painted last, so its capture moves from slot 1 to slot 3.
        let grabbed = self.rect("albums", 1)?;
        let at = point(grabbed.right() - px(24.), grabbed.center().y);
        self.dispatch(Pointer::Down, at);
        self.draw(0.016);
        ensure!(
            self.rect("albums", 3)?.top() == grabbed.top(),
            "Regrabbing an animated row moved it under the pointer"
        );
        self.dispatch(Pointer::Up, at);
        self.settle();
        ensure!(
            self.gallery().inbox.albums == [1, 0, 2, 3],
            "An unmoved grip reversed the keyboard reorder"
        );
        for i in 1..4 {
            let gap = self.rect("albums", i)?.top() - self.rect("albums", i - 1)?.bottom();
            ensure!(gap.abs() < px(0.01), "The settled album rows do not meet");
        }
        self.hit("albums", 1)?;
        self.key("left")?;
        self.settle();
        self.hit("albums-actions", 1)?;
        self.key("escape")?;
        self.settle();
        ensure!(self.gallery().inbox.cover.is_none());
        self.hit("albums-actions", 1)?;
        self.hit("row-overflow", 0)?;
        ensure!(
            self.gallery().inbox.cover == Some(0),
            "More targeted the old row position"
        );
        Ok(())
    }
    pub(super) fn check_refresh(&mut self) -> Result<()> {
        let area = self.rect("news", 0)?;
        let from = area.center() - point(px(0.), px(76.));
        for (delta, cancel) in [(42., false), (95., true), (105., false)] {
            let to = from + point(px(0.), px(delta));
            self.dispatch(Pointer::Down, from);
            self.draw(0.02);
            self.dispatch(Pointer::Drag, to);
            self.draw(0.04);
            if cancel {
                self.save("example-pull")?;
                self.key("escape")?;
            }
            self.dispatch(Pointer::Up, to);
            self.draw(0.04);
            let refreshing = delta >= 76. && !cancel;
            ensure!(
                self.gallery().feed.started.is_some() == refreshing,
                "Unexpected refresh trigger at {delta}"
            );
            if refreshing {
                self.key("f5")?;
                self.save("example-refresh")?;
            }
            self.settle();
            ensure!(self.gallery().feed.revision == usize::from(refreshing));
        }
        let scroll = &self.gallery().feed.pane.scroll;
        scroll.set_offset(point(px(0.), px(-90.)));
        self.settle();
        ensure!(self.gallery().feed.pane.scroll.offset().y < px(-10.));
        self.dispatch(Pointer::Down, from);
        self.draw(0.02);
        self.dispatch(Pointer::Up, from + point(px(0.), px(100.)));
        self.settle();
        ensure!(
            self.gallery().feed.revision == 1,
            "Refresh fired away from the top"
        );
        self.key("f5")?;
        self.settle();
        ensure!(self.gallery().feed.revision == 2, "Keyboard refresh failed");
        Ok(())
    }
    pub(super) fn check_grid(&mut self) -> Result<()> {
        self.hit("artworks", 1)?;
        self.key("shift-right")?;
        self.key("shift-right")?;
        self.settle();
        let s = &self.gallery().browser.selection;
        ensure!(
            s.keys().count() == 3 && s.contains("Alpine") && s.contains("Glacier"),
            "Grid range lost anchor"
        );
        self.save("example-range")?;
        self.hit("art-reverse", 0)?;
        self.hit("roomy", 0)?;
        let s = &self.gallery().browser;
        ensure!(
            s.reverse
                && s.large
                && s.selection.contains("Solstice")
                && s.selection.keys().count() == 3
        );
        self.hit("artworks", 0)?;
        ensure!(
            self.gallery().browser.selection.contains("Moonrise")
                && self.gallery().browser.selection.keys().count() == 1
        );
        Ok(())
    }
    pub(super) fn check_tree(&mut self) -> Result<()> {
        self.hit("directory", 1)?;
        self.key("right")?;
        ensure!(self.gallery().browser.expanded.contains("Coast"));
        self.key("right")?;
        ensure!(self.gallery().browser.folder.as_str() == "Dune trail");
        self.key("down")?;
        ensure!(self.gallery().browser.folder.as_str() == "North beach");
        self.save("example-tree")?;
        self.key("left")?;
        self.key("left")?;
        ensure!(
            self.gallery().browser.folder.as_str() == "Coast"
                && !self.gallery().browser.expanded.contains("Coast")
        );
        let top = self.rect("directory", 0)?;
        self.click(point(top.left() + px(18.), top.center().y));
        self.settle();
        ensure!(
            !self.gallery().browser.expanded.contains("Journal")
                && self.gallery().browser.folder.as_str() == "Coast",
            "Disclosure must not also select the parent"
        );
        Ok(())
    }
    pub(super) fn check_well(&mut self) -> Result<()> {
        let from = self.at("cover-a", 0)?;
        let to = self.at("cover-b", 0)?;
        for (event, at) in [
            (Pointer::Move, from),
            (Pointer::Down, from),
            (Pointer::Drag, from + point(px(20.), px(0.))),
            (Pointer::Drag, to),
            (Pointer::Up, to),
        ] {
            self.dispatch(event, at);
            self.draw(0.03);
        }
        self.settle();
        ensure!(
            self.gallery().wells.present == [true, true],
            "Image transfer failed"
        );
        self.hit("cover-a", 0)?;
        self.key("delete")?;
        ensure!(
            self.gallery().wells.present == [false, true],
            "Keyboard removal failed"
        );
        self.hit("cover-a", 0)?;
        ensure!(self.gallery().wells.present == [true, true]);
        Ok(())
    }
    pub(super) fn check_columns(&mut self) -> Result<()> {
        self.hit("columns-column-1", 0)?;
        self.key("right")?;
        self.key("down")?;
        self.settle();
        ensure!(self.gallery().browser.folder == "North beach");
        let grip = self.at("columns-grip-0", 0)?;
        let end = grip + point(px(65.), px(0.));
        for cancel in [true, false] {
            for (action, pos) in [
                (Pointer::Move, grip),
                (Pointer::Down, grip),
                (Pointer::Drag, end),
            ] {
                self.dispatch(action, pos);
                self.draw(0.03)
            }
            self.settle();
            ensure!(
                self.at("columns-grip-0", 0)?.x >= end.x - px(1.),
                "divider failed to follow pointer"
            );
            if cancel {
                self.key("escape")?;
            }
            self.dispatch(Pointer::Up, end);
            self.settle();
            let expected = if cancel { grip.x } else { end.x };
            ensure!(
                (self.at("columns-grip-0", 0)?.x - expected).abs() < px(1.),
                "divider cancel/commit {cancel}"
            );
        }
        self.save("example-columns")?;
        self.hit("folder-style", 1)?;
        ensure!(self.gallery().browser.expanded.contains("Coast"));
        let folder = self.rect("directory", 1)?;
        self.click(point(folder.left() + px(40.), folder.center().y));
        self.settle();
        ensure!(
            !self.gallery().browser.expanded.contains("Coast")
                && self.gallery().browser.folder == "North beach"
        );
        self.hit("folder-style", 0)?;
        ensure!(self.gallery().browser.folder == "North beach");
        self.hit("columns-column-2", 0)?;
        self.key("left")?;
        self.settle();
        ensure!(self.gallery().browser.folder == "Coast");
        Ok(())
    }
}
