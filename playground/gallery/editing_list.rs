use super::*;
use glass::{ActionButton, ButtonStyle, EditableList, EditableRow, ListEdit, SwipeAction};

const ALBUMS: [(&str, &str, Icon); 4] = [
    (
        "Northern lights",
        "October 12  ·  32 photos",
        Icon::MoonStar,
    ),
    ("Pacific coast", "June 23  ·  58 photos", Icon::Sailboat),
    ("In the garden", "May 16  ·  16 photos", Icon::Leaf),
    ("Above the clouds", "March 2  ·  20 photos", Icon::Plane),
];
pub(super) struct Inbox {
    pub albums: Vec<usize>,
    pub favorites: [bool; 4],
    pub selected: Option<usize>,
    pub cover: Option<usize>,
    undo: Vec<(usize, usize, bool)>,
}
impl Default for Inbox {
    fn default() -> Self {
        Self {
            albums: (0..ALBUMS.len()).collect(),
            favorites: [false, true, false, false],
            selected: Some(1),
            cover: None,
            undo: vec![],
        }
    }
}
#[derive(Clone, Copy)]
enum Action {
    Star,
    Cover,
    Delete,
}
impl Inbox {
    fn edit(&mut self, action: &ListEdit<Action>) {
        let key = match action {
            ListEdit::Activate(key) | ListEdit::Move { key, .. } | ListEdit::Command(key, _) => key,
        };
        let Some(at) = self
            .albums
            .iter()
            .position(|&i| ALBUMS[i].0 == key.as_str())
        else {
            return;
        };
        let i = self.albums[at];
        match *action {
            ListEdit::Activate(_) => self.selected = Some(i),
            ListEdit::Move { index, .. } => {
                self.albums.remove(at);
                self.albums.insert(index, i);
            }
            ListEdit::Command(_, Action::Star) => self.favorites[i] = !self.favorites[i],
            ListEdit::Command(_, Action::Cover) => self.cover = Some(i),
            ListEdit::Command(_, Action::Delete) => {
                self.albums.remove(at);
                let chosen = self.selected == Some(i);
                if chosen {
                    self.selected = None;
                }
                self.undo.push((at, i, chosen));
            }
        }
    }
    fn undo(&mut self) {
        if let Some((at, i, chosen)) = self.undo.pop() {
            self.albums.insert(at.min(self.albums.len()), i);
            if chosen && self.selected.is_none() {
                self.selected = Some(i);
            }
        }
    }
}
impl Gallery {
    pub(super) fn editing_list_demo(&self, p: Palette, cx: &Context<Self>) -> Div {
        let f = Form::new(p);
        let s = &self.inbox;
        let rows = s.albums.iter().map(|&i| {
            let (name, detail, glyph) = ALBUMS[i];
            let starred = s.favorites[i];
            EditableRow::new(name, name)
                .icon(
                    if starred { Icon::StarFill } else { glyph },
                    if starred { p.amber } else { p.card[i] },
                )
                .subtitle(if s.cover == Some(i) {
                    format!("Cover  ·  {detail}")
                } else {
                    detail.into()
                })
                .selected(s.selected == Some(i))
                .action(SwipeAction::new(
                    if starred { "Unstar" } else { "Star" },
                    if starred { Icon::StarOff } else { Icon::Star },
                    Action::Star,
                ))
                .action(SwipeAction::new("Set as cover", Icon::Image, Action::Cover))
                .action(SwipeAction::new("Delete", Icon::Trash, Action::Delete).destructive())
        });
        let albums = EditableList::new(
            "albums",
            "Photo albums",
            rows,
            cx.listener(|g, action, _, cx| {
                g.inbox.edit(action);
                cx.notify()
            }),
        )
        .reorderable(true);
        let undo = ActionButton::new(
            "undo-delete",
            "Undo delete",
            cx.listener(|g, _, _, cx| {
                g.inbox.undo();
                cx.notify()
            }),
        )
        .style(ButtonStyle::Tinted)
        .icon(Icon::Undo2)
        .disabled(s.undo.is_empty());
        f.stack()
            .child(
                row()
                    .child(bold("My albums", 16., p.ink))
                    .child(gap())
                    .child(probe("edit-undo", undo)),
            )
            .when_else(
                s.albums.is_empty(),
                |d| {
                    d.child(empty_state(
                        Icon::Image,
                        "No albums",
                        "Undo a deletion to bring an album back.",
                        p,
                    ))
                },
                |d| d.child(albums),
            )
            .child(
                f.hint(
                    s.selected
                        .map(|i| format!("Selected  ·  {}", ALBUMS[i].0))
                        .unwrap_or_else(|| "Select an album".to_string()),
                ),
            )
    }
}
