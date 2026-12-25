use super::*;

impl Driver<'_> {
    pub(super) fn check_search(&mut self) -> Result<()> {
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
        Ok(())
    }
    pub(super) fn check_fields(&mut self) -> Result<()> {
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
            i.replace_text_in_range(None, "An early start.\nCoffee on the beach.", self.w, cx)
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
        Ok(())
    }
    pub(super) fn check_code(&mut self) -> Result<()> {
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
        Ok(())
    }
    pub(super) fn check_paste(&mut self) -> Result<()> {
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
        Ok(())
    }
    pub(super) fn check_formatting(&mut self) -> Result<()> {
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
        Ok(())
    }
    pub(super) fn check_keyboard(&mut self) -> Result<()> {
        let field = self.gallery().pad.field.clone();
        self.hit("pad-2", 0)?;
        self.hit("pad-1", 0)?;
        self.hit("pad-0", 0)?;
        ensure!(
            field.read(self.cx).value() == "Aq",
            "Shift should release after one letter"
        );
        self.hit("pad-2", 8)?;
        ensure!(
            field.read(self.cx).value() == "A",
            "Backspace did not reach editor"
        );
        self.hit("pad-layout", 0)?;
        self.hit("sheet-options", 1)?;
        self.hit("pad-3", 2)?;
        ensure!(field.read(self.cx).value() == "A@");
        self.hit("pad-layout", 0)?;
        self.hit("sheet-options", 4)?;
        self.save("example-decimal")?;
        field.update(self.cx, |f, cx| f.select_all(self.w, cx));
        self.hit("pad-0", 0)?;
        self.hit("pad-3", 0)?;
        self.hit("pad-1", 1)?;
        ensure!(
            field.read(self.cx).value() == "1.5",
            "Selection replacement failed"
        );
        self.hit("pad-4", 0)?;
        ensure!(self.gallery().pad.count == Some(3));
        Ok(())
    }
    pub(super) fn check_edit_menu(&mut self) -> Result<()> {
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
        Ok(())
    }
}
