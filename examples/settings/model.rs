//! Adapt the fields and validation here. The preview reads only the draft.
use gpui_liquid_glass::surfaces::Scene;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Style {
    pub cover: Scene,
    pub size: u8,
    pub location: bool,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            cover: Scene::Tide,
            size: 16,
            location: true,
        }
    }
}

impl Style {
    pub fn scale(self) -> f32 {
        f32::from(self.size - 14) / 8.
    }

    pub fn set_scale(&mut self, fraction: f32) {
        self.size = 14 + (fraction.clamp(0., 1.) * 8.).round() as u8;
    }
}

#[derive(Default)]
pub struct Editor {
    pub draft: Style,
    pub applied: Style,
}

impl Editor {
    pub fn dirty(&self) -> bool {
        self.draft != self.applied
    }

    pub fn apply(&mut self) -> Option<Style> {
        if !self.dirty() {
            return None;
        }
        self.applied = self.draft;
        Some(self.applied)
    }

    pub fn discard(&mut self) {
        self.draft = self.applied;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_is_isolated_and_discard_uses_the_last_commit() {
        let mut edit = Editor::default();
        edit.draft.set_scale(1.);
        assert_eq!(edit.applied.size, 16);
        assert_eq!(edit.apply().unwrap().size, 22);
        assert!(edit.apply().is_none());
        edit.draft.location = false;
        edit.draft.set_scale(-1.);
        assert_eq!(edit.draft.size, 14);
        edit.discard();
        assert_eq!(edit.draft.size, 22);
        assert!(edit.draft.location);
        assert!(!edit.dirty());
    }

    #[test]
    fn slider_steps_round_trip() {
        let mut style = Style::default();
        for step in 0..=8 {
            let f = step as f32 / 8.;
            style.set_scale(f);
            assert_eq!(style.scale(), f);
        }
    }
}
