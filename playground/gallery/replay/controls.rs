use super::*;

impl Driver<'_> {
    pub(super) fn exercise_page(&mut self, page: Demo) -> Result<bool> {
        match page {
            Demo::Buttons => {
                self.hit("tone-prominent", 0)?;
                ensure!(self.gallery().basic.last == Some("Share"));
                self.hit("tone-disabled", 0)?;
                ensure!(self.gallery().basic.last == Some("Share"));
                self.hit("busy-button", 0)?;
                self.hit("tone-plain", 0)?;
                ensure!(self.gallery().basic.busy && self.gallery().basic.last == Some("Share"));
            }
            Demo::Stepper => {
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
            }
            Demo::Progress => {
                self.hit("toggle-transfer", 0)?;
                ensure!(self.gallery().basic.progress > 0.62);
                self.hit("toggle-transfer", 0)?;
                ensure!(self.gallery().basic.started.is_none());
                self.hit("unknown", 0)?;
                ensure!(self.gallery().basic.unknown);
                self.save("example-progress")?;
            }
            Demo::Tabs => {
                let a = self.at("destinations", 0)?;
                let b = self.at("destinations", 3)?;
                self.dispatch(Pointer::Down, a);
                self.draw(0.02);
                self.dispatch(Pointer::Drag, b);
                self.draw(0.13);
                ensure!(self.gallery().navigation_demo.tab == 0);
                self.save("example-tab-drag")?;
                self.dispatch(Pointer::Up, b);
                self.settle();
                ensure!(
                    self.gallery().navigation_demo.tab == 3 && self.gallery().navigation_demo.read
                );
                self.hit("inline-tabs", 0)?;
                ensure!(self.gallery().navigation_demo.inline);
            }
            Demo::Bars => {
                self.hit("next-folder", 0)?;
                ensure!(self.gallery().navigation_demo.depth == 2);
                self.hit("go-back", 0)?;
                self.hit("folders", 0)?;
                ensure!(self.gallery().navigation_demo.depth == 0);
                self.hit("short-toolbar", 0)?;
                self.hit("folder-commands", 1)?;
                self.save("example-overflow")?;
                self.hit("sheet-options", 1)?;
                ensure!(self.gallery().navigation_demo.command == Some("Pin"));
            }
            Demo::Pages => {
                let a = self.at("dots", 0)?;
                let b = self.at("dots", 3)?;
                self.dispatch(Pointer::Down, a);
                self.draw(0.016);
                self.dispatch(Pointer::Drag, b);
                self.draw(0.04);
                ensure!(
                    self.gallery().navigation_demo.preview == Some(3)
                        && self.gallery().navigation_demo.page == 0
                );
                self.dispatch(Pointer::Up, b - point(px(0.), px(50.)));
                self.settle();
                ensure!(
                    self.gallery().navigation_demo.preview.is_none()
                        && self.gallery().navigation_demo.page == 0
                );
                self.hit("dots", 2)?;
                self.key("right")?;
                ensure!(self.gallery().navigation_demo.page == 3);
            }
            Demo::Image => {
                self.hit("image-fill", 0)?;
                self.hit("image-zoom", 0)?;
                ensure!(
                    !self.gallery().navigation_demo.fill
                        && self.gallery().navigation_demo.zoom > 2.
                );
                self.hit("bay", 0)?;
                self.key("escape")?;
                ensure!(self.gallery().navigation_demo.zoom == 1.);
            }
            Demo::Calendar => {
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
            }
            Demo::Wheels => {
                self.hit("date", 0)?;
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
                self.hit("military", 0)?;
                ensure!(self.gallery().dates.interval == 3 && self.gallery().dates.military);
                self.hit("date", 0)?;
                self.key("escape")?;
                ensure!(self.gallery().dates.date.day() == 29);
            }
            Demo::Colors => {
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
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}
