//! Actions go through the window's normal event dispatch. Only inspect view
//! state after dispatch, so a static screenshot cannot satisfy this check.
use super::*;
use crate::check::Driver;
use anyhow::{Result, ensure};
use glass::capture::Pointer;

mod controls;
mod geometry;
mod web;

impl Driver<'_> {
    // A fast development pass by page name. --verify always runs every page.
    pub(crate) fn tour(&mut self, compact: bool) -> Result<()> {
        let requested = std::env::var("GLASS_TOUR")
            .unwrap_or_default()
            .to_lowercase();
        let pages = Demo::ALL
            .iter()
            .copied()
            .filter(|d| {
                requested
                    .split(',')
                    .any(|word| d.name().to_lowercase().contains(word.trim()))
            })
            .collect::<Vec<_>>();
        ensure!(!pages.is_empty(), "No matching demo page");
        if compact {
            appearance::set_mode(glass::Mode::Dark, self.w, self.cx);
            appearance::set_motion(Motion::Reduced, self.w, self.cx);
        }
        self.settle();
        self.hit("view", 2)?;
        for page in pages {
            self.demo(page)?;
            self.save(&format!(
                "{}-{:?}",
                if compact { "compact" } else { "wide" },
                page
            ))?;
            self.check_geometry(page, compact)?;
            if !compact {
                self.exercise_page(page)?;
                self.hit("reset-example", 0)?;
            }
        }
        self.hit("view", 0)
    }
    fn gallery(&self) -> &Gallery {
        self.view.read(self.cx).gallery.read(self.cx)
    }
    fn secondary(&mut self, id: &str) -> Result<()> {
        let position = self.at(id, 0)?;
        self.dispatch(Pointer::Move, position);
        self.draw(0.02);
        for input in [
            PlatformInput::MouseDown(MouseDownEvent {
                button: MouseButton::Right,
                position,
                click_count: 1,
                ..Default::default()
            }),
            PlatformInput::MouseUp(MouseUpEvent {
                button: MouseButton::Right,
                position,
                click_count: 1,
                ..Default::default()
            }),
        ] {
            self.w.dispatch_event(input, self.cx);
            self.draw(0.02);
        }
        self.settle();
        Ok(())
    }
    fn hit(&mut self, id: &str, index: usize) -> Result<()> {
        let at = self.at(id, index)?;
        let screen = self.w.viewport_size();
        ensure!(
            at.x > px(0.) && at.x < screen.width && at.y > px(0.) && at.y < screen.height,
            "Offscreen {id} {index} at {at:?}"
        );
        self.click(at);
        self.settle();
        Ok(())
    }
    pub(crate) fn demo(&mut self, demo: Demo) -> Result<()> {
        let index = demo.position();
        let rail = &self.gallery().navigation.scroll;
        let bounds = rail.bounds();
        let target = self.rect("component-list", index)?;
        if target.top() < bounds.top() || target.bottom() > bounds.bottom() {
            let mut offset = rail.offset();
            offset.y = (offset.y + bounds.center().y - target.center().y)
                .clamp(-rail.max_offset().y, px(0.));
            rail.set_offset(offset);
            self.settle();
        }
        self.hit("component-list", index)?;
        ensure!(
            self.gallery().current == demo,
            "Could not navigate to {demo:?}, got {:?}",
            self.gallery().current
        );
        Ok(())
    }
    pub(crate) fn gallery_frames(&mut self, compact: bool) -> Result<()> {
        self.hit("view", 2)?;
        ensure!(
            self.view.read(self.cx).page == Page::Components,
            "Component gallery missing"
        );
        let prefix = if compact { "compact-demo" } else { "demo" };
        for &demo in Demo::ALL {
            self.demo(demo)?;
            self.save(&format!(
                "{prefix}-{:02}-{}",
                demo as usize + 1,
                demo.name().replace(' ', "-").to_lowercase()
            ))?;
            self.check_geometry(demo, compact)?;
            if !compact && self.exercise_page(demo)? {
                self.hit("reset-example", 0)?;
            }
        }
        if !compact {
            self.interact()?;
        }
        self.hit("view", 0)?;
        println!(
            "Checked {} component pages in the {} layout",
            Demo::ALL.len(),
            if compact { "compact" } else { "wide" }
        );
        Ok(())
    }
    fn interact(&mut self) -> Result<()> {
        self.demo(Demo::Charts)?;
        self.hit("chart-points", 2)?;
        ensure!(
            self.gallery().visuals.point == Some(2),
            "No chart selection"
        );
        self.hit("chart-kind", 1)?;
        ensure!(self.gallery().visuals.kind == 1);
        self.save("example-bars")?;
        self.hit("chart-kind", 2)?;
        self.hit("heat-row-Noon", 5)?;
        ensure!(
            self.gallery().visuals.point == Some(12),
            "Heatmap selection failed"
        );
        self.save("example-heat")?;
        self.hit("reset-example", 0)?;
        ensure!(self.gallery().visuals.point.is_none() && self.gallery().visuals.kind == 0);
        self.demo(Demo::Graph)?;
        let (nodes, edges, _) = self.gallery().graph.sample(self.cx);
        ensure!(nodes.len() == 8 && edges.len() == 9);
        self.dispatch(Pointer::Move, edges[1]);
        self.draw(0.055);
        ensure!(
            !self.gallery().graph.sample(self.cx).2.is_empty(),
            "Missing graph hover"
        );
        self.key("tab")?;
        ensure!(
            self.gallery().graph.focused(self.w) == Some(0),
            "Tab should enter the first node"
        );
        self.key("right")?;
        ensure!(self.gallery().graph.focused(self.w) == Some(1));
        self.key("tab")?;
        ensure!(
            self.gallery().graph.focused(self.w).is_none(),
            "Tab should leave the graph"
        );
        self.key("shift-tab")?;
        ensure!(
            self.gallery().graph.focused(self.w) == Some(0),
            "Shift+Tab should return to the graph"
        );
        self.key("escape")?;
        ensure!(
            self.gallery().focus.is_focused(self.w),
            "Esc should return focus to the page"
        );
        self.click(nodes[2]);
        self.settle();
        ensure!(self.gallery().visuals.active.as_deref() == Some("Bridge"));
        self.key("right")?;
        self.key("enter")?;
        ensure!(
            self.gallery().visuals.active.as_deref() == Some("Grove"),
            "Graph navigation missed target"
        );
        self.key("escape")?;
        self.hit("graph-arrows", 1)?;
        ensure!(self.gallery().visuals.directed);
        self.save("example-graph")?;
        self.demo(Demo::Metrics)?;
        self.hit("metrics-period", 1)?;
        self.hit("figures", 2)?;
        ensure!(self.gallery().visuals.quarter && self.gallery().visuals.metric == 2);
        self.demo(Demo::Timeline)?;
        self.hit("milestone-b", 0)?;
        self.hit("timeline-order", 1)?;
        ensure!(self.gallery().visuals.milestone == Some(1) && self.gallery().visuals.reversed);
        self.save("example-timeline")?;
        self.demo(Demo::Table)?;
        self.hit("route-1", 0)?;
        self.hit("sort", 1)?;
        self.hit("sort", 1)?;
        self.hit("table-tabs", 2)?;
        ensure!(
            self.gallery().data.expanded == Some(1)
                && self.gallery().data.group == Some(3)
                && self.gallery().data.direction == Direction::Descending
                && self.gallery().data.sort == 1,
            "Sorting, grouping or expansion lost the selection"
        );
        self.save("example-table")?;
        self.demo(Demo::Pagination)?;
        self.hit("pages", 1)?;
        ensure!(
            self.gallery().inputs.editor.is_some(),
            "Jump did not enter edit mode"
        );
        self.key("up")?;
        self.key("escape")?;
        ensure!(self.gallery().inputs.editor.is_none() && self.gallery().inputs.offset == 0);
        self.hit("pages", 1)?;
        let from = self.on_rail("page-slider", 0.02)?;
        let to = self.on_rail("page-slider", 0.6)?;
        self.dispatch(Pointer::Move, from);
        self.draw(0.025);
        self.dispatch(Pointer::Down, from);
        self.draw(0.04);
        self.dispatch(Pointer::Drag, to);
        self.draw(0.06);
        let preview = self.gallery().inputs.editor.and_then(|e| e.preview);
        ensure!(
            preview.is_some_and(|n| n > 50) && self.gallery().inputs.offset == 0,
            "Drag must only preview, got {preview:?}"
        );
        self.save("example-paging")?;
        self.dispatch(Pointer::Up, to);
        self.settle();
        ensure!(
            Some(self.gallery().pages().page()) == preview
                && self.gallery().inputs.editor.is_none()
        );
        self.hit("pager-density", 2)?;
        ensure!(self.gallery().inputs.density == 2);
        self.hit("reset-example", 0)?;
        self.demo(Demo::Split)?;
        self.hit("places", 3)?;
        self.key("down")?;
        ensure!(
            self.gallery().data.current == 4,
            "Arrow navigation missed item"
        );
        self.key("end")?;
        self.settle();
        ensure!(
            self.gallery().data.current == data::PLACES.len() - 1
                && self.gallery().split.list.scroll.offset().y < px(0.)
        );
        ensure!(self.gallery().split.detail.scroll.offset().y == px(0.));
        self.hit("split-compact", 1)?;
        ensure!(self.gallery().data.compact);
        let detail = self.gallery().split.detail.scroll.bounds().center();
        let list_y = self.gallery().split.list.scroll.offset().y;
        let outer = self.gallery().document.scroll.offset();
        self.dispatch(Pointer::Move, detail);
        self.draw(0.016);
        self.w.dispatch_event(
            PlatformInput::Scroll(ScrollEvent {
                position: detail,
                delta: ScrollDelta::Lines(point(0., -3.)),
                ..Default::default()
            }),
            self.cx,
        );
        self.settle();
        ensure!(
            self.gallery().split.detail.scroll.offset().y < px(0.)
                && self.gallery().split.list.scroll.offset().y == list_y
                && self.gallery().document.scroll.offset() == outer,
            "Wheel must only scroll the detail"
        );
        self.save("example-split")?;
        self.demo(Demo::Autocomplete)?;
        self.hit("browse-cities", 0)?;
        ensure!(self.gallery().inputs.tag_open);
        self.key("down")?;
        ensure!(self.gallery().inputs.highlight == 1);
        self.save("example-suggestions")?;
        self.hit("tag-search-rows", 1)?;
        ensure!(self.gallery().inputs.tags == [1] && !self.gallery().inputs.tag_open);
        self.hit("city-chips", 0)?;
        ensure!(self.gallery().inputs.tags.is_empty());
        self.demo(Demo::Form)?;
        self.hit("submit-task", 0)?;
        ensure!(self.gallery().inputs.problem);
        self.hit("reminder", 1)?;
        self.hit("priority-button", 0)?;
        self.hit("sheet-options", 2)?;
        ensure!(self.gallery().inputs.priority == 2 && self.gallery().inputs.reminder);
        self.demo(Demo::Menu)?;
        self.hit("undo", 0)?;
        ensure!(self.gallery().inputs.commands.is_empty());
        for i in 1..=2 {
            self.hit("stops-button", 0)?;
            if i == 1 {
                self.save("example-actions")?;
            }
            self.hit("sheet-options", 1)?;
            ensure!(
                self.gallery().inputs.commands.len() == i
                    && self.gallery().inputs.commands[i - 1] == "Harbor",
                "The same action must run twice"
            );
        }
        self.hit("undo", 0)?;
        ensure!(self.gallery().inputs.commands.len() == 1);
        self.demo(Demo::Empty)?;
        self.hit("empty-modes", 2)?;
        self.hit("empty-action", 0)?;
        ensure!(self.gallery().data.empty == 2 && self.gallery().data.restored);
        self.demo(Demo::Shell)?;
        self.hit("shell-folders", 1)?;
        ensure!(self.gallery().data.folder == 2);
        self.hit("shell-toggle", 0)?;
        ensure!(self.gallery().collapsed);
        self.save("example-shell")?;
        self.hit("shell-home", 0)?;
        self.hit("collapse", 0)?;
        ensure!(self.gallery().data.folder == 0 && !self.gallery().collapsed);
        self.demo(Demo::Ranking)?;
        self.hit("habitats", 0)?;
        self.hit("rank-order", 1)?;
        ensure!(self.gallery().rank == Some(0) && self.gallery().ascending);
        self.hit("habitats", 0)?;
        ensure!(
            self.gallery().rank == Some(4),
            "Sorted rows must keep their identity"
        );
        self.demo(Demo::Drop)?;
        self.hit("import-kind", 1)?;
        self.hit("file-sample", 0)?;
        ensure!(self.gallery().dropped.as_deref() == Some("1 image filename(s) out of 2 items"));
        self.hit("import-kind", 0)?;
        let position = self.at("drop-zone", 0)?;
        let paths = ExternalPaths(vec!["demo.png".into()].into());
        for e in [
            FileDropEvent::Entered { position, paths },
            FileDropEvent::Pending { position },
            FileDropEvent::Submit { position },
        ] {
            self.w.dispatch_event(PlatformInput::FileDrop(e), self.cx);
            self.draw(0.02);
        }
        ensure!(
            self.gallery().dropped.as_deref() == Some("1 file(s) received"),
            "No drop"
        );
        for &demo in Demo::ALL {
            self.demo(demo)?;
            self.hit("reset-example", 0)?;
        }
        println!(
            "Verified chart, heatmap, graph focus, metrics, timeline, sorting, paging, two panes, suggestions, form, commands, recovery and shell"
        );
        Ok(())
    }
    fn type_into(&mut self, field: fn(&Gallery) -> &Entity<InputState>, value: &str) {
        let field = field(self.gallery()).clone();
        field.update(self.cx, |f, cx| {
            f.select_all(self.w, cx);
            f.replace_text_in_range(None, value, self.w, cx);
        });
        self.draw(0.03);
    }
    pub(crate) fn gallery_input(&mut self, phase: u64) -> Result<()> {
        match phase {
            0 => {
                self.hit("view", 2)?;
                self.key("ctrl-f")?;
                self.type_into(|g| &g.query, "form");
            }
            1 => {
                ensure!(
                    self.gallery().matches().next() == Some(Demo::Form)
                        && self
                            .gallery()
                            .matches()
                            .any(|item| item == Demo::Formatting),
                    "Component filter not updated"
                );
                self.key("enter")?;
            }
            2 => {
                ensure!(
                    self.gallery().current == Demo::Form,
                    "Enter did not open filtered demo"
                );
                self.key("ctrl-f")?;
                self.key("escape")?;
            }
            3 => {
                ensure!(self.gallery().filter.is_empty());
                self.hit("task-name", 0)?;
                self.type_into(|g| &g.task, "Print the guide");
            }
            4 => self.key("enter")?,
            5 => {
                ensure!(
                    self.gallery()
                        .inputs
                        .submitted
                        .as_ref()
                        .is_some_and(|s| s.contains("Print the guide")),
                    "Task did not submit"
                );
                self.save("typed-task")?;
                self.hit("reset-example", 0)?;
                self.demo(Demo::Pagination)?;
                self.hit("pages", 1)?;
                self.type_into(|g| &g.page, "126");
                self.key("enter")?;
            }
            6 => {
                ensure!(
                    self.gallery().inputs.editor.is_some_and(|e| e.invalid)
                        && self.gallery().inputs.offset == 0,
                    "Invalid page changed the selection"
                );
                self.type_into(|g| &g.page, "１２");
                self.key("up")?;
                self.key("enter")?;
            }
            7 => {
                ensure!(
                    self.gallery().pages().page() == 13,
                    "Full-width page and arrow input failed"
                );
                self.hit("reset-example", 0)?;
                self.demo(Demo::Autocomplete)?;
                self.hit("browse-cities", 0)?;
                self.type_into(|g| &g.tag_input, "Japan");
            }
            8 => {
                ensure!(
                    self.gallery().city_options() == [1, 4],
                    "Typed suggestion filter failed"
                );
                self.key("down")?;
                self.key("enter")?;
            }
            9 => {
                ensure!(
                    self.gallery().inputs.tags == [4] && !self.gallery().inputs.tag_open,
                    "Suggestion Enter must commit once"
                );
                self.hit("reset-example", 0)?;
                self.demo(Demo::Shell)?;
                self.hit("collection-search", 0)?;
                self.type_into(|g| &g.search, "photos");
            }
            10 => {
                ensure!(
                    self.gallery().lookup == "photos",
                    "Collection filter not updated"
                );
                self.hit("shell-folders", 0)?;
                ensure!(self.gallery().data.folder == 3, "Incorrect filtered result");
            }
            11 => {
                ensure!(self.gallery().lookup.is_empty());
                self.hit("reset-example", 0)?;
                self.hit("view", 0)?;
                println!(
                    "Verified component search, form submission, invalid and full-width page input, typed suggestions and collection search"
                );
            }
            _ => unreachable!(),
        }
        Ok(())
    }
}
