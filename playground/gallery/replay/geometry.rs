//! Verify the actual snapped GPUI layout and the rendered contour. Comparing
//! two draw strategies alone cannot detect an error shared by both.
use super::*;
use glass::surfaces::metrics::{SEGMENT_INSET, TAB_INSET};

mod colors;

impl Driver<'_> {
    fn aligned(&self, a: Pixels, b: Pixels) -> bool {
        f32::from((a - b).abs()) * self.w.scale_factor() < 1.1
    }

    /// Measure all four margins and the visible plane after the spring settles.
    /// The raised lens intentionally has different bounds during a drag.
    fn resting_rail(&self, id: &str, n: usize, active: usize, inset: f32) -> Result<()> {
        let planes = format!("{id}-planes");
        let outer = self.rect(&planes, 0)?;
        let thumb = self.rect(&planes, 1)?;
        let first = self.rect(id, 0)?;
        let last = self.rect(id, n - 1)?;
        let target = self.rect(id, active)?;
        let margins = [
            first.left() - outer.left(),
            outer.right() - last.right(),
            target.top() - outer.top(),
            outer.bottom() - target.bottom(),
        ];
        ensure!(
            margins.iter().all(|&m| self.aligned(m, px(inset))),
            "{id} margins {margins:?}, expected {inset} on each side"
        );
        for i in 1..n {
            let item = self.rect(id, i)?;
            ensure!(
                self.aligned(first.size.width, item.size.width)
                    && self.aligned(self.rect(id, i - 1)?.right(), item.left()),
                "{id} segments should meet and have equal widths, got {first:?} and {item:?}"
            );
        }
        ensure!(
            self.aligned(thumb.left(), target.left())
                && self.aligned(thumb.right(), target.right())
                && self.aligned(thumb.top(), target.top())
                && self.aligned(thumb.bottom(), target.bottom()),
            "{id} resting thumb {thumb:?} missed cell {target:?}"
        );
        Ok(())
    }

    fn centered_thumb(&self, id: &str, height: f32) -> Result<()> {
        let planes = format!("{id}-planes");
        let track = self.rect(&planes, 0)?;
        let thumb = self.rect(&planes, 1)?;
        ensure!(
            self.aligned(track.center().y, thumb.center().y)
                && self.aligned(thumb.size.height, px(height))
                && self.aligned(thumb.size.width, px(26.)),
            "{id} resting thumb {thumb:?} or track {track:?} changed"
        );
        Ok(())
    }

    fn hover_target(&mut self, id: &str, index: usize) -> Result<()> {
        self.dispatch(Pointer::Move, self.at(id, index)?);
        self.settle();
        Ok(())
    }

    /// These fixtures all have flat page backgrounds. Compare a pixel just
    /// inside each corner with the backdrop alongside it, in the same frame.
    fn clear_corners(&self, id: &str, a: Bounds<Pixels>, b: Bounds<Pixels>) -> Result<()> {
        let image = self.w.render_to_image()?;
        let scale = self.w.scale_factor();
        let edge = |v: Pixels| (f32::from(v) * scale).round() as i32;
        for (x, dir) in [(edge(a.left()), 1), (edge(b.right()) - 1, -1)] {
            for (y, step) in [(edge(a.top()), 1), (edge(b.bottom()) - 1, -1)] {
                // A smaller radius over a larger one can clear the extreme tip
                // and still leave visible wedges a few pixels down the arc.
                let reach = if Palette::get(self.cx).glass {
                    (3.5 * scale).floor() as i32
                } else {
                    0
                };
                for offset in 0..=reach {
                    let y = y + step * offset;
                    let sample = |x: i32| image.get_pixel_checked(x as u32, y as u32);
                    let Some(inside) = sample(x + dir * offset) else {
                        anyhow::bail!("{id} corner is off screen: {x},{y}")
                    };
                    let Some(outside) = sample(x - dir * (4. * scale).ceil() as i32) else {
                        anyhow::bail!("{id} page sample is off screen")
                    };
                    ensure!(
                        inside.0[..3]
                            .iter()
                            .zip(outside.0)
                            .all(|(&i, o)| i.abs_diff(o) <= 2),
                        "{id} leaks at {x},{y} (inset {offset}): {inside:?} against {outside:?}"
                    );
                }
            }
        }
        Ok(())
    }

    fn group_corners(&self, id: &str, last: usize) -> Result<()> {
        self.clear_corners(id, self.rect(id, 0)?, self.rect(id, last)?)
    }

    /// A capsule painted inside a half stepper or a key leaves an unlit wedge.
    /// Sample away from the glyph and outside that erroneous capsule.
    fn check_highlight(&mut self, id: &str, index: usize, dx: f32, dy: f32) -> Result<()> {
        let b = self.rect(id, index)?;
        let scale = self.w.scale_factor();
        let x = (f32::from(b.left() + px(dx)) * scale).round() as u32;
        let y = (f32::from(b.top() + px(dy)) * scale).round() as u32;
        let before = *self.w.render_to_image()?.get_pixel(x, y);
        self.hover_target(id, index)?;
        let after = *self.w.render_to_image()?.get_pixel(x, y);
        ensure!(
            before.0[..3]
                .iter()
                .zip(after.0)
                .any(|(&a, b)| a.abs_diff(b) >= 3),
            "{id} hover misses the host contour at {x},{y}: {before:?} -> {after:?}"
        );
        Ok(())
    }

    // When the leading or trailing cap crosses a rounded track, its corner
    // pixels must stay much closer to the card than the middle of that cap.
    fn check_progress_caps(&mut self) -> Result<()> {
        self.hit("unknown", 0)?;
        let bar = self.rect("transfer-track", 0)?;
        let scale = self.w.scale_factor();
        let edge = |v: Pixels| (f32::from(v) * scale).round() as u32;
        let xs = [edge(bar.left()), edge(bar.right()) - 1];
        let top = edge(bar.top());
        let last = edge(bar.bottom()) - 1;
        let mid = u32::midpoint(top, last);
        let mut reached = [false; 2];
        let still = self.cx.reduce_motion();
        let mut previous = None;
        let frames = if still { 2 } else { 6 };
        for _ in 0..frames {
            self.draw(1. / 6.);
            let frame = self.w.render_to_image()?;
            let sample = |x, y| frame.get_pixel(x, y).0;
            if still {
                let row: Vec<_> = (xs[0]..=xs[1]).map(|x| sample(x, mid)).collect();
                if let Some(first) = &previous {
                    ensure!(&row == first, "Progress moved under reduced motion");
                }
                previous = Some(row);
                continue;
            }
            for (i, &x) in xs.iter().enumerate() {
                let bg = sample(x, top - 3);
                let delta = |y| {
                    sample(x, y)
                        .into_iter()
                        .zip(bg)
                        .map(|(a, b)| a.abs_diff(b))
                        .max()
                        .unwrap()
                };
                let depth = delta(mid);
                ensure!(
                    delta(top).max(delta(last)) <= depth / 2 + 5,
                    "Square progress cap at {x},{mid} against {bg:?} with depth {depth}"
                );
                reached[i] |= depth > 45;
            }
        }
        ensure!(
            still || reached == [true, true],
            "Progress missed an end: {reached:?}"
        );
        Ok(())
    }

    pub(super) fn check_geometry(&mut self, demo: Demo, compact: bool) -> Result<()> {
        let size = if compact { "compact" } else { "wide" };
        match demo {
            Demo::Histogram => {
                let first = self.rect("walk-time", 0)?;
                let last = self.rect("walk-time", 5)?;
                ensure!(
                    first.size.width >= px(32.)
                        && self.aligned(first.bottom(), last.bottom())
                        && self.aligned(first.size.width, last.size.width)
                        && last.right() <= self.w.viewport_size().width,
                    "Histogram bins clipped or misaligned in {size} layout"
                );
            }
            Demo::Picker if compact => {
                self.open_panel("latency-help")?;
                self.save("compact-popover")?;
                self.key("escape")?;
                self.settle();
                ensure!(!self.gallery().selection.notes);
            }
            Demo::Metrics => {
                self.hover_target("figures", 0)?;
                self.group_corners("figures", 2)?;
                self.hit("figures", 2)?;
                self.group_corners("figures", 2)?;
                self.resting_rail("view", 3, 2, 2.)?;
                self.resting_rail("metrics-period", 2, 0, SEGMENT_INSET)?;
                self.save(&format!("{size}-metric-end"))?;
            }
            Demo::Table => {
                self.hit("route-1", 0)?;
                for i in 0..3 {
                    if i != 0 {
                        self.hit("table-tabs", i)?;
                    }
                    let detail = self.rect("route-detail", 0)?;
                    let row = self.rect("route-1", 0)?;
                    let next = self.rect("route-2", 0)?;
                    // The indent below the disclosure must be uninterrupted.
                    // A bottom rule or a nested callout changes this column.
                    let image = self.w.render_to_image()?;
                    let edge = |v: Pixels| (f32::from(v) * self.w.scale_factor()).round() as u32;
                    let x = edge(row.left() + px(7.));
                    let y = edge(row.bottom()) + 1;
                    let paper = image.get_pixel(x, y);
                    ensure!(
                        (y..edge(detail.bottom())).all(|i| image.get_pixel(x, i) == paper),
                        "A divider or second background separates the detail from its row"
                    );
                    self.resting_rail("table-tabs", 3, i, SEGMENT_INSET)?;
                    ensure!(
                        detail.top() >= row.bottom()
                            && detail.bottom() + px(9.) <= next.top()
                            && detail.left() < row.left()
                            && detail.size.height > px(15.),
                        "Detail should sit under the parent with breathing room before the next rule: {row:?} {detail:?} {next:?}"
                    );
                }
                self.save(&format!("{size}-table-detail"))?;
            }
            Demo::Stepper => {
                let left = self.rect("copies", 0)?;
                let right = self.rect("copies", 2)?;
                ensure!(
                    self.aligned(left.right(), right.left())
                        && self.aligned(left.size.width, right.size.width)
                );
                self.check_highlight("copies", 2, 2.5, 5.)?;
                self.save(&format!("{size}-stepper-hover"))?;
            }
            Demo::Progress => self.check_progress_caps()?,
            Demo::Segments => {
                self.resting_rail("visit-period", 3, 1, SEGMENT_INSET)?;
                self.resting_rail("visit-view", 3, 0, SEGMENT_INSET)?;
                self.hit("visit-view", 2)?;
                self.resting_rail("visit-view", 3, 2, SEGMENT_INSET)?;
            }
            Demo::Switches => {
                self.centered_thumb("volume-slider", 18.)?;
                self.centered_thumb("volume-mute", 16.)?;
                return Ok(());
            }
            Demo::Tabs => {
                self.resting_rail("destinations", 4, 0, TAB_INSET)?;
                self.hit("destinations", 3)?;
                self.resting_rail("destinations", 4, 3, TAB_INSET)?;
                // Inspect the first frame after changing cell geometry before
                // a second render or a spring can mask a stale selection.
                self.click(self.at("inline-tabs", 0)?);
                self.resting_rail("destinations", 4, 3, SEGMENT_INSET)?;
                self.settle();
                self.resting_rail("destinations", 4, 3, SEGMENT_INSET)?;
            }
            Demo::Scrolling => {
                self.resting_rail("travel-tabs", 3, 0, TAB_INSET)?;
                let bounds = self.gallery().reading.scroll.bounds();
                self.clear_corners("travel-read", bounds, bounds)?;
                return Ok(());
            }
            Demo::Image => {
                self.group_corners("bay", 0)?;
                self.hit("image-zoom", 0)?;
                self.group_corners("bay", 0)?;
                let b = self.rect("bay", 0)?;
                let limit = point(b.right() - px(6.), b.bottom() - px(6.));
                self.dispatch(Pointer::Down, b.center());
                self.draw(0.02);
                self.dispatch(Pointer::Drag, limit);
                self.draw(0.05);
                self.dispatch(Pointer::Up, limit);
                self.settle();
                self.group_corners("bay", 0)?;
                self.save(&format!("{size}-image-zoomed"))?;
            }
            Demo::Colors => self.check_color_layout(size)?,
            Demo::Keyboard => {
                self.check_highlight("pad-1", 4, 4.5, 4.5)?;
                let at = self.at("pad-1", 4)?;
                self.dispatch(Pointer::Down, at);
                self.draw(0.016);
                self.draw(0.09);
                self.save(&format!("{size}-key-down"))?;
                self.dispatch(Pointer::Up, at);
                self.settle();
            }
            Demo::Edit => {
                self.hover_target("albums", 0)?;
                self.group_corners("albums", 3)?;
                self.hit("albums", 3)?;
                self.group_corners("albums", 3)?;
                self.save(&format!("{size}-album-end"))?;
                let top = self.rect("albums", 0)?;
                let bottom = self.rect("albums", 3)?;
                let grip = point(bottom.right() - px(24.), bottom.center().y);
                self.dispatch(Pointer::Down, grip);
                self.draw(0.02);
                for y in [top.center().y, bottom.center().y] {
                    self.dispatch(Pointer::Drag, point(grip.x, y));
                    self.settle();
                    self.clear_corners("dragged album", top, bottom)?;
                }
                self.key("escape")?;
                self.dispatch(Pointer::Up, grip);
                self.settle();
                ensure!(
                    self.gallery().inbox.albums == [0, 1, 2, 3],
                    "Cancelling reordered the list"
                );
            }
            _ => return Ok(()),
        }
        self.hit("reset-example", 0)
    }
}
