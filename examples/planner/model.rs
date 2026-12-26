//! Session rules. No window, clock or renderer is needed to test a decision.
use gpui_liquid_glass::surfaces::Scene;
use std::collections::BTreeSet;

#[derive(Debug, PartialEq, Eq)]
pub struct Session {
    pub id: &'static str,
    pub day: usize,
    pub start: u16,
    pub end: u16,
    pub room: &'static str,
    pub title: &'static str,
    pub by: &'static str,
    pub description: &'static str,
    pub art: Scene,
}

pub const fn at(hour: u16, minute: u16) -> u16 {
    assert!(hour < 24 && minute < 60 || hour == 24 && minute == 0);
    hour * 60 + minute
}

impl Session {
    pub fn starts_at(&self) -> String {
        format!("{:02}:{:02}", self.start / 60, self.start % 60)
    }
    pub fn hours(&self) -> String {
        format!(
            "{}–{:02}:{:02}",
            self.starts_at(),
            self.end / 60,
            self.end % 60
        )
    }
    pub fn duration(&self) -> u16 {
        self.end - self.start
    }
    pub fn overlaps(&self, other: &Self) -> bool {
        self.day == other.day && self.start < other.end && other.start < self.end
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scope {
    Day(usize),
    Mine,
}

type Slot = &'static Session;

#[derive(Debug, PartialEq, Eq)]
pub struct Change {
    pub add: Slot,
    pub remove: Vec<Slot>,
}

pub struct Agenda {
    all: Vec<Slot>,
    chosen: BTreeSet<&'static str>,
    pub scope: Scope,
    pub query: String,
    pub visible: Vec<Slot>,
    pub cursor: usize,
    pub minutes: u32,
}

impl Agenda {
    pub fn new(rows: &'static [Session], days: usize) -> Result<Self, &'static str> {
        let mut keys = BTreeSet::new();
        for slot in rows {
            if slot.id.trim().is_empty() || !keys.insert(slot.id) || slot.title.trim().is_empty() {
                return Err("Every session needs a title and a distinct permanent key");
            }
            if slot.day >= days || slot.start >= slot.end || slot.end > 24 * 60 {
                return Err("Check the day and start/end times in content.rs");
            }
        }
        let mut all: Vec<_> = rows.iter().collect();
        all.sort_by_key(|s| (s.day, s.start, s.end, s.id));
        let mut agenda = Self {
            all,
            chosen: BTreeSet::new(),
            scope: Scope::Day(0),
            query: String::new(),
            visible: vec![],
            cursor: 0,
            minutes: 0,
        };
        agenda.filter();
        Ok(agenda)
    }

    pub fn selected(&self) -> Option<Slot> {
        self.visible.get(self.cursor).copied()
    }

    pub fn contains(&self, slot: &Session) -> bool {
        self.chosen.contains(slot.id)
    }

    pub fn count(&self) -> usize {
        self.chosen.len()
    }

    pub fn browse_on_reset(&self) -> bool {
        self.query.trim().is_empty() || (self.scope == Scope::Mine && self.chosen.is_empty())
    }

    // The list is a projection. Selections, totals and conflicts use the full schedule.
    pub fn filter(&mut self) {
        let previous = self.selected().map(|s| s.id);
        let term = self.query.trim().to_lowercase();
        self.visible.clear();
        for &s in &self.all {
            let relevant = match self.scope {
                Scope::Day(day) => s.day == day,
                Scope::Mine => self.contains(s),
            };
            if relevant
                && (term.is_empty()
                    || [s.title, s.by, s.room]
                        .iter()
                        .any(|v| v.to_lowercase().contains(&term)))
            {
                self.visible.push(s);
            }
        }
        self.cursor = self
            .visible
            .iter()
            .position(|s| Some(s.id) == previous)
            .unwrap_or(0);
    }

    fn proposal(&self, add: Slot) -> Change {
        let remove = self
            .all
            .iter()
            .copied()
            .filter(|s| self.contains(s) && add.overlaps(s))
            .collect();
        Change { add, remove }
    }

    // A decision owns its candidate and every affected row. Opening the dialog
    // does not change the plan, even when the filter hides some conflicts.
    pub fn toggle(&mut self) -> Option<Change> {
        let slot = self.selected()?;
        if self.chosen.remove(slot.id) {
            self.minutes -= u32::from(slot.duration());
            if self.scope == Scope::Mine {
                self.filter();
            }
            return None;
        }
        let change = self.proposal(slot);
        if !change.remove.is_empty() {
            return Some(change);
        }
        self.insert(slot);
        None
    }

    fn insert(&mut self, slot: Slot) {
        self.chosen.insert(slot.id);
        self.minutes += u32::from(slot.duration());
    }

    pub fn accept(&mut self, change: Change) -> bool {
        if self.contains(change.add) || self.proposal(change.add) != change {
            return false;
        }
        for old in change.remove {
            self.chosen.remove(old.id);
            self.minutes -= u32::from(old.duration());
        }
        self.insert(change.add);
        self.filter();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn slot(id: &'static str, day: usize, start: u16, end: u16) -> Session {
        Session {
            id,
            day,
            start,
            end,
            room: "A",
            title: "同名",
            by: "Lin",
            description: "",
            art: Scene::Tide,
        }
    }
    const ROWS: &[Session] = &[
        slot("late", 0, 120, 200),
        slot("early", 0, 30, 120),
        slot("middle", 0, 100, 150),
        slot("repeat", 1, 30, 120),
    ];

    fn fixture() -> Agenda {
        let mut a = Agenda::new(ROWS, 2).unwrap();
        for i in [0, 2] {
            a.cursor = i;
            assert_eq!(a.toggle(), None);
        }
        a.cursor = 1;
        a
    }

    #[test]
    fn touching_slots_fit_and_only_confirmation_replaces_both() {
        let mut a = fixture();
        assert_eq!((a.count(), a.minutes), (2, 170));
        let change = a.toggle().unwrap();
        assert_eq!(
            change.remove.iter().map(|s| s.id).collect::<Vec<_>>(),
            ["early", "late"]
        );
        drop(change); // Cancel
        assert_eq!((a.count(), a.minutes), (2, 170));
        let change = a.toggle().unwrap();
        assert!(a.accept(change));
        assert_eq!((a.count(), a.minutes), (1, 50));
        assert!(a.contains(&ROWS[2]));
    }

    #[test]
    fn changing_day_or_query_never_filters_the_total_or_removes_a_repeat() {
        let mut a = fixture();
        a.scope = Scope::Day(1);
        a.filter();
        assert_eq!(a.toggle(), None);
        a.query = "not found".into();
        a.filter();
        assert!(a.selected().is_none());
        assert_eq!((a.count(), a.minutes), (3, 260));
        a.scope = Scope::Day(0);
        a.query = " lin ".into();
        a.filter();
        a.cursor = 1;
        let change = a.toggle().unwrap();
        assert!(a.accept(change));
        assert_eq!((a.count(), a.minutes), (2, 140));
        a.scope = Scope::Mine;
        a.filter();
        assert_eq!(a.visible, [&ROWS[2], &ROWS[3]]);
        a.query = "absent".into();
        a.filter();
        assert!(!a.browse_on_reset());
        a.query.clear();
        a.filter();
        a.toggle();
        a.toggle();
        assert!(a.visible.is_empty() && a.browse_on_reset());
    }

    #[test]
    fn stale_decisions_and_invalid_data_cannot_replace_the_plan() {
        let mut a = fixture();
        let change = a.toggle().unwrap();
        a.cursor = 0;
        a.toggle();
        assert!(!a.accept(change));
        assert_eq!((a.count(), a.minutes), (1, 80));
        const DUPLICATE: &[Session] = &[slot("x", 0, 30, 45), slot("x", 1, 60, 65)];
        const BAD_TIME: &[Session] = &[slot("x", 0, 60, 60)];
        assert!(Agenda::new(DUPLICATE, 2).is_err());
        assert!(Agenda::new(BAD_TIME, 2).is_err());
        assert!(Agenda::new(ROWS, 1).is_err());
        assert!(Agenda::new(&[], 2).unwrap().selected().is_none());
    }
}
