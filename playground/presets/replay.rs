//! Exercise the actual Picker while the first visible row is far from zero.
use super::*;
use crate::check::Driver;
use anyhow::{Result, ensure};
use glass::capture::Pointer;

impl Driver<'_> {
    pub(crate) fn check_long_picker(&mut self) -> Result<()> {
        // A short menu can hide the difference between snapped row heights
        // and the nominal scroll offset. Put the selection on the last page.
        const CURRENT: usize = 50;
        let saved = self.view.update(self.cx, |view, cx| {
            let presets = &mut view.presets;
            let original = (presets.items.len(), presets.selected);
            let tuning = Tuning::current(cx);
            for i in original.0..55 {
                presets.add(&format!("Saved {i}"), tuning).unwrap();
            }
            presets.selected = CURRENT;
            cx.notify();
            original
        });
        self.settle();
        let trigger = self.rect("picker", 0)?;
        let card = self.rect("preset-card", 0)?;
        self.dispatch(Pointer::Move, trigger.center());
        self.draw(0.016);
        self.dispatch(Pointer::Down, trigger.center());
        self.draw(0.);
        self.dispatch(Pointer::Up, trigger.center());
        let mut last = 0;
        let mut worst = 0_f32;
        for ms in (8..=200).step_by(8).chain([225, 260, 300, 360, 450, 650]) {
            self.draw(f64::from(ms - last) / 1000.);
            last = ms;
            let row = self.rect("sheet-options", CURRENT)?;
            let drift =
                f32::from(row.center().y - trigger.center().y).abs() * self.w.scale_factor();
            worst = worst.max(drift);
            ensure!(
                drift <= 1.05
                    && self.rect("picker", 0)? == trigger
                    && self.rect("preset-card", 0)? == card,
                "Long picker drifted {drift:.3} physical pixels at {ms} ms, {row:?} over {trigger:?}"
            );
            if matches!(ms, 40 | 650) {
                self.save(&format!("long-picker-{ms}"))?;
            }
        }
        self.key("escape")?;
        self.settle();
        ensure!(self.view.read(self.cx).presets.selected == CURRENT);
        self.click(trigger.center());
        self.settle();
        self.click(self.at("sheet-options", CURRENT + 1)?);
        self.settle();
        ensure!(self.view.read(self.cx).presets.selected == CURRENT + 1);
        self.view.update(self.cx, |view, cx| {
            view.presets.items.truncate(saved.0);
            view.presets.selected = saved.1;
            cx.notify();
        });
        self.settle();
        println!("Long picker: maximum vertical drift {worst:.3} physical pixels across 31 frames");
        Ok(())
    }
}
