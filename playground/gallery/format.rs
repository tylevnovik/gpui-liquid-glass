use super::*;
use glass::{ActionButton, ButtonStyle, FormattedText, FormattingBar, TextFormat, text_field};
const TITLE: &str = "A little further down the coast";
pub(super) struct Typeset {
    pub title: Entity<InputState>,
    pub text: FormattedText,
}
impl Typeset {
    pub fn new(w: &mut Window, cx: &mut Context<Gallery>) -> Self {
        let title = cx.new(|cx| {
            InputState::new(w, cx)
                .default_value(TITLE)
                .placeholder("Type a title")
        });
        cx.observe(&title, |g, field, cx| {
            if field == g.format.title {
                let value = field.read(cx).value();
                g.format.text.sync(&value);
                cx.notify()
            }
        })
        .detach();
        let mut text = FormattedText::new(TITLE);
        text.toggle(2..8, TextFormat::Italic);
        text.toggle(TITLE.find("coast").unwrap()..TITLE.len(), TextFormat::Bold);
        Self { title, text }
    }
}
impl Gallery {
    fn apply_style(&mut self, action: &TextFormat, w: &mut Window, cx: &mut Context<Self>) {
        let s = &mut self.format;
        let r = s.title.read(cx).selected_range();
        if s.text.toggle(r.clone(), *action) {
            s.title.update(cx, |t, cx| {
                t.focus(w, cx);
                t.set_selected_range(r, cx);
            });
            cx.notify()
        }
    }
    pub(super) fn format_demo(&self, p: Palette, cx: &Context<Self>) -> Div {
        let s = &self.format;
        let f = Form::new(p);
        let range = s.title.read(cx).selected_range();
        let select = ActionButton::new(
            "select-copy",
            "Select all",
            cx.listener(|g, _, w, cx| {
                g.format.title.update(cx, |t, cx| {
                    t.focus(w, cx);
                    t.select_all(w, cx)
                });
                cx.notify()
            }),
        )
        .style(ButtonStyle::Plain)
        .small();
        let format =
            FormattingBar::new("formatting", &s.text, range, cx.listener(Self::apply_style));
        let content = div()
            .text_size(px(29.))
            .line_height(px(43.))
            .text_color(rgb(p.ink))
            .child(s.text.styled());
        f.stack()
            .child(
                f.card()
                    .child(
                        row()
                            .child(bold("Title", 16., p.ink))
                            .child(gap())
                            .child(probe("select-copy", select)),
                    )
                    .child(probe("edit-copy", text_field(&s.title, false)))
                    .child(row().justify_center().py(px(6.)).child(format)),
            )
            .child(
                f.card()
                    .child(f.hint("Preview"))
                    .child(col().min_h(px(104.)).justify_center().child(content)),
            )
    }
}
