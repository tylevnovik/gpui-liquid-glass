use super::browser::{ART, landscape};
use super::*;
use glass::{
    ActionButton, ButtonStyle, CollectionItem, DocumentPicker, ImagePicker, PathField,
    PathFieldEvent,
};

#[derive(Default)]
pub(super) struct Chooser {
    pub selected: Option<SharedString>,
    pub open: bool,
    pub empty: bool,
    pub mode: usize,
    pub multiple: bool,
    pub locked: bool,
    pub recent: bool,
    pub invalid: bool,
    busy: bool,
    status: Option<String>,
}

impl Gallery {
    pub(super) fn choose_picture(&self, p: Palette, cx: &Context<Self>) -> Div {
        let f = Form::new(p);
        let s = &self.chooser;
        let open = ActionButton::new(
            "picture",
            "Choose image",
            cx.listener(|g, _, _, cx| {
                g.chooser.open = true;
                cx.notify()
            }),
        )
        .icon(Icon::ImagePlus)
        .style(ButtonStyle::Filled);
        let empty = Switch::new(
            "picture-empty",
            "Empty album",
            s.empty,
            cx.listener(|g, _, _, cx| {
                g.chooser.empty = !g.chooser.empty;
                cx.notify()
            }),
        );
        let options = ART
            .iter()
            .take(if s.empty { 0 } else { 6 })
            .enumerate()
            .map(|(i, &(name, _))| CollectionItem::new(name, name, probe(name, landscape(i))));
        let mut picker = ImagePicker::new(
            "photo-library",
            "Cover image",
            s.open,
            options,
            cx.listener(|g, result: &Option<SharedString>, _, cx| {
                if let Some(image) = result {
                    g.chooser.selected = Some(image.clone());
                }
                g.chooser.open = false;
                cx.notify()
            }),
        );
        if let Some(selected) = s.selected.as_ref() {
            picker = picker.selected(selected)
        }
        let card = if let Some(i) = ART.iter().position(|x| Some(x.0) == s.selected.as_deref()) {
            landscape(i).h(px(221.))
        } else {
            col()
                .items_center()
                .justify_center()
                .h(px(221.))
                .gap(px(12.))
                .rounded(px(20.))
                .bg(p.shade(9))
                .child(icon(Icon::Image, 48., p.muted))
                .child(f.hint("Choose a cover from six illustrations"))
        };
        f.stack()
            .child(
                f.card().child(card).child(
                    row()
                        .child(bold(
                            s.selected.clone().unwrap_or_else(|| "No cover".into()),
                            16.,
                            p.ink,
                        ))
                        .child(gap())
                        .child(probe("pick-photo", open)),
                ),
            )
            .child(
                f.card().child(
                    row()
                        .child(f.hint("Image source"))
                        .child(gap())
                        .child(empty),
                ),
            )
            .child(picker)
    }

