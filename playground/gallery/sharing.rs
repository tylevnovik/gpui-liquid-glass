use super::*;
use glass::{
    ActionButton, ActionSheet, ActivityView, ButtonStyle, ListRow, ListSection, SheetAction,
};

#[derive(Default)]
pub(super) struct Shares {
    pub options: bool,
    pub sharing: bool,
    pub archived: bool,
    pub pinned: bool,
    pub deleted: bool,
    pub saved: [bool; 3],
    pub favorite: bool,
}

#[derive(Clone, Copy)]
enum Edit {
    Archive,
    Pin,
    Delete,
}
#[derive(Clone, Copy)]
enum Share {
    Destination(usize),
    Favorite,
    Copy,
}

const DESTINATIONS: [(&str, Icon, u32); 3] = [
    ("Notes", Icon::NotebookPen, 0xd08800),
    ("Reading list", Icon::BookMarked, 0x3376cc),
    ("Trips", Icon::FolderPlus, 0x13a574),
];
const TITLE: &str = "A weekend on the coast";
impl Gallery {
    pub(super) fn actions_demo(&self, p: Palette, cx: &Context<Self>) -> Div {
        let f = Form::new(p);
        let s = &self.shares;
        let trigger = ActionButton::new(
            "entry-menu",
            "Actions",
            cx.listener(|g, _, _, cx| {
                g.shares.options = true;
                cx.notify()
            }),
        )
        .icon(Icon::Ellipsis)
        .style(ButtonStyle::Tinted)
        .disabled(s.deleted);
        let options = [
            SheetAction::new(
                "pin",
                if s.pinned { "Unpin" } else { "Pin" },
                if s.pinned { Icon::PinOff } else { Icon::Pin },
                Edit::Pin,
            ),
            SheetAction::new(
                "archive",
                if s.archived { "Restore" } else { "Archive" },
                if s.archived {
                    Icon::ArchiveRestore
                } else {
                    Icon::Archive
                },
                Edit::Archive,
            ),
            SheetAction::new("delete", "Delete draft", Icon::Trash, Edit::Delete).destructive(),
        ];
        let sheet = ActionSheet::new(
            "draft-actions",
            TITLE,
            s.options,
            options,
            cx.listener(|g, action, _, cx| {
                let s = &mut g.shares;
                if !std::mem::take(&mut s.options) {
                    return;
                }
                match action {
                    Some(Edit::Pin) => s.pinned = !s.pinned,
                    Some(Edit::Archive) => s.archived = !s.archived,
                    Some(Edit::Delete) => s.deleted = true,
                    None => {}
                }
                cx.notify()
            }),
        )
        .message("Choose what to do with this local draft.");
        f.card()
            .gap(px(10.))
            .child(
                row()
                    .gap(px(12.))
                    .child(icon(
                        if s.pinned { Icon::Pin } else { Icon::FileText },
                        25.,
                        p.blue,
                    ))
                    .child(
                        col()
                            .gap(px(4.))
                            .flex_1()
                            .child(bold(
                                if s.deleted { "Draft removed" } else { TITLE },
                                16.,
                                p.ink,
                            ))
                            .child(f.hint(if s.deleted {
                                "Reset the example to start over"
                            } else if s.archived {
                                "Archive"
                            } else if s.pinned {
                                "Pinned"
                            } else {
                                "Drafts"
                            })),
                    )
                    .child(probe("draft-trigger", trigger)),
            )
            .child(sheet)
    }
    pub(super) fn activity_demo(&self, p: Palette, cx: &Context<Self>) -> Div {
        let f = Form::new(p);
        let s = &self.shares;
        let share = ActionButton::new(
            "share",
            "Share",
            cx.listener(|g, _, _, cx| {
                g.shares.sharing = true;
                cx.notify()
            }),
        )
        .icon(Icon::Share)
        .style(ButtonStyle::Filled);
        let preview = row()
            .gap(px(11.))
            .child(icon(Icon::FileText, 28., p.blue))
            .child(
                col()
                    .gap(px(2.))
                    .child(bold(TITLE, 15., p.ink))
                    .child(f.hint("Text  ·  Local preview")),
            );
        let targets = DESTINATIONS
            .into_iter()
            .enumerate()
            .map(|(i, (label, icon, tone))| {
                SheetAction::new(
                    label,
                    label,
                    if s.saved[i] { Icon::Check } else { icon },
                    Share::Destination(i),
                )
                .color(tone)
            });
        let chooser = ActivityView::new(
            "activities",
            "Share entry",
            s.sharing,
            preview,
            cx.listener(|g, action, _, cx| {
                if !std::mem::take(&mut g.shares.sharing) {
                    return;
                }
                match *action {
                    Some(Share::Destination(i)) => {
                        g.shares.saved[i] = true;
                        g.notice.done(format!("Added to {}", DESTINATIONS[i].0));
                    }
                    Some(Share::Favorite) => g.shares.favorite = !g.shares.favorite,
                    Some(Share::Copy) => {
                        cx.write_to_clipboard(ClipboardItem::new_string(TITLE.into()));
                        g.notice.done("Title copied");
                    }
                    None => {}
                }
                cx.notify()
            }),
        )
        .destinations(targets)
        .commands([
            SheetAction::new("copy", "Copy title", Icon::Copy, Share::Copy),
            SheetAction::new(
                "favorite",
                if s.favorite {
                    "Remove from favorites"
                } else {
                    "Add to favorites"
                },
                Icon::Heart,
                Share::Favorite,
            ),
        ]);
        let copies = DESTINATIONS
            .into_iter()
            .enumerate()
            .map(|(i, (title, glyph, c))| {
                ListRow::new(("destination", i), title)
                    .icon(glyph, c)
                    .detail(if s.saved[i] { TITLE } else { "Empty" })
            });
        f.stack()
            .child(
                f.card().child(
                    row()
                        .gap(px(11.))
                        .child(icon(
                            if s.favorite {
                                Icon::Heart
                            } else {
                                Icon::BookOpen
                            },
                            23.,
                            if s.favorite { p.minus } else { p.blue },
                        ))
                        .child(bold(TITLE, 16., p.ink))
                        .child(gap())
                        .child(probe("share-trigger", share)),
                ),
            )
            .child(
                ListSection::new("Local destinations")
                    .inset(55.)
                    .children(copies),
            )
            .child(chooser)
    }
}
