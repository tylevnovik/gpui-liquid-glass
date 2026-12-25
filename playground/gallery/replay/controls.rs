use super::*;

impl Driver<'_> {
    fn sample_feedback(&mut self, at: Point<Pixels>, dx: i32, dy: i32) -> Result<Vec<u8>> {
        let picture = self.w.render_to_image()?;
        let scale = self.w.scale_factor();
        let x = (f32::from(at.x) * scale).round() as i32;
        let y = (f32::from(at.y) * scale).round() as i32;
        let mut rgb = Vec::new();
        for row in y - dy..y + dy {
            for col in x - dx..x + dx {
                rgb.extend_from_slice(&picture.get_pixel(col as u32, row as u32).0[..3])
            }
        }
        Ok(rgb)
    }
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
                self.hit("folder-commands", 0)?;
                ensure!(self.gallery().navigation_demo.command == Some("Share"));
                self.hit("folder-commands", 1)?;
                self.save("example-overflow")?;
                self.hit("sheet-options", 2)?;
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
                self.save("example-swipe-options")?;
                self.hit("row-overflow", 1)?;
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

            Demo::Alerts => {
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
            }
            Demo::Sheets => {
                use glass::Detent::*;
                self.hit("edit-sheet", 0)?;
                ensure!(self.gallery().panels.level == Some(Medium));
                self.save("example-medium")?;
                self.hit("print-copies", 2)?;
                ensure!(
                    self.gallery().panels.draft == 1,
                    "Stepper in sheet did not respond"
                );
                self.hit("include-notes", 1)?;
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
            }

            Demo::Actions => {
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
            }
            Demo::Activity => {
                self.hit("share-trigger", 0)?;
                self.save("example-share")?;
                self.hit("activities-destinations", 1)?;
                ensure!(
                    self.gallery().shares.saved == [false, true, false]
                        && !self.gallery().shares.sharing
                );
                self.hit("share-trigger", 0)?;
                self.hit("activities-commands", 1)?;
                ensure!(self.gallery().shares.favorite);
                self.hit("share-trigger", 0)?;
                self.key("escape")?;
                self.settle();
                ensure!(!self.gallery().shares.sharing);
            }

            Demo::Context => {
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
            }
            Demo::EditMenu => {
                self.hit("title-edits", 0)?;
                self.secondary("title-edits")?;
                self.key("end")?;
                self.key("enter")?;
                self.settle();
                let field = self.gallery().commands.description.clone();
                let input = field.read(self.cx);
                ensure!(
                    input.selected_range() == (0..input.value().len()),
                    "Edit menu did not select text"
                );
                self.key("shift-f10")?;
                self.settle();
                self.save("example-edit-menu")?;
                ensure!(
                    field.read(self.cx).has_selection_focus(self.w, self.cx),
                    "Selection lost its focus highlight"
                );
                ensure!(
                    self.rect("title-edits-items", 3)?.size.width > px(1.),
                    "Selection actions missing"
                );
                self.key("escape")?;
                self.settle();
                ensure!(field.focus_handle(self.cx).is_focused(self.w));
            }

            Demo::Group => {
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
            }
            Demo::Effects => {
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
            }

            Demo::Viewer => {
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
            }
            Demo::Fonts => {
                self.hit("font-picker", 0)?;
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
            }
            Demo::Stacks => {
                let a = self.rect("positions", 0)?;
                let b = self.rect("positions", 2)?;
                ensure!((a.size.width - b.size.width).abs() < px(1.1) && b.left() > a.right());
                self.hit("positions", 2)?;
                ensure!(self.gallery().layout.current == 2);
                self.hit("stack-extra", 1)?;
                self.hit("stack-vertical", 1)?;
                self.hit("stack-align", 2)?;
                self.hit("stack-gap", 0)?;
                self.key("end")?;
                self.settle();
                let b = self.rect("positions", 3)?;
                let a = self.rect("positions", 2)?;
                ensure!(b.top() >= a.bottom() + px(21.) && (a.right() - b.right()).abs() < px(1.));
                self.hit("positions", 3)?;
                ensure!(self.gallery().layout.current == 3);
                self.hit("stack-mode", 2)?;
                self.save("example-vertical")?;
                self.hit("stack-extra", 1)?;
                ensure!(self.gallery().layout.current == 2);
            }
            Demo::Formatting => {
                self.hit("select-copy", 0)?;
                self.hit("formatting", 0)?;
                self.hit("formatting", 4)?;
                let doc = &self.gallery().format.text;
                ensure!(doc.active(0..doc.value().len(), glass::TextFormat::Bold));
                ensure!(doc.active(0..doc.value().len(), glass::TextFormat::Highlight));
                self.save("example-formatting")?;
                self.hit("formatting", 5)?;
                self.type_into(|g| &g.format.title, "晚风 🍃");
                self.settle();
                self.hit("select-copy", 0)?;
                self.hit("formatting", 2)?;
                ensure!(
                    self.gallery()
                        .format
                        .text
                        .active(0.."晚风 🍃".len(), glass::TextFormat::Underline)
                );
                self.hit("formatting", 2)?;
                ensure!(
                    !self
                        .gallery()
                        .format
                        .text
                        .active(0.."晚风 🍃".len(), glass::TextFormat::Underline)
                );
            }
            Demo::Photos => {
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
            }
            Demo::Documents => {
                self.hit("doc-many", 1)?;
                self.hit("doc-mode", 1)?;
                ensure!(self.gallery().chooser.multiple && self.gallery().chooser.mode == 1);
                self.hit("doc-mode", 2)?;
                ensure!(self.gallery().chooser.mode == 2);
            }
            Demo::Paste => {
                self.hit("paste-style", 1)?;
                ensure!(self.gallery().paste.reads == 0);
                self.hit("paste-now", 0)?;
                ensure!(self.gallery().paste.reads == 1 && self.gallery().paste.received == 1);
                self.hit("paste-kind", 1)?;
                self.hit("paste-style", 2)?;
                self.hit("paste-now", 0)?;
                ensure!(self.gallery().paste.reads == 1 && self.gallery().paste.received == 0);
                self.hit("paste-kind", 2)?;
                ensure!(self.gallery().paste.mode == 2 && self.gallery().paste.reads == 0);
            }
            Demo::Columns => {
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
            }
            Demo::Scrolling => {
                let acc = self.rect("travel-tabs-dock", 0)?;
                let sample = point(acc.left() + px(111.), acc.center().y);
                let soft = self.sample_feedback(sample, 82, 19)?;
                self.hit("edge-style", 1)?;
                ensure!(self.gallery().reading.edge == 1);
                self.hit("edge-style", 2)?;
                let plain = self.sample_feedback(sample, 82, 19)?;
                if Palette::get(self.cx).glass {
                    let changed = soft
                        .iter()
                        .zip(plain)
                        .filter(|(a, b)| a.abs_diff(*b) >= 4)
                        .count();
                    println!("Scroll edge changed {changed} samples behind the accessory");
                    ensure!(
                        changed > 120,
                        "The scroll edge is not visible behind the bar"
                    );
                }
                self.hit("edge-style", 0)?;

                self.hit("travel-tabs", 2)?;
                ensure!(self.gallery().reading.tab == 2);
                let wide = self.rect("travel-tabs-dock", 1)?;
                let pos = self.at("travel-read", 0)?;
                let outer = self.gallery().document.scroll.offset();
                let turn = |d: &mut Driver<'_>, n| {
                    d.dispatch(Pointer::Move, pos);
                    d.draw(0.016);
                    d.w.dispatch_event(
                        PlatformInput::Scroll(ScrollEvent {
                            position: pos,
                            delta: ScrollDelta::Lines(point(0., n)),
                            ..Default::default()
                        }),
                        d.cx,
                    );
                };
                turn(self, -5.);
                self.settle();
                let small = self.rect("travel-tabs-dock", 1)?;
                let acc = self.rect("travel-tabs-dock", 0)?;
                ensure!(
                    self.gallery().reading.scroll.offset().y < px(-24.)
                        && self.gallery().document.scroll.offset() == outer
                );
                ensure!(
                    small.size.width <= px(59.) && small.right() < acc.left(),
                    "Dock not minimized {small:?}"
                );
                self.save("example-minimized")?;
                self.hit("next-stop", 0)?;
                ensure!(self.gallery().reading.current == 1);
                self.hit("travel-tabs-dock", 1)?;
                ensure!(self.rect("travel-tabs-dock", 1)?.size.width == wide.size.width);
                turn(self, -5.);
                self.draw(0.04);
                self.draw(0.065);
                self.draw(0.018);
                turn(self, 4.);
                self.settle();
                ensure!(
                    self.rect("travel-tabs-dock", 1)?.size.width == wide.size.width,
                    "Short reversal left the tab bar minimized"
                );
                self.hit("travel-read", 0)?;
                self.key("end")?;
                self.settle();
                ensure!(self.rect("travel-tabs-dock", 1)?.size.width < px(60.));
                self.key("home")?;
                self.settle();
                ensure!(
                    self.gallery().reading.scroll.offset().y == px(0.)
                        && self.rect("travel-tabs-dock", 1)?.size.width == wide.size.width
                );
            }
            Demo::Picker => {
                let before = self.rect("latency-bars", 0)?;
                self.hit("latency-picker", 0)?;
                self.save("example-hints")?;
                ensure!(
                    before == self.rect("latency-bars", 0)?,
                    "The popup displaced the reading"
                );
                self.key("up")?;
                self.key("escape")?;
                self.settle();
                ensure!(self.gallery().selection.metric == 4);
                self.hit("latency-picker", 0)?;
                self.hit("sheet-options", 1)?;
                ensure!(
                    self.gallery().selection.metric == 1
                        && before == self.rect("latency-bars", 0)?
                );
                self.hit("latency-help", 0)?;
                ensure!(self.gallery().selection.notes);
                self.save("example-popover")?;
                self.key("escape")?;
                self.settle();
                self.hit("latency-missing", 1)?;
                ensure!(!self.gallery().selection.notes && self.gallery().selection.missing);
            }
            Demo::Segments => {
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
                self.hit("visit-period", 2)?;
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
            }
            Demo::Switches => {
                let rail = self.rect("volume-slider", 0)?;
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
                    self.gallery().selection.muted
                        && (self.gallery().selection.level - 0.55).abs() < 0.01
                );
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}
