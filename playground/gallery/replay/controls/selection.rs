use super::*;

impl Driver<'_> {
    // A panel must not cover its own trigger or switch sides as the arrow emerges.
    pub(crate) fn open_panel(&mut self, id: &str) -> Result<()> {
        let button = format!("{id}-trigger");
        let trigger = self.rect(&button, 0)?;
        let name = format!("{id}-panel");
        self.cx
            .global_mut::<glass::capture::Preview>()
            .rects
            .remove(&name);
        self.click(trigger.center());
        let mut above = None;
        for dt in [0.008, 0.03, 0.06, 0.1, 0.3] {
            self.draw(dt);
            let panel = self.rect(&name, 0)?;
            let upward = panel.center().y < trigger.center().y;
            let gap = if upward {
                trigger.top() - panel.bottom()
            } else {
                panel.top() - trigger.bottom()
            };
            let current = self.rect(&button, 0)?;
            ensure!(
                trigger == current && upward == *above.get_or_insert(upward),
                "{id} moved or switched sides while opening, {trigger:?} -> {current:?} with panel {panel:?} and initial side {above:?}"
            );
            ensure!(
                gap >= px(-0.5)
                    && panel.top() >= px(0.)
                    && panel.bottom() <= self.w.viewport_size().height,
                "{id} panel {panel:?} overlaps its trigger {trigger:?} or leaves the viewport"
            );
        }
        self.settle();
        Ok(())
    }

    pub(super) fn check_calendar(&mut self) -> Result<()> {
        self.hit("month-week-4", 1)?;
        ensure!(self.gallery().dates.day.day() == 29);
        self.key("right")?;
        self.key("enter")?;
        ensure!(
            self.gallery().dates.day.month() == glass::Month::March
                && self.gallery().dates.day.day() == 1,
            "Leap day boundary"
        );
        self.hit("month", 2)?;
        ensure!(
            self.gallery().dates.visible.month() == glass::Month::February
                && self.gallery().dates.day.month() == glass::Month::March
        );
        self.hit("pick-mode", 1)?;
        self.hit("month-week-1", 3)?;
        ensure!(self.gallery().dates.end.is_some());
        self.save("example-range")?;
        self.hit("pick-mode", 2)?;
        self.hit("month-week-0", 2)?;
        ensure!(self.gallery().dates.extra.len() == 2);
        self.hit("month", 0)?;
        self.save("example-calendar-jump")?;
        self.hit("month", 0)?;
        Ok(())
    }
    pub(super) fn check_wheels(&mut self) -> Result<()> {
        self.open_panel("date")?;
        self.save("example-compact-date")?;
        self.hit("date-week-4", 2)?;
        ensure!(self.gallery().dates.date.day() == 29);
        self.hit("time-period", 0)?;
        self.key("end")?;
        ensure!(self.gallery().dates.clock.hour() == 21);
        self.hit("time-minute", 0)?;
        self.key("down")?;
        ensure!(self.gallery().dates.clock.minute() == 35);
        let at = self.at("time-hour", 0)?;
        self.dispatch(Pointer::Down, at);
        self.draw(0.02);
        self.dispatch(Pointer::Drag, at - point(px(0.), px(36.)));
        self.draw(0.18);
        self.dispatch(Pointer::Up, at - point(px(0.), px(36.)));
        self.settle();
        ensure!(
            self.gallery().dates.clock.hour() == 22,
            "Wheel must settle on next hour"
        );
        self.hit("precision", 0)?;
        self.key("end")?;
        ensure!(self.gallery().dates.interval == 3);
        // Interrupt the End transition before settling. The initial row is
        // still under the pointer unless reduced motion snapped to the end.
        let at = self.at("precision", 0)?;
        let visible = if self.cx.reduce_motion() { 3 } else { 1 };
        let before = self.at("precision-cells", visible)?;
        ensure!((before.y - at.y).abs() < px(18.));
        self.dispatch(Pointer::Down, at);
        self.draw(0.016);
        ensure!(
            self.at("precision-cells", visible)? == before,
            "Taking hold of a moving wheel changed its position"
        );
        self.dispatch(Pointer::Up, at);
        self.settle();
        ensure!(
            self.gallery().dates.interval == visible,
            "A tap selected the destination instead of the visible interval"
        );
        let moved = at + point(px(0.), px(36.));
        self.dispatch(Pointer::Down, at);
        self.draw(0.02);
        self.dispatch(Pointer::Drag, moved);
        self.draw(0.02);
        self.key("escape")?;
        self.dispatch(Pointer::Up, moved);
        self.settle();
        ensure!(
            self.gallery().dates.interval == visible,
            "Wheel cancellation"
        );
        self.key("end")?;
        self.hit("military", 0)?;
        ensure!(self.gallery().dates.interval == 3 && self.gallery().dates.military);
        self.hit("date", 0)?;
        self.key("escape")?;
        ensure!(self.gallery().dates.date.day() == 29);
        Ok(())
    }
    pub(super) fn check_colors(&mut self) -> Result<()> {
        let initial = self.gallery().colors.tones;
        self.hit("start-ink", 0)?;
        self.save("example-color-grid")?;
        self.hit("start-ink-palette-2", 3)?;
        let changed = self.gallery().colors.tones[0];
        ensure!(changed != initial[0], "Swatch failed");
        self.hit("color-mode", 1)?;
        self.save("example-spectrum")?;
        let center = self.at("start-ink-spectrum", 0)?;
        self.dispatch(Pointer::Down, center);
        self.draw(0.04);
        self.dispatch(Pointer::Up, center + point(px(180.), px(0.)));
        self.settle();
        ensure!(
            self.gallery().colors.tones[0] == changed,
            "Spectrum failed to cancel"
        );
        self.hit("color-mode", 2)?;
        self.hit("color-red", 0)?;
        self.hit("color-opacity", 0)?;
        let edited = self.gallery().colors.tones[0];
        ensure!((edited.r - 0.5).abs() < 0.02 && (edited.a - 0.5).abs() < 0.02);
        self.key("escape")?;
        self.settle();
        self.hit("swap-colors", 0)?;
        ensure!(
            self.gallery().colors.tones == [initial[1], edited],
            "Swap lost alpha"
        );
        let from = self.at("end-ink", 0)?;
        let to = self.at("start-ink", 0)?;
        for (event, at) in [
            (Pointer::Move, from),
            (Pointer::Down, from),
            (Pointer::Drag, from - point(px(15.), px(0.))),
            (Pointer::Drag, to),
            (Pointer::Up, to),
        ] {
            self.dispatch(event, at);
            self.draw(0.035);
        }
        ensure!(
            self.gallery().colors.tones == [edited, edited],
            "Color drag did not preserve RGBA"
        );
        Ok(())
    }
    pub(super) fn check_fonts(&mut self) -> Result<()> {
        self.open_panel("font-picker")?;
        self.save("example-open-font")?;
        ensure!(
            self.gallery()
                .type_demo
                .query
                .focus_handle(self.cx)
                .is_focused(self.w),
            "Missing font search focus"
        );
        self.type_into(|g| &g.type_demo.query, "cour");
        self.settle();
        self.key("enter")?;
        self.settle();
        ensure!(self.gallery().type_demo.face == "Courier New");
        self.hit("font-picker", 0)?;
        self.type_into(|g| &g.type_demo.query, "");
        self.settle();
        self.key("down")?;
        self.save("example-font")?;
        self.key("enter")?;
        self.settle();
        ensure!(self.gallery().type_demo.face == "Georgia");
        self.hit("font-picker", 0)?;
        self.type_into(|g| &g.type_demo.query, "invalid-no-matches");
        self.settle();
        self.key("escape")?;
        self.settle();
        ensure!(self.gallery().type_demo.face == "Georgia");
        self.hit("font-size", 2)?;
        ensure!(self.gallery().type_demo.size == 38);
        self.hit("local-fonts", 1)?;
        ensure!(self.gallery().type_demo.all);
        self.hit("local-fonts", 1)?;
        ensure!(!self.gallery().type_demo.all);
        Ok(())
    }
    pub(super) fn check_picker(&mut self) -> Result<()> {
        let before = self.rect("latency-bars", 0)?;
        self.hit("latency-picker", 0)?;
        self.save("example-hints")?;
        let opened = self.rect("latency-bars", 0)?;
        ensure!(
            before == opened,
            "The popup displaced the reading from {before:?} to {opened:?}"
        );
        self.key("up")?;
        self.key("escape")?;
        self.settle();
        ensure!(self.gallery().selection.metric == 4);
        self.hit("latency-picker", 0)?;
        self.hit("sheet-options", 1)?;
        ensure!(self.gallery().selection.metric == 1 && before == self.rect("latency-bars", 0)?);
        self.open_panel("latency-help")?;
        ensure!(self.gallery().selection.notes);
        self.save("example-popover")?;
        self.key("escape")?;
        self.settle();
        self.hit("latency-missing", 1)?;
        ensure!(!self.gallery().selection.notes && self.gallery().selection.missing);
        Ok(())
    }
    pub(super) fn check_photos(&mut self) -> Result<()> {
        self.hit("pick-photo", 0)?;
        self.hit("photo-library-head", 2)?;
        ensure!(self.gallery().chooser.open);
        self.hit("Solstice", 0)?;
        self.save("example-photo-library")?;
        self.hit("photo-library-head", 2)?;
        ensure!(self.gallery().chooser.selected.as_deref() == Some("Solstice"));
        self.hit("pick-photo", 0)?;
        self.hit("Alpine", 0)?;
        self.key("escape")?;
        self.settle();
        ensure!(
            !self.gallery().chooser.open
                && self.gallery().chooser.selected.as_deref() == Some("Solstice")
        );
        self.hit("picture-empty", 1)?;
        self.hit("pick-photo", 0)?;
        self.hit("photo-library-head", 2)?;
        ensure!(self.gallery().chooser.open);
        self.hit("photo-library-head", 0)?;
        ensure!(!self.gallery().chooser.open);
        Ok(())
    }
    pub(super) fn check_documents(&mut self) -> Result<()> {
        self.hit("example-path", 0)?;
        self.key("f4")?;
        self.settle();
        ensure!(
            self.gallery().chooser.recent,
            "F4 did not reach the path field"
        );
        self.hit("recent-close", 0)?;
        ensure!(
            !self.gallery().chooser.recent
                && self.gallery().draft_path.read(self.cx).value().is_empty()
        );
        self.hit("example-path", 1)?;
        self.hit("recent-pick", 0)?;
        ensure!(self.gallery().draft_path.read(self.cx).value() == r"D:\Projects");
        self.save("example-editable-path")?;
        self.hit("lock-path", 1)?;
        self.hit("example-path", 1)?;
        ensure!(self.gallery().chooser.locked && !self.gallery().chooser.recent);
        self.hit("reset-example", 0)?;
        ensure!(
            self.gallery().draft_path.read(self.cx).value().is_empty()
                && !self.gallery().chooser.locked
        );
        self.hit("doc-many", 1)?;
        self.hit("doc-mode", 1)?;
        ensure!(self.gallery().chooser.multiple && self.gallery().chooser.mode == 1);
        self.hit("doc-mode", 2)?;
        ensure!(self.gallery().chooser.mode == 2);
        Ok(())
    }
}
