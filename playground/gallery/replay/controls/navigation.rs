use super::*;

impl Driver<'_> {
    pub(super) fn check_tabs(&mut self) -> Result<()> {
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
        ensure!(self.gallery().navigation_demo.tab == 3 && self.gallery().navigation_demo.read);
        self.hit("inline-tabs", 0)?;
        ensure!(self.gallery().navigation_demo.inline);
        Ok(())
    }
    pub(super) fn check_bars(&mut self) -> Result<()> {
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
        for _ in 0..3 {
            self.hit("next-folder", 0)?;
        }
        let row = self.rect("next-folder", 0)?;
        self.hit("folders-ancestors", 0)?;
        self.save("example-compact-path")?;
        self.key("escape")?;
        self.settle();
        ensure!(self.gallery().navigation_demo.depth == 3 && row == self.rect("next-folder", 0)?);
        self.hit("folders-ancestors", 0)?;
        self.key("down")?;
        self.key("enter")?;
        self.settle();
        ensure!(self.gallery().navigation_demo.depth == 1);
        self.hit("short-toolbar", 0)?;
        self.hit("folders", 0)?;
        ensure!(self.gallery().navigation_demo.depth == 0);
        Ok(())
    }
    pub(super) fn check_pages(&mut self) -> Result<()> {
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
        self.dispatch(Pointer::Drag, a);
        self.draw(0.016);
        ensure!(self.gallery().navigation_demo.preview == Some(0));
        self.dispatch(Pointer::Drag, b);
        self.draw(0.016);
        ensure!(self.gallery().navigation_demo.preview == Some(3));
        self.dispatch(Pointer::Up, b - point(px(0.), px(50.)));
        self.settle();
        ensure!(
            self.gallery().navigation_demo.preview.is_none()
                && self.gallery().navigation_demo.page == 0
        );
        // Fractional display scales can put the first pixel of a snapped
        // cell to the left of its nominal position. Check down and up there.
        for index in 0..4 {
            let slot = self.rect("dots", index)?;
            let edge = point(slot.left(), slot.center().y);
            let before = self.gallery().navigation_demo.page;
            self.dispatch(Pointer::Down, edge);
            self.draw(0.016);
            ensure!(
                self.gallery().navigation_demo.preview == Some(index)
                    && self.gallery().navigation_demo.page == before
                    && self.rect("dots", index)? == slot,
                "Page slot {index} moved or previewed the wrong page"
            );
            self.dispatch(Pointer::Up, edge);
            self.settle();
            ensure!(
                self.gallery().navigation_demo.preview.is_none()
                    && self.gallery().navigation_demo.page == index,
                "Page slot {index} did not commit its preview"
            );
        }
        self.hit("dots", 2)?;
        self.key("right")?;
        ensure!(self.gallery().navigation_demo.page == 3);
        Ok(())
    }
    pub(super) fn check_image(&mut self) -> Result<()> {
        self.hit("image-fill", 0)?;
        self.hit("image-zoom", 0)?;
        ensure!(!self.gallery().navigation_demo.fill && self.gallery().navigation_demo.zoom > 2.);
        self.hit("bay", 0)?;
        self.key("escape")?;
        ensure!(self.gallery().navigation_demo.zoom == 1.);
        Ok(())
    }
    pub(super) fn check_stacks(&mut self) -> Result<()> {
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
        Ok(())
    }
    pub(super) fn check_scrolling(&mut self) -> Result<()> {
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
        if !self.cx.reduce_motion() {
            // Displace once. A gliding wheel would legitimately minimize
            // the dock again after the click.
            let scroll = &self.gallery().reading.scroll;
            scroll.set_offset(scroll.offset() - point(px(0.), px(40.)));
            // Tap the small symbol while the fading full bar is still under
            // it. Keep the clock fixed between down and up on this frame.
            let mut clicked = false;
            for _ in 0..48 {
                let rects = &mut self.cx.global_mut::<glass::capture::Preview>().rects;
                rects.remove("travel-tabs-expand");
                rects.remove("travel-tabs");
                self.draw(0.004);
                if let Ok(button) = self.at("travel-tabs-expand", 0)
                    && self.rect("travel-tabs", 0).is_ok()
                    && button.x < wide.center().x
                {
                    for action in [Pointer::Move, Pointer::Down, Pointer::Up] {
                        self.dispatch(action, button);
                        self.draw(0.);
                    }
                    clicked = true;
                    break;
                }
            }
            ensure!(clicked, "Missing the tab bar crossfade");
            self.settle();
            ensure!(
                self.gallery().reading.tab == 2,
                "The fading tab bar changed destinations"
            );
            ensure!(
                self.rect("travel-tabs-dock", 1)?.size.width == wide.size.width,
                "The small button did not expand the bar"
            );
        }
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
        Ok(())
    }
}
