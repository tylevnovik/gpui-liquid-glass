use super::*;

mod buttons;
mod collection;
mod input;
mod materials;
mod navigation;
mod presentation;
mod selection;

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
            // These pages share the original cross-page workflow in interact().
            Demo::Charts
            | Demo::Graph
            | Demo::Metrics
            | Demo::Timeline
            | Demo::Table
            | Demo::Pagination
            | Demo::Split
            | Demo::Autocomplete
            | Demo::Form
            | Demo::Menu
            | Demo::Empty
            | Demo::Shell
            | Demo::Ranking
            | Demo::Drop => return Ok(false),
            Demo::Buttons => self.check_buttons()?,
            Demo::Stepper => self.check_stepper()?,
            Demo::Progress => self.check_progress()?,
            Demo::Segments => self.check_segments()?,
            Demo::Switches => self.check_switches()?,
            Demo::Labels => self.check_labels()?,
            Demo::Lockups => self.check_lockups()?,
            Demo::Tabs => self.check_tabs()?,
            Demo::Bars => self.check_bars()?,
            Demo::Pages => self.check_pages()?,
            Demo::Image => self.check_image()?,
            Demo::Stacks => self.check_stacks()?,
            Demo::Scrolling => self.check_scrolling()?,
            Demo::Calendar => self.check_calendar()?,
            Demo::Wheels => self.check_wheels()?,
            Demo::Colors => self.check_colors()?,
            Demo::Fonts => self.check_fonts()?,
            Demo::Picker => self.check_picker()?,
            Demo::Photos => self.check_photos()?,
            Demo::Documents => self.check_documents()?,
            Demo::Search => self.check_search()?,
            Demo::Fields => self.check_fields()?,
            Demo::Code => self.check_code()?,
            Demo::Paste => self.check_paste()?,
            Demo::Formatting => self.check_formatting()?,
            Demo::Keyboard => self.check_keyboard()?,
            Demo::EditMenu => self.check_edit_menu()?,
            Demo::Prefs => self.check_prefs()?,
            Demo::Edit => self.check_edit()?,
            Demo::Refresh => self.check_refresh()?,
            Demo::Grid => self.check_grid()?,
            Demo::Tree => self.check_tree()?,
            Demo::Well => self.check_well()?,
            Demo::Columns => self.check_columns()?,
            Demo::Alerts => self.check_alerts()?,
            Demo::Sheets => self.check_sheets()?,
            Demo::Actions => self.check_actions()?,
            Demo::Activity => self.check_activity()?,
            Demo::Context => self.check_context()?,
            Demo::BarMenu => self.check_bar_menu()?,
            Demo::Inspector => self.check_inspector()?,
            Demo::Group => self.check_group()?,
            Demo::Effects => self.check_effects()?,
            Demo::Viewer => self.check_viewer()?,
            Demo::Web => self.check_web()?,
        }
        Ok(true)
    }
}
