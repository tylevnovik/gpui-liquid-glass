use super::*;
use glass::{ActionButton, ButtonStyle, ContextMenu, EditMenu, MenuCommand, text_field};

pub(super) struct Commands {
    pub pin: bool,
    pub copies: usize,
    pub place: usize,
    pub trashed: bool,
    pub description: Entity<InputState>,
}
impl Commands {
    pub(super) fn new(w: &mut Window, cx: &mut Context<Gallery>) -> Self {
        let description = cx.new(|cx| {
            InputState::new(w, cx)
                .context_menu(false)
                .default_value("A morning on the coast")
        });
        cx.observe(&description, |_, _, cx| cx.notify()).detach();
        Self {
            pin: false,
            copies: 0,
            place: 0,
            trashed: false,
            description,
        }
    }
}
const PLACES: [&str; 3] = ["Journal", "Trips", "Archive"];
#[derive(Clone, Copy)]
enum Command {
    Pin,
    Copy,
    Move(usize),
    Trash,
}
impl Gallery {
    fn perform(&mut self, command: &Command, _: &mut Window, cx: &mut Context<Self>) {
        let s = &mut self.commands;
        match *command {
            Command::Pin => s.pin = !s.pin,
            Command::Copy => s.copies += 1,
            Command::Move(i) => s.place = i,
            Command::Trash => s.trashed = true,
        }
        cx.notify();
    }
    pub(super) fn context_demo(&self, p: Palette, cx: &Context<Self>) -> Div {
        let f = Form::new(p);
        let s = &self.commands;
        let options = || {
            [
                MenuCommand::new(if s.pin { "Unpin" } else { "Pin" }, Command::Pin)
                    .icon(if s.pin { Icon::PinOff } else { Icon::Pin }),
                MenuCommand::new("Duplicate", Command::Copy)
                    .icon(Icon::Copy)
                    .detail("Create a local copy"),
                MenuCommand::submenu(
                    "Move to",
                    PLACES.into_iter().enumerate().map(|(i, place)| {
                        MenuCommand::new(place, Command::Move(i)).checked(s.place == i)
                    }),
                )
                .icon(Icon::Folder),
                MenuCommand::new("Move to trash", Command::Trash)
                    .icon(Icon::Trash)
                    .separated()
                    .destructive(),
            ]
        };
        let preview = row()
            .gap(px(13.))
            .w_full()
            .relative()
            .p(px(15.))
            .rounded(p.radius(8., 16.))
            .bg(p.shade(13))
            .child(icon(
                if s.pin { Icon::Pin } else { Icon::BookOpen },
                25.,
                p.blue,
            ))
            .child(
                col()
                    .gap(px(4.))
                    .flex_1()
                    .child(bold("Daybreak", 16., p.ink))
                    .child(f.hint(format!("{}  ·  {} copies", PLACES[s.place], s.copies))),
            )
            .child(icon(Icon::FileText, 18., p.muted));
        let target = ContextMenu::new(
            "entry-commands",
            "Daybreak",
            preview,
            options(),
            cx.listener(Self::perform),
        );
        let more = ContextMenu::new(
            "entry-more",
            "More",
            row()
                .gap(px(7.))
                .rounded_full()
                .h(px(36.))
                .px(px(13.))
                .bg(tint(p.blue, 23))
                .child(icon(Icon::Ellipsis, 18., p.blue))
                .child(text("More", 14., p.blue)),
            options(),
            cx.listener(Self::perform),
        )
        .primary();
        f.card().when_else(
            s.trashed,
            |d| {
                d.child(
                    row()
                        .child(bold("Moved to trash", 15., p.ink))
                        .child(gap())
                        .child(probe(
                            "restore-entry",
                            ActionButton::new(
                                "restore",
                                "Undo",
                                cx.listener(|g, _, _, cx| {
                                    g.commands.trashed = false;
                                    cx.notify()
                                }),
                            )
                            .icon(Icon::Undo2)
                            .style(ButtonStyle::Tinted),
                        )),
                )
            },
            |d| {
                d.child(
                    row()
                        .child(bold("Journal entries", 16., p.ink))
                        .child(gap())
                        .child(more),
                )
                .child(target)
            },
        )
    }
    pub(super) fn edit_menu_demo(&self, p: Palette, cx: &Context<Self>) -> Div {
        let f = Form::new(p);
        let state = &self.commands.description;
        let n = state.read(cx).selected_text().to_string().chars().count();
        let input = text_field(state, false).aria_label("Entry title");
        let menu = EditMenu::new("title-edits", "Title", state, input);
        f.card()
            .child(
                row()
                    .child(bold("Entry title", 16., p.ink))
                    .child(gap())
                    .child(f.hint(format!("{n} characters selected"))),
            )
            .child(menu)
            .child(f.hint("Cut and Copy use the clipboard only when you choose them."))
    }
}