    fn pick_path(&mut self, _: &(), _: &mut Window, cx: &mut Context<Self>) {
        let s = &mut self.chooser;
        if s.busy {
            return;
        }
        s.busy = true;
        let mode = s.mode;
        let multiple = s.multiple;
        let request = match mode {
            2 => {
                // Route to the system picker. This example never creates a file.
                let dir = std::env::current_dir().unwrap_or_default();
                let task = DocumentPicker::save(&dir, Some("Sample.txt"), cx);
                cx.background_executor()
                    .spawn(async move { task.await.map(|path| path.map(|p| vec![p])) })
            }
            1 => DocumentPicker::folders().multiple(multiple).open(cx),
            _ => DocumentPicker::files().multiple(multiple).open(cx),
        };
        cx.notify();
        cx.spawn(async move |g, cx| {
            let status = match request.await {
                Ok(Some(paths)) => {
                    format!("Selected {} · No files were read or written", paths.len())
                }
                Ok(None) => "Cancelled".into(),
                Err(_) => "The system picker was unavailable".into(),
            };
            let _ = g.update(cx, |g, cx| {
                g.chooser.busy = false;
                g.chooser.status = Some(status);
                cx.notify()
            });
        })
        .detach()
    }
    fn edit_path(&mut self, event: &PathFieldEvent, w: &mut Window, cx: &mut Context<Self>) {
        match event {
            PathFieldEvent::Browse => self.chooser.recent = !self.chooser.recent,
            PathFieldEvent::Multiple(_) => self.chooser.invalid = true,
            PathFieldEvent::Dropped(path) => {
                self.chooser.recent = false;
                self.chooser.invalid = false;
                self.draft_path.update(cx, |field, cx| {
                    field.set_value(path.to_string_lossy().into_owned(), w, cx)
                });
            }
        }
        cx.notify();
    }
    pub(super) fn document_demo(&self, p: Palette, cx: &Context<Self>) -> Div {
        let f = Form::new(p);
        let s = &self.chooser;
        let modes = Tabs::labels(
            "doc-mode",
            p,
            ["Files", "Folders", "Save as"]
                .into_iter()
                .enumerate()
                .map(|(i, t)| (t, i == s.mode, i)),
            s.busy,
            cx.listener(|g, &v, _, cx| {
                g.chooser.mode = v;
                g.chooser.status = None;
                cx.notify()
            }),
        );
        let many = Switch::new(
            "doc-many",
            "Allow multiple",
            s.multiple,
            cx.listener(|g, _, _, cx| {
                g.chooser.multiple = !g.chooser.multiple;
                cx.notify()
            }),
        );
        let launch = ActionButton::new(
            "doc-launch",
            ["Choose files", "Choose folders", "Choose destination"][s.mode],
            cx.listener(Self::pick_path),
        )
        .style(ButtonStyle::Filled)
        .busy(s.busy);
        let status = s.status.as_deref().unwrap_or("No selection");
        let glyph = [Icon::FileText, Icon::Folders, Icon::Save][s.mode];
        let field = PathField::new(
            "example-path",
            "Working folder",
            "Recent folders",
            &self.draft_path,
            cx.listener(Self::edit_path),
        )
        .disabled(s.locked)
        .invalid(s.invalid);
        let lock = Switch::new(
            "lock-path",
            "Disable field",
            s.locked,
            cx.listener(|g, _, _, cx| {
                g.chooser.locked = !g.chooser.locked;
                g.chooser.recent = false;
                cx.notify()
            }),
        );
        let recent = if s.recent {
            row()
                .gap(px(8.))
                .child(probe(
                    "recent-pick",
                    ActionButton::new(
                        "recent-use",
                        "Projects",
                        cx.listener(|g, _, w, cx| {
                            g.edit_path(&PathFieldEvent::Dropped(r"D:\Projects".into()), w, cx)
                        }),
                    )
                    .small(),
                ))
                .child(probe(
                    "recent-close",
                    ActionButton::new(
                        "recent-cancel",
                        "Cancel",
                        cx.listener(|g, _, _, cx| {
                            g.chooser.recent = false;
                            cx.notify()
                        }),
                    )
                    .style(ButtonStyle::Gray)
                    .small(),
                ))
        } else {
            row().h(px(30.)).child(if s.invalid {
                glass::field_message(p, "Drop one path at a time", true)
            } else {
                f.hint("F4 shows a sample folder. No files are opened.")
            })
        };
        f.stack()
            .child(
                f.card()
                    .child(
                        row()
                            .child(bold("Editable path", 16., p.ink))
                            .child(gap())
                            .child(lock),
                    )
                    .child(field)
                    .child(recent),
            )
            .child(
                f.card()
                    .child(
                        row()
                            .child(bold("System dialog", 16., p.ink))
                            .child(gap())
                            .child(modes),
                    )
                    .when(s.mode != 2, |d| d.child(row().child(gap()).child(many)))
                    .child(
                        row()
                            .gap(px(10.))
                            .child(icon(glyph, 22., p.blue))
                            .child(f.hint(status.to_owned()).flex_1())
                            .child(launch),
                    ),
            )
    }
}
