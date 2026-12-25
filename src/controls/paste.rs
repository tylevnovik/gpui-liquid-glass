//! Paste is always initiated by a user gesture. No probing at render time.
use super::*;

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum PasteStyle {
    Icon,
    Label,
    #[default]
    IconAndLabel,
}
type Source = Box<dyn Fn(&mut App) -> Option<ClipboardItem>>;
type Recipient = Box<dyn Fn(Option<ClipboardItem>, &mut Window, &mut App)>;
/// Passes the original clipboard item to the recipient, including images and
/// file lists. A recipient can opt into text, drop data or an internal format.
#[derive(gpui::IntoElement)]
pub struct PasteControl {
    id: ElementId,
    title: SharedString,
    style: PasteStyle,
    read: Source,
    receive: Recipient,
    disabled: bool,
}
impl PasteControl {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        receive: impl Fn(Option<ClipboardItem>, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            style: PasteStyle::default(),
            read: Box::new(|cx| cx.read_from_clipboard()),
            receive: Box::new(receive),
            disabled: false,
        }
    }
    /// Supply a private in-app clipboard, or use the system clipboard by default.
    pub fn source(mut self, source: impl Fn(&mut App) -> Option<ClipboardItem> + 'static) -> Self {
        self.read = Box::new(source);
        self
    }
    pub fn display(mut self, style: PasteStyle) -> Self {
        self.style = style;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}
impl RenderOnce for PasteControl {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let button = ActionButton::new(self.id, self.title, move |_, w, cx| {
            let item = (self.read)(cx);
            (self.receive)(item, w, cx)
        })
        .disabled(self.disabled);
        match self.style {
            PasteStyle::Icon => button.symbol_only(Symbol::Clipboard),
            PasteStyle::Label => button,
            PasteStyle::IconAndLabel => button.icon(Symbol::Clipboard),
        }
    }
}
