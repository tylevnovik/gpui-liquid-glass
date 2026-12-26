use super::*;

impl Driver<'_> {
    fn grid_rects(&self, id: &str) -> Result<Vec<Bounds<Pixels>>> {
        let mut rects = Vec::with_capacity(100);
        for y in 0..8 {
            let row = format!("{id}-palette-{y}");
            for x in 0..12 {
                rects.push(self.rect(&row, x)?);
            }
        }
        for name in ["start-ink", "end-ink", "color-mode-planes", "color-opacity"] {
            rects.push(self.rect(name, 0)?);
        }
        Ok(rects)
    }

    fn grid_still(&self, id: &str, original: &[Bounds<Pixels>]) -> Result<()> {
        for (i, (before, after)) in original.iter().zip(self.grid_rects(id)?).enumerate() {
            ensure!(
                *before == after,
                "{id}: palette, well or control {i} moved: {before:?} -> {after:?}"
            );
        }
        Ok(())
    }

    pub(super) fn check_color_layout(&mut self, size: &str) -> Result<()> {
        let start = "start-ink";
        let original = self.gallery().colors.tones;
        self.hit(start, 0)?;
        let rects = self.grid_rects(start)?;
        let opacity = self.rect("color-opacity", 0)?;
        ensure!(
            self.aligned(rects[0].left(), opacity.left())
                && self.aligned(rects[11].right(), opacity.right()),
            "The opacity track and color field have different margins"
        );
        for i in 0..96 {
            let cell = rects[i];
            let top = rects[i % 12];
            ensure!(
                cell.left() == top.left() && cell.right() == top.right(),
                "Palette columns are not aligned at cell {i}"
            );
            self.dispatch(Pointer::Move, cell.center());
            self.draw(0.016);
            self.grid_still(start, &rects)?;
        }
        ensure!(
            self.gallery().colors.tones == original,
            "Hover applied a color"
        );
        self.resting_rail("color-mode", 3, 0, SEGMENT_INSET)?;
        self.hit("start-ink-palette-4", 8)?;
        ensure!(self.gallery().colors.tones[0] != original[0]);
        self.hover_target("start-ink-palette-0", 0)?;
        self.grid_still(start, &rects)?;
        self.save(&format!("{size}-palette-selection"))?;
        self.key("right")?;
        self.settle();
        self.grid_still(start, &rects)?;
        self.save(&format!("{size}-palette-keyboard"))?;
        self.key("end")?;
        self.key("down")?;
        self.settle();
        let end = self.gallery().colors.tones;
        self.key("right")?;
        self.settle();
        ensure!(
            self.gallery().colors.tones == end,
            "Right wrapped from last column"
        );
        self.key("up")?;
        self.settle();
        ensure!(
            self.gallery().colors.tones != end,
            "Grid did not handle the keyboard"
        );
        self.grid_still(start, &rects)?;
        self.hit("start-ink-palette-0", 0)?;
        self.grid_still(start, &rects)?;
        self.hit("color-opacity", 0)?;
        self.grid_still(start, &rects)?;
        let alpha = self.gallery().colors.tones[0].a;
        ensure!((alpha - 0.5).abs() < 0.02);
        self.hit("color-mode", 1)?;
        self.resting_rail("color-mode", 3, 1, SEGMENT_INSET)?;
        let field = "start-ink-spectrum";
        let b = self.rect(field, 0)?;
        ensure!(
            self.aligned(b.left(), rects[0].left())
                && self.aligned(b.top(), rects[0].top())
                && self.aligned(b.right(), rects[95].right())
                && self.aligned(b.bottom(), rects[95].bottom()),
            "Switching to the spectrum moved the field"
        );
        let pos = point(b.right() - px(1.), b.center().y);
        self.click(pos);
        self.key("right")?;
        self.settle();
        let marker = self.at(field, 1)?;
        ensure!(
            self.aligned(marker.x, b.right()) && self.aligned(marker.y, b.center().y),
            "Red endpoint wrapped to the opposite side: {marker:?} on {b:?}"
        );
        self.click(point(b.center().x, b.top() + px(1.)));
        self.key("up")?;
        self.settle();
        let marker = self.at(field, 1)?;
        ensure!(
            self.aligned(marker.x, b.center().x) && self.aligned(marker.y, b.top()),
            "White endpoint lost its hue coordinate: {marker:?} on {b:?}"
        );
        self.hit("color-mode", 2)?;
        self.resting_rail("color-mode", 3, 2, SEGMENT_INSET)?;
        self.hit("color-red", 0)?;
        self.hit("color-mode", 0)?;
        self.grid_still(start, &rects)?;
        ensure!(self.gallery().colors.tones[0].a == alpha);
        self.key("escape")?;
        self.settle();
        self.hit("end-ink", 0)?;
        let other = self.grid_rects("end-ink")?;
        self.hit("end-ink-palette-7", 11)?;
        self.grid_still("end-ink", &other)?;
        self.key("escape")?;
        self.settle();
        println!("Checked {size} picker: all 96 hovers, both wells, hue endpoints and opacity");
        Ok(())
    }
}
