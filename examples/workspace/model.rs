//! Data and selection policy. No GPUI window is needed to test these rules.
use gpui_liquid_glass::{gpui::SharedString, surfaces::Scene};
use std::collections::HashSet;

// Both literals and runtime Strings convert with .into(). Cloning a note
// for a visible row shares the underlying text.
#[derive(Clone)]
pub struct Note {
    pub id: SharedString,
    pub title: SharedString,
    pub place: SharedString,
    pub date: SharedString,
    pub cover: Scene,
    pub body: SharedString,
}

#[derive(Default)]
pub struct Library {
    pub notes: Vec<Note>,
    pub visible: Vec<usize>,
    pub saved: HashSet<SharedString>,
    pub saved_only: bool,
    pub query: String,
    cursor: Option<usize>,
}

impl Library {
    pub fn replace(&mut self, notes: Vec<Note>) -> Result<(), &'static str> {
        let mut keys = HashSet::new();
        for n in &notes {
            if n.id.trim().is_empty() || !keys.insert(n.id.clone()) || n.title.trim().is_empty() {
                return Err(crate::words::INVALID);
            }
        }
        let old = self.selected();
        self.saved.retain(|id| keys.contains(id));
        self.notes = notes;
        self.rebuild(old);
        Ok(())
    }

    // Rebuild on data, query or filter changes. Never scan the data in render().
    pub fn filter(&mut self) {
        self.rebuild(self.selected());
    }

    fn rebuild(&mut self, old: Option<SharedString>) {
        let term = self.query.trim().to_lowercase();
        self.visible.clear();
        self.visible.extend(
            self.notes
                .iter()
                .enumerate()
                .filter(|(_, n)| !self.saved_only || self.saved.contains(&n.id))
                .filter(|(_, n)| {
                    term.is_empty()
                        || [&n.title, &n.place, &n.body]
                            .iter()
                            .any(|v| v.to_lowercase().contains(&term))
                })
                .map(|(i, _)| i),
        );
        self.cursor = self
            .visible
            .iter()
            .position(|&i| Some(&self.notes[i].id) == old.as_ref())
            .or_else(|| (!self.visible.is_empty()).then_some(0));
    }

    pub fn position(&self) -> Option<usize> {
        self.cursor
    }

    pub fn selected(&self) -> Option<SharedString> {
        self.position()
            .map(|i| self.notes[self.visible[i]].id.clone())
    }

    pub fn select(&mut self, index: usize) {
        if index < self.visible.len() {
            self.cursor = Some(index);
        }
    }

    pub fn current(&self) -> Option<Note> {
        self.position().map(|i| self.notes[self.visible[i]].clone())
    }

    pub fn toggle_saved(&mut self) -> Option<bool> {
        let id = self.selected()?;
        let saved = !self.saved.remove(&id);
        if saved {
            self.saved.insert(id);
        }
        if self.saved_only {
            self.filter();
        }
        Some(saved)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Vec<Note> {
        ["a", "b"]
            .map(|id| Note {
                id: String::from(id).into(),
                title: "Same title".into(),
                place: "".into(),
                date: "".into(),
                cover: Scene::Tide,
                body: "北岸".into(),
            })
            .into()
    }

    #[test]
    fn selection_survives_reordering_and_invalid_input_is_atomic() {
        let mut data = Library::default();
        let mut notes = fixture();
        data.replace(notes.clone()).unwrap();
        let first = data.selected();
        notes.reverse();
        data.replace(notes.clone()).unwrap();
        assert_eq!(data.selected(), first);
        notes.push(notes[0].clone());
        assert!(data.replace(notes).is_err());
        assert_eq!(data.selected(), first);
    }

    #[test]
    fn a_filter_can_hide_but_never_remove_a_saved_duplicate() {
        let mut data = Library::default();
        data.replace(fixture()).unwrap();
        data.select(1);
        assert_eq!(data.toggle_saved(), Some(true));
        data.saved_only = true;
        data.query = "no-match".into();
        data.filter();
        assert!(data.visible.is_empty());
        assert_eq!(data.saved, HashSet::from(["b".into()]));
        data.query.clear();
        data.filter();
        assert_eq!(data.selected(), Some("b".into()));
    }

    #[test]
    fn removing_the_last_saved_note_leaves_a_recoverable_empty_list() {
        let mut data = Library::default();
        data.replace(fixture()).unwrap();
        assert_eq!(data.toggle_saved(), Some(true));
        data.saved_only = true;
        data.filter();
        assert_eq!(data.visible.len(), 1);
        assert_eq!(data.toggle_saved(), Some(false));
        assert!(data.current().is_none());
        data.saved_only = false;
        data.filter();
        assert!(data.current().is_some());
    }

    #[test]
    fn empty_then_single_row_and_multilingual_search() {
        let mut data = Library::default();
        data.replace(vec![]).unwrap();
        assert_eq!(data.toggle_saved(), None);
        data.replace(vec![fixture().remove(0)]).unwrap();
        for query in [" 北岸 ", "sAME", ""] {
            data.query = query.into();
            data.filter();
            assert_eq!(data.selected(), Some("a".into()));
        }
    }
}
