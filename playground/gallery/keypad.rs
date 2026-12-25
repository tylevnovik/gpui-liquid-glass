use super::*;
use glass::{KeyboardLayout, VirtualKeyboard, text_field};

const LAYOUTS: [(&str, KeyboardLayout); 6] = [
    ("Text", KeyboardLayout::Text),
    ("Email", KeyboardLayout::Email),
    ("URL", KeyboardLayout::Url),
    ("Number", KeyboardLayout::Numbers),
    ("Decimal", KeyboardLayout::Decimal),
    ("Phone", KeyboardLayout::Phone),
];

pub(super) struct Typing {
    pub layout: usize,
    pub field: Entity<InputState>,
    pub count: Option<usize>,
}
impl Typing {
    pub(super) fn new(w: &mut Window, cx: &mut Context<Gallery>) -> Self {
        let field = cx.new(|cx| InputState::new(w, cx).placeholder("Type here"));
        cx.subscribe(&field, |g, _, ev: &InputEvent, cx| {
            if matches!(ev, InputEvent::Change) {
                g.pad.count = None;
                cx.notify()
            }
        })
        .detach();
        Self {
            field,
            layout: 0,
            count: None,
        }
    }
}

impl Gallery {
    pub(super) fn keyboard_demo(&self, p: Palette, cx: &Context<Self>) -> Div {
        let s = &self.pad;
        let f = Form::new(p);
        let layout = Picker::new(
            "choose-pad",
            "Layout",
            LAYOUTS
                .iter()
                .enumerate()
                .map(|(i, &(title, _))| Choice::new(title, s.layout == i, i))
                .collect(),
            cx.listener(|g, &i, _, cx| {
                g.pad.layout = i;
                cx.notify()
            }),
        )
        .top_inset(68.)
        .track_scroll(&self.document.scroll)
        .probe("pad-layout");
        let status = if let Some(n) = s.count {
            format!("{n} characters entered")
        } else {
            "Sample input".to_string()
        };
        let keys = VirtualKeyboard::new(
            "pad",
            &s.field,
            cx.listener(|g, _, w, cx| {
                g.pad.count = Some(g.pad.field.read(cx).value().chars().count());
                w.focus(&g.focus, cx);
                cx.notify();
            }),
        )
        .layout(LAYOUTS[s.layout].1);
        let limit = if s.layout < 3 { 588. } else { 352. };
        f.card()
            .child(row().justify_between().child(layout).child(f.hint(status)))
            .child(probe("pad-editor", text_field(&s.field, false)).w_full())
            .child(div().w_full().max_w(px(limit)).mx_auto().child(keys))
    }
}
