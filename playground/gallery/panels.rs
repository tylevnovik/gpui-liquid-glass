use super::*;
use glass::{ActionButton, ButtonStyle, Detent, ListRow, ListSection, Question, Sheet, Stepper};

#[derive(Default)]
pub(super) struct Panels {
    pub alert: Dialog<()>,
    pub deleted: bool,
    pub level: Option<Detent>,
    pub saved: i64,
    pub draft: i64,
    pub print_scroll: ScrollHandle,
    pub private: bool,
    pub share_private: bool,
}
impl Gallery {
    pub(super) fn alert_result(&mut self, accepted: bool, w: &mut Window, cx: &mut Context<Self>) {
        if self.panels.alert.answer(accepted, w, cx).is_some() {
            self.panels.deleted = true;
            self.notice.done("Sample removed");
        }
        cx.notify();
    }
    pub(super) fn alerts_demo(&self, p: Palette, cx: &Context<Self>) -> Div {
        let f = Form::new(p);
        let question = ActionButton::new(
            "remove-entry",
            "Delete entry",
            cx.listener(|g, _, w, cx| {
                g.panels.alert.open(
                    Question::new(
                        "Delete this entry?",
                        "The entry will be removed from this sample journal.",
                        "Delete",
                    )
                    .destructive()
                    .cancel_label("Keep entry"),
                    (),
                    w,
                    cx,
                );
                cx.notify();
            }),
        )
        .icon(Icon::Trash)
        .style(ButtonStyle::Destructive)
        .disabled(self.panels.deleted);
        let mut actions = f.actions();
        for (i, (label, glyph)) in [
            ("Done", Icon::Check),
            ("Progress", Icon::Loader),
            ("Info", Icon::Info),
            ("Error", Icon::CircleAlert),
        ]
        .into_iter()
        .enumerate()
        {
            actions = actions.child(
                ActionButton::new(
                    ("notice", i),
                    label,
                    cx.listener(move |s, _, _, cx| {
                        match i {
                            0 => s.notice.done("Changes saved"),
                            1 => s.notice.progress("Preparing the journal…"),
                            2 => s.notice.attention("One entry has no date."),
                            _ => s.notice.error("The sample journal is read-only."),
                        }
                        cx.notify()
                    }),
                )
                .icon(glyph)
                .style(ButtonStyle::Gray),
            )
        }
        #[cfg(feature = "capture")]
        let actions =
            actions.on_children_prepainted(|b, _, cx| glass::capture::record("notices", &b, cx));
        f.stack()
            .child(f.card().child(bold("Decision",16.,p.ink))
                .child(row().gap(px(10.)).child(icon(Icon::BookOpen,22.,p.blue))
                    .child(text(if self.panels.deleted{"Entry removed"}else{"Morning on the cape"},15.,p.ink))
                    .child(gap()).child(probe("ask-delete",question))))
            .child(f.card().child(bold("Feedback",16.,p.ink)).child(actions)
                .child(f.hint("Hover a success message to pause it. Info and error messages stay until dismissed.")))
    }
    pub(super) fn sheets_demo(&self, p: Palette, cx: &Context<Self>) -> Div {
        let f = Form::new(p);
        let s = &self.panels;
        let open = ActionButton::new(
            "edit-edition",
            "Edit print options",
            cx.listener(|g, _, _, cx| {
                let s = &mut g.panels;
                s.print_scroll.set_offset(Default::default());
                s.draft = s.saved;
                s.share_private = s.private;
                s.level = Some(Detent::Medium);
                cx.notify()
            }),
        )
        .style(ButtonStyle::Filled)
        .icon(Icon::SlidersHorizontal);
        let close = ActionButton::new(
            "set-edition",
            "Done",
            cx.listener(|g, _, _, cx| {
                let s = &mut g.panels;
                if s.level.take().is_some() {
                    s.saved = s.draft;
                    s.private = s.share_private;
                    g.notice.done("Print options saved");
                }
                cx.notify()
            }),
        )
        .style(ButtonStyle::Filled);
        let step = Stepper::new(
            "print-copies",
            "Print copies",
            s.draft + 1,
            1..=25,
            cx.listener(|g, &v, _, cx| {
                g.panels.draft = v - 1;
                cx.notify()
            }),
        );
        let extra = Switch::new(
            "include-notes",
            "Include private notes",
            s.share_private,
            cx.listener(|g, _, _, cx| {
                g.panels.share_private = !g.panels.share_private;
                cx.notify()
            }),
        );
        let previews = (0..6).map(|i| {
            ListRow::new(("preview-page", i), format!("Page {}", i + 1))
                .icon(Icon::FileText, 0x3680dc)
                .detail(["Cover", "Lagoon", "Glacier", "Dusk", "Map", "Index"][i])
        });
        let content = f
            .stack()
            .gap(px(16.))
            .child(
                ListSection::new("Options")
                    .inset(54.)
                    .child(
                        ListRow::new("copies-row", "Copies")
                            .icon(Icon::Printer, 0x308ad7)
                            .detail((s.draft + 1).to_string())
                            .accessory(step),
                    )
                    .child(
                        ListRow::new("notes-row", "Include private notes")
                            .icon(Icon::Lock, 0x9664dc)
                            .accessory(extra.accessory()),
                    ),
            )
            .child(ListSection::new("Preview").inset(54.).children(previews));
        let jump = ActionButton::new(
            "show-index",
            "Last page",
            cx.listener(|g, _, _, cx| {
                let handle = &g.panels.print_scroll;
                handle.set_offset(point(px(0.), -handle.max_offset().y));
                cx.notify();
            }),
        )
        .small()
        .icon(Icon::ArrowDown);
        let top = ActionButton::new(
            "show-options",
            "Options",
            cx.listener(|g, _, _, cx| {
                g.panels.print_scroll.set_offset(Default::default());
                cx.notify();
            }),
        )
        .small()
        .icon(Icon::ArrowUp);
        let shortcuts = row()
            .w_full()
            .gap(px(8.))
            .child(text("Coastal journal", 13., p.muted).flex_1().truncate())
            .child(probe("print-top", top))
            .child(probe("print-end", jump));
        let sheet = Sheet::new(
            "print",
            "Print options",
            s.level,
            content,
            cx.listener(|g, &level, _, cx| {
                g.panels.level = level;
                cx.notify();
            }),
        )
        .medium_height(398.)
        .fixed_header(shortcuts)
        .track_scroll(&s.print_scroll)
        .trailing(close);
        f.card()
            .items_center()
            .py(px(35.))
            .gap(px(15.))
            .child(icon(Icon::BookOpen, 34., p.blue))
            .child(bold("Coastal journal", 20., p.ink))
            .child(f.hint(format!(
                "{} {}  ·  {}",
                s.saved + 1,
                if s.saved == 0 { "copy" } else { "copies" },
                if s.private {
                    "With notes"
                } else {
                    "Public pages"
                }
            )))
            .child(probe("edit-sheet", open))
            .child(sheet)
    }
}
