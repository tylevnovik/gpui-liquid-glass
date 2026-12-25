use super::browser::{ART, landscape};
use super::*;
use glass::{MenuBar, MenuCommand};

#[derive(Clone, Copy)]
enum Cmd {
    New,
    Duplicate,
    Undo,
    Redo,
    Title,
    Cover(usize),
}

#[derive(Default)]
pub(super) struct Desk {
    pub pages: Vec<usize>,
    pub removed: Vec<usize>,
    pub hide_title: bool,
    pub cover: usize,
}
impl Gallery {
    fn command(&mut self, cmd: &Cmd, _: &mut Window, cx: &mut Context<Self>) {
        let s = &mut self.menu_bar;
        match *cmd {
            Cmd::Undo => {
                if let Some(i) = s.pages.pop() {
                    s.removed.push(i)
                }
            }
            Cmd::Redo => {
                if let Some(i) = s.removed.pop() {
                    s.pages.push(i)
                }
            }
            Cmd::New | Cmd::Duplicate => {
                let content = if matches!(cmd, Cmd::New) {
                    s.pages.len() + 1
                } else {
                    s.pages.last().copied().unwrap_or(0)
                };
                s.pages.push(content);
                s.removed.clear();
            }
            Cmd::Title => s.hide_title = !s.hide_title,
            Cmd::Cover(i) => s.cover = i,
        }
        cx.notify()
    }

    pub(super) fn bar_demo(&self, p: Palette, cx: &Context<Self>) -> Div {
        let s = &self.menu_bar;
        let f = Form::new(p);
        let bar = MenuBar::new("notebook-bar", "Notebook", cx.listener(Self::command))
            .menu(
                "File",
                [
                    MenuCommand::new("New Page", Cmd::New).icon(Icon::PencilLine),
                    MenuCommand::new("Duplicate Page", Cmd::Duplicate).icon(Icon::Files),
                ],
            )
            .menu(
                "Edit",
                [
                    MenuCommand::new("Undo", Cmd::Undo)
                        .icon(Icon::Undo2)
                        .disabled(s.pages.is_empty()),
                    MenuCommand::new("Redo", Cmd::Redo)
                        .icon(Icon::Redo2)
                        .disabled(s.removed.is_empty()),
                ],
            )
            .menu(
                "View",
                [
                    MenuCommand::new("Show Title", Cmd::Title).checked(!s.hide_title),
                    MenuCommand::submenu(
                        "Cover",
                        ART.iter().enumerate().take(4).map(|(i, &(label, _))| {
                            MenuCommand::new(label, Cmd::Cover(i)).checked(i == s.cover)
                        }),
                    ),
                ],
            );
        let n = s.pages.len() + 1;
        let number = s.pages.last().copied().unwrap_or(0) + 1;
        f.card()
            .child(
                row()
                    .justify_between()
                    .flex_wrap()
                    .child(bar)
                    .child(f.hint(format!("Page {n} of {n}"))),
            )
            .child(landscape(s.cover).h(px(161.)))
            .child(
                row()
                    .gap(px(10.))
                    .min_h(px(27.))
                    .child(icon(Icon::Notebook, 19., p.blue))
                    .when(!s.hide_title, |d| {
                        d.child(bold(format!("Field notes {number}"), 17., p.ink))
                    })
                    .child(gap())
                    .child(f.hint(ART[s.cover].0)),
            )
    }
}
