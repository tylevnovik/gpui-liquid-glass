use super::*;
use glass::{
    DigitEntry, SearchAction, SearchBar, SearchToken, credential_fields, field_message, text_field,
    text_view,
};
use gpui::component::input::{OtpState, TextareaState};

const TAGS: [(&str, Icon); 3] = [
    ("Coast", Icon::Sailboat),
    ("Forest", Icon::Trees),
    ("Summit", Icon::Mountain),
];
const ITEMS: [(&str, usize, usize); 6] = [
    ("Blue hour at the cape", 1, 0),
    ("Dune trail", 2, 0),
    ("Giant sequoias", 1, 1),
    ("Cedar grove", 2, 1),
    ("Blue lake overlook", 1, 2),
    ("Packing list", 2, 2),
];
const SAMPLE: &str = "sailboat";
pub(super) struct Writing {
    pub query: Entity<InputState>,
    pub scope: usize,
    pub tags: Vec<usize>,
    pub title: Entity<InputState>,
    pub note: Entity<TextareaState>,
    name: Entity<InputState>,
    pub password: Entity<InputState>,
    pub digits: Entity<OtpState>,
}
impl Writing {
    pub(super) fn new(w: &mut Window, cx: &mut Context<Gallery>) -> Self {
        let query = cx.new(|cx| InputState::new(w, cx).placeholder("Search the journal"));
        let title = cx.new(|cx| {
            InputState::new(w, cx)
                .placeholder("Trip title")
                .default_value("Sunday on the coast")
        });
        let note = cx.new(|cx| TextareaState::new(w, cx).rows(3).placeholder("Add a note"));
        let name = cx.new(|cx| {
            InputState::new(w, cx)
                .placeholder("Sample account")
                .default_value("Avery")
        });
        let password = cx.new(|cx| {
            InputState::new(w, cx)
                .masked(true)
                .placeholder("Sample password")
                .default_value(SAMPLE)
        });
        let digits = cx.new(|cx| OtpState::new(6, w, cx));
        for field in [&query, &title, &password, &name] {
            cx.observe(field, |_, _, cx| cx.notify()).detach();
        }
        cx.observe(&digits, |_, _, cx| cx.notify()).detach();
        Self {
            query,
            scope: 0,
            tags: vec![0],
            title,
            note,
            name,
            password,
            digits,
        }
    }
    fn clear_search(&mut self, w: &mut Window, cx: &mut App) {
        self.query.update(cx, |i, cx| i.set_value("", w, cx));
        self.scope = 0;
        self.tags.clear();
    }
    pub(super) fn reset_search(&mut self, w: &mut Window, cx: &mut App) {
        self.clear_search(w, cx);
        self.tags.push(0);
    }
    pub(super) fn clear_fields(&mut self, w: &mut Window, cx: &mut App) {
        self.name.update(cx, |i, cx| i.set_value("Avery", w, cx));
        self.password.update(cx, |i, cx| {
            i.set_masked(true, w, cx);
            i.set_value(SAMPLE, w, cx)
        });
        self.title
            .update(cx, |i, cx| i.set_value("Sunday on the coast", w, cx));
        self.note.update(cx, |i, cx| i.set_value("", w, cx));
    }
    pub(super) fn reset_digits(&mut self, w: &mut Window, cx: &mut App) {
        self.digits.update(cx, |i, cx| {
            i.set_masked(false, w, cx);
            i.set_value("", w, cx)
        })
    }
    pub fn results(&self, cx: &App) -> impl Iterator<Item = (&'static str, usize, usize)> + '_ {
        let query = self.query.read(cx).value().trim().to_lowercase();
        ITEMS.into_iter().filter(move |&(name, kind, tag)| {
            (self.scope == 0 || self.scope == kind)
                && (self.tags.is_empty() || self.tags.contains(&tag))
                && name.to_lowercase().contains(&query)
        })
    }
}

impl Gallery {
    pub(super) fn search_demo(&self, p: Palette, w: &Window, cx: &Context<Self>) -> Div {
        let s = &self.editing;
        let f = Form::new(p);
        let tokens = s
            .tags
            .iter()
            .map(|&i| SearchToken::new(TAGS[i].0, TAGS[i].0, i).icon(TAGS[i].1));
        let search = SearchBar::new("journal", "Search the journal", &s.query)
            .tokens(tokens)
            .cancel("Cancel")
            .build(
                p,
                w,
                cx,
                cx.listener(|g, event, w, cx| {
                    match *event {
                        SearchAction::Remove(i) => g.editing.tags.retain(|&t| t != i),
                        SearchAction::Cancel => {
                            g.editing.clear_search(w, cx);
                            w.focus(&g.focus, cx);
                        }
                    }
                    cx.notify()
                }),
            );
        let scope = Tabs::labels(
            "journal-scope",
            p,
            ["All", "Photos", "Notes"]
                .into_iter()
                .enumerate()
                .map(|(i, title)| (title, i == s.scope, i)),
            false,
            cx.listener(|g, &i, _, cx| {
                g.editing.scope = i;
                cx.notify()
            }),
        );
        let mut chips = row().gap(px(7.));
        for (i, (label, glyph)) in TAGS.into_iter().enumerate() {
            if s.tags.contains(&i) {
                continue;
            }
            chips = chips.child(
                tap(("add-tag", i))
                    .relative()
                    .h(px(31.))
                    .px(px(10.))
                    .gap(px(6.))
                    .rounded_full()
                    .bg(p.control())
                    .aria_label(label)
                    .with_feedback(p.row_feedback())
                    .child(icon(glyph, 15., p.blue))
                    .child(text(label, 13., p.blue))
                    .child(icon(Icon::Plus, 12., p.blue))
                    .on_click(cx.listener(move |g, _, w, cx| {
                        if !g.editing.tags.contains(&i) {
                            g.editing.tags.push(i);
                        }
                        g.editing.query.update(cx, |f, cx| f.focus(w, cx));
                        cx.notify()
                    })),
            )
        }
        #[cfg(feature = "capture")]
        let chips =
            chips.on_children_prepainted(|r, _, cx| glass::capture::record("add-tags", &r, cx));
        let mut results = col().gap(px(3.));
        for (name, kind, tag) in s.results(cx) {
            results = results.child(
                row()
                    .gap(px(11.))
                    .min_h(px(36.))
                    .child(icon(
                        if kind == 1 {
                            Icon::Image
                        } else {
                            Icon::StickyNote
                        },
                        17.,
                        p.blue,
                    ))
                    .child(text(name, 14., p.ink))
                    .child(gap())
                    .child(text(TAGS[tag].0, 13., p.muted)),
            );
        }
        let n = s.results(cx).count();
        f.card()
            .gap(px(14.))
            .child(search)
            .child(
                row()
                    .flex_wrap()
                    .gap(px(10.))
                    .child(scope)
                    .child(gap())
                    .child(chips),
            )
            .child(bold(
                match n {
                    0 => "No matches".to_string(),
                    1 => "1 result".to_string(),
                    _ => format!("{n} results"),
                },
                14.,
                p.ink,
            ))
            .child(results)
    }
    pub(super) fn fields_demo(&self, p: Palette, w: &Window, cx: &Context<Self>) -> Div {
        let s = &self.editing;
        let f = Form::new(p);
        let bad = s.title.read(cx).value().trim().is_empty();
        let toggle = Switch::new(
            "reveal-password",
            "Show password",
            !s.password.read(cx).presentation().is_masked(),
            cx.listener(|g, _, w, cx| {
                g.editing.password.update(cx, |i, cx| {
                    i.set_masked(!i.presentation().is_masked(), w, cx)
                });
                cx.notify()
            }),
        );
        let login = credential_fields(
            &s.name,
            &s.password,
            ["Sample account", "Sample password"],
            false,
            w,
            cx,
        );
        f.stack()
            .child(
                f.card()
                    .gap(px(12.))
                    .child(
                        row()
                            .child(bold("Local profile", 15., p.ink))
                            .child(gap())
                            .child(toggle),
                    )
                    .child(login),
            )
            .child(
                f.card()
                    .gap(px(8.))
                    .child(bold("Journal entry", 15., p.ink))
                    .child(probe(
                        "trip-title",
                        text_field(&s.title, false).aria_label("Trip title"),
                    ))
                    .child(field_message(
                        p,
                        if bad {
                            "Give your trip a title."
                        } else {
                            "The title appears in your journal."
                        },
                        bad,
                    ))
                    .child(probe(
                        "trip-note",
                        text_view(&s.note).aria_label("Notes").h(px(78.)),
                    )),
            )
    }
    pub(super) fn digits_demo(&self, p: Palette, cx: &Context<Self>) -> Div {
        let f = Form::new(p);
        let state = self.editing.digits.read(cx);
        let n = state.value().chars().count();
        let full = n == state.len();
        let toggle = Switch::new(
            "hide-code",
            "Hide digits",
            state.is_masked(),
            cx.listener(|g, _, w, cx| {
                g.editing
                    .digits
                    .update(cx, |i, cx| i.set_masked(!i.is_masked(), w, cx));
                cx.notify()
            }),
        );
        f.card()
            .items_center()
            .py(px(27.))
            .gap(px(20.))
            .child(icon(
                if full {
                    Icon::CircleCheck
                } else {
                    Icon::MessageSquare
                },
                30.,
                if full { p.plus } else { p.blue },
            ))
            .child(bold(
                if full {
                    "All digits entered"
                } else {
                    "Enter a sample code"
                },
                19.,
                p.ink,
            ))
            .child(DigitEntry::new("digits", "Sample code", &self.editing.digits).group_size(3))
            .child(f.hint(format!("{n} of {} digits  ·  Local preview", state.len())))
            .child(toggle)
    }
}
