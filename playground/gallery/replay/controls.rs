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

            Demo::Search => {
                self.hit("add-tags", 1)?;
                ensure!(self.gallery().editing.tags == [0, 2]);
                self.key("backspace")?;
                ensure!(
                    self.gallery().editing.tags == [0],
                    "Backspace must remove only the last token"
                );
                self.hit("journal", 1)?;
                self.hit("journal-scope", 1)?;
                self.hit("journal", 1)?;
                self.type_into(|g| &g.editing.query, "Blue");
                ensure!(
                    self.gallery().editing.results(self.cx).count() == 2,
                    "Search scope mismatch"
                );
                self.save("example-journal")?;
                self.key("escape")?;
                ensure!(
                    self.gallery().editing.results(self.cx).count() == 6,
                    "Escape must cancel the filter"
                );
            }
            Demo::Fields => {
                self.hit("reveal-password", 0)?;
                ensure!(
                    !self
                        .gallery()
                        .editing
                        .password
                        .read(self.cx)
                        .presentation()
                        .is_masked()
                );
                self.hit("reveal-password", 1)?;
                self.hit("trip-title", 0)?;
                self.type_into(|g| &g.editing.title, "");
                ensure!(
                    self.gallery()
                        .editing
                        .title
                        .read(self.cx)
                        .value()
                        .is_empty()
                );
                self.hit("trip-note", 0)?;
                let note = self.gallery().editing.note.clone();
                note.update(self.cx, |i, cx| {
                    i.replace_text_in_range(
                        None,
                        "An early start.\nCoffee on the beach.",
                        self.w,
                        cx,
                    )
                });
                self.settle();
                ensure!(
                    note.read(self.cx).value().contains('\n')
                        && self
                            .gallery()
                            .editing
                            .password
                            .read(self.cx)
                            .presentation()
                            .is_masked()
                );
                self.save("example-journal-edit")?;
            }
            Demo::Code => {
                self.hit("digits", 2)?;
                for key in ["0", "a", "1", "2", "backspace", "3", "4", "5", "6", "7"] {
                    self.key(key)?;
                }
                ensure!(
                    self.gallery().editing.digits.read(self.cx).value().as_str() == "013456",
                    "Digit edit failed"
                );
                self.hit("hide-code", 0)?;
                ensure!(self.gallery().editing.digits.read(self.cx).is_masked());
                self.save("example-digits")?;
                self.hit("digits", 1)?;
                self.key("delete")?;
                ensure!(
                    self.gallery()
                        .editing
                        .digits
                        .read(self.cx)
                        .value()
                        .is_empty()
                );
            }

            Demo::Prefs => {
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
            }

            Demo::Edit => {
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
                ensure!(
                    self.gallery().inbox.albums == [1, 2, 3]
                        && self.gallery().inbox.selected.is_none()
                );
                self.hit("edit-undo", 0)?;
                ensure!(
                    self.gallery().inbox.albums == [0, 1, 2, 3]
                        && self.gallery().inbox.selected == Some(0)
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
                    self.gallery().inbox.albums == [1, 2, 0, 3]
                        && self.gallery().inbox.selected == Some(0)
                );
                self.hit("albums", 2)?;
                self.key("ctrl-up")?;
                ensure!(self.gallery().inbox.albums == [1, 0, 2, 3]);
            }

            Demo::Refresh => {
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
            }

            Demo::Grid => {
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
            }
            Demo::Tree => {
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
            }

            Demo::Well => {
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
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}
