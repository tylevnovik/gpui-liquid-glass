//! File dialogs delegate to the Windows shell. The image chooser accepts
//! caller-provided previews, so opening it never scans the user's files.
use super::*;
use std::path::{Path, PathBuf};

/// Request file or folder paths. Use only in response to a user action. A
/// cancelled dialog is `Ok(None)`, distinct from a shell error. The host
/// chooses if, when and how to access the returned paths.
#[derive(Clone, Debug, Default)]
pub struct DocumentPicker {
    folders: bool,
    multiple: bool,
    prompt: Option<SharedString>,
}
impl DocumentPicker {
    pub fn files() -> Self {
        Self::default()
    }
    pub fn folders() -> Self {
        Self {
            folders: true,
            ..Self::default()
        }
    }
    pub fn multiple(mut self, allow: bool) -> Self {
        self.multiple = allow;
        self
    }
    pub fn prompt(mut self, label: impl Into<SharedString>) -> Self {
        self.prompt = Some(label.into());
        self
    }
    fn options(self) -> PathPromptOptions {
        PathPromptOptions {
            files: !self.folders,
            directories: self.folders,
            multiple: self.multiple,
            prompt: self.prompt,
        }
    }
    pub fn open(self, cx: &App) -> Task<anyhow::Result<Option<Vec<PathBuf>>>> {
        let rx = cx.prompt_for_paths(self.options());
        cx.background_executor().spawn(async move { rx.await? })
    }
    /// Request an output path without writing a file.
    pub fn save(
        directory: &Path,
        name: Option<&str>,
        cx: &App,
    ) -> Task<anyhow::Result<Option<PathBuf>>> {
        let rx = cx.prompt_for_new_path(directory, name);
        cx.background_executor().spawn(async move { rx.await? })
    }
}

#[derive(Default)]
struct Draft {
    open: bool,
    chosen: Option<SharedString>,
}

/// Single-image picker backed by a collection and a modal sheet. The caller
/// supplies a stable key and thumbnail for each entry. Keep this mounted so
/// the sheet can animate shut. `None` signals cancellation, not deletion.
#[derive(gpui::IntoElement)]
pub struct ImagePicker {
    id: &'static str,
    title: SharedString,
    visible: bool,
    entries: Vec<CollectionItem>,
    selected: Option<SharedString>,
    cols: usize,
    accept: SharedString,
    empty: SharedString,
    finish: Handler<Option<SharedString>>,
}
impl ImagePicker {
    pub fn new(
        id: &'static str,
        title: impl Into<SharedString>,
        visible: bool,
        entries: impl IntoIterator<Item = CollectionItem>,
        finish: impl Fn(&Option<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            title: title.into(),
            visible,
            entries: entries.into_iter().collect(),
            selected: None,
            cols: 3,
            accept: "Choose".into(),
            empty: "No images".into(),
            finish: Rc::new(finish),
        }
    }
    /// Current committed image. Opening creates a draft selection.
    pub fn selected(mut self, key: impl Into<SharedString>) -> Self {
        self.selected = Some(key.into());
        self
    }
    pub fn columns(mut self, cols: usize) -> Self {
        self.cols = cols.clamp(1, 8);
        self
    }
    pub fn labels(
        mut self,
        choose: impl Into<SharedString>,
        empty: impl Into<SharedString>,
    ) -> Self {
        self.accept = choose.into();
        self.empty = empty.into();
        self
    }
}
impl RenderOnce for ImagePicker {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            title,
            visible,
            entries,
            selected,
            cols,
            accept,
            empty,
            finish,
        } = self;
        let p = Palette::get(cx);
        let state = w.use_keyed_state((ElementId::from(id), "image-selection"), cx, |_, _| {
            Draft::default()
        });
        let choice = state.update(cx, |s, _| {
            if visible && !s.open {
                s.chosen = selected
            }
            s.open = visible;
            s.chosen
                .clone()
                .filter(|key| entries.iter().any(|item| item.key() == key))
        });
        // 100 pt thumbnail, caption and card insets, plus the header.
        // Oversized thumbnails or long albums scroll within the sheet.
        let cols = cols.min(((f32::from(w.viewport_size().width) - 50.) / 111.).max(1.) as usize);
        let height = if entries.is_empty() {
            322.
        } else {
            96. + 154. * (entries.len().div_ceil(cols).min(3) as f32)
        };
        let body = if entries.is_empty() {
            col()
                .w_full()
                .h(px(225.))
                .items_center()
                .justify_center()
                .gap(px(14.))
                .child(icon(Symbol::Image, 39., p.muted))
                .child(text(empty, 15., p.muted))
                .into_any_element()
        } else {
            let items = entries.into_iter().map(|item| {
                let on = Some(item.key()) == choice.as_ref();
                item.selected(on)
            });
            CollectionView::new(
                id,
                title.clone(),
                items,
                w.listener_for(&state, |s, e: &CollectionEvent, _, cx| {
                    if s.open {
                        s.chosen = Some(e.key.clone());
                        cx.notify()
                    }
                }),
            )
            .columns(cols)
            .into_any_element()
        };
        let inactive = !visible || choice.is_none();
        let submit = finish.clone();
        let commit = ActionButton::new((id, 1usize), accept, move |_, w, cx| {
            if !inactive {
                submit(&choice, w, cx)
            }
        })
        .style(ButtonStyle::Filled)
        .disabled(inactive);
        Sheet::new(
            id,
            title,
            visible.then_some(Detent::Medium),
            body,
            move |level, w, cx| {
                if visible && level.is_none() {
                    finish(&None, w, cx)
                }
            },
        )
        .medium_height(height)
        .width(610.)
        .expandable(false)
        .close_label(crate::components::Labels::get(cx).cancel)
        .trailing(commit)
    }
}

#[cfg(test)]
mod tests {
    use super::DocumentPicker;
    #[test]
    fn document_and_folder_requests_have_distinct_scopes() {
        let opt = DocumentPicker::files()
            .multiple(true)
            .prompt("Attach")
            .options();
        assert!(opt.files && opt.multiple && !opt.directories);
        assert_eq!(opt.prompt.as_deref(), Some("Attach"));
        let opt = DocumentPicker::folders().options();
        assert!(opt.directories && !opt.files && !opt.multiple);
    }
}
