//! A bounded, one-based pager with a draft text field and drag preview.
//! The host owns the input, the committed offset and any data requests.
pub use crate::tabs::scrubber::Seek;
use crate::{components::*, document::Form, tabs::scrubber::Scrubber};
use gpui_kit::{
    assets::IconName as G,
    component::{
        input::{Input, InputState},
        tooltip::Tooltip,
    },
    prelude::*,
    *,
};
use std::rc::Rc;
fn number(n: usize) -> String {
    let raw = n.to_string();
    let mut out = String::new();
    for (i, c) in raw.chars().enumerate() {
        if i > 0 && (raw.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}
pub fn parse_page(value: &str, last: usize) -> Option<usize> {
    let page = value.trim().chars().try_fold(0usize, |n, c| {
        let digit = match c {
            '0'..='9' => c as u32 - '0' as u32,
            '０'..='９' => c as u32 - '０' as u32,
            _ => return None,
        };
        n.checked_mul(10)?.checked_add(digit as usize)
    })?;
    (1..=last).contains(&page).then_some(page)
}

// Always show the first, current, adjacent and last pages. A single missing
// number is less useful as an ellipsis than as a direct destination.
fn destinations(page: usize, last: usize) -> Vec<Option<usize>> {
    if last <= 7 {
        return (1..=last).map(Some).collect();
    }
    let pivot = page.clamp(4, last - 3);
    let start = if pivot == 4 { 2 } else { pivot - 1 };
    let end = if pivot == last - 3 {
        last - 1
    } else {
        pivot + 1
    };
    let mut cells = vec![Some(1)];
    if start > 2 {
        cells.push(None);
    }
    cells.extend((start..=end).map(Some));
    if end < last - 1 {
        cells.push(None);
    }
    cells.push(Some(last));
    cells
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageAction {
    Edit,
    Go(usize),
    Scrub(Seek),
    Submit,
    Cancel,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Density {
    #[default]
    Full,
    Compact,
    /// A single page count doubles as the trigger in a narrow side pane.
    Inline,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    English,
    Chinese,
}

#[derive(Clone, Copy)]
pub struct Pagination {
    id: &'static str,
    total: usize,
    offset: usize,
    per: usize,
    unit: &'static str,
    width: f32,
    density: Density,
    language: Language,
    reveal: Option<f32>,
}
type Change = Rc<dyn Fn(&PageAction, &mut Window, &mut App)>;
fn control(id: &'static str, index: usize, action: PageAction, change: &Change) -> Stateful<Div> {
    let handler = change.clone();
    tap((id, index)).on_click(move |_, w, cx| {
        cx.stop_propagation();
        handler(&action, w, cx);
    })
}

impl Pagination {
    pub fn new(id: &'static str, total: usize, offset: usize, per_page: usize) -> Self {
        let per = per_page.max(1);
        let offset = offset.min(total.saturating_sub(1) / per * per);
        Self {
            id,
            total,
            offset,
            per,
            unit: "items",
            width: 680.,
            density: Density::Full,
            language: Language::English,
            reveal: None,
        }
    }
    pub fn last(&self) -> usize {
        self.total.div_ceil(self.per).max(1)
    }
    pub fn page(&self) -> usize {
        self.offset / self.per + 1
    }
    pub fn offset_for(&self, page: usize) -> usize {
        (page.clamp(1, self.last()) - 1) * self.per
    }
    pub fn density(mut self, density: Density, width: f32) -> Self {
        self.density = density;
        self.width = width;
        self
    }
    pub fn language(mut self, language: Language, unit: &'static str) -> Self {
        self.language = language;
        self.unit = unit;
        self
    }
    /// When a paired footer changes the page, bring the header back into view.
    pub fn reveal_on_change(mut self, inset: f32) -> Self {
        self.reveal = Some(inset);
        self
    }
    pub fn build(
        self,
        field: &Entity<InputState>,
        editor: Option<Editor>,
        scroll: &ScrollHandle,
        cx: &App,
        change: impl Fn(&PageAction, &mut Window, &mut App) + 'static,
    ) -> Div {
        let p = Palette::get(cx);
        let last = self.last();
        let page = self.page();
        let Pagination {
            id,
            total,
            offset,
            per,
            unit,
            ..
        } = self;
        let zh = self.language == Language::Chinese;
        if last == 1 {
            return Form::new(p).hint(format!(
                "{}{} {unit}",
                if zh { "共 " } else { "" },
                number(total)
            ));
        }
        let directory = self.density == Density::Inline;
        let compact = self.density != Density::Full;
        let value = field.read(cx).value();
        let preview = editor.and_then(|e| e.preview).map(|n| n.clamp(1, last));
        let invalid = preview.is_none()
            && editor.is_some_and(|e| e.invalid && parse_page(&value, last).is_none());
        let active = editor;
        let change: Change = Rc::new(change);
        let info = if invalid {
            text(
                if zh {
                    format!("请输入 1–{} 的整数页码", number(last))
                } else {
                    format!("Enter a page from 1 to {}", number(last))
                },
                12.,
                p.minus,
            )
        } else {
            let start = offset.saturating_add(1).min(total);
            let end = offset.saturating_add(per).min(total);
            text(
                format!(
                    "{}–{} / {} {unit}",
                    number(start),
                    number(end),
                    number(total)
                ),
                12.,
                p.muted,
            )
        };

        let arrow = |next: bool| {
            let (glyph, label, available) = if next {
                (
                    G::ChevronRight,
                    if zh { "下一页" } else { "Next page" },
                    page < last,
                )
            } else {
                (
                    G::ChevronLeft,
                    if zh { "上一页" } else { "Previous page" },
                    page > 1,
                )
            };
            if available {
                control(
                    id,
                    usize::from(next),
                    PageAction::Go(if next { page + 1 } else { page - 1 }),
                    &change,
                )
                .relative()
                .size(px(29.))
                .justify_center()
                .rounded_full()
                .with_feedback(p.feedback())
                .child(icon(glyph, 15., p.ink))
                .role(Role::Button)
                .aria_label(label)
                .tooltip(move |w, cx| Tooltip::new(label).build(w, cx))
                .into_any_element()
            } else {
                row()
                    .size(px(29.))
                    .justify_center()
                    .child(icon(glyph, 15., p.faint))
                    .opacity(0.38)
                    .into_any_element()
            }
        };
        let mut buttons = row().flex_shrink_0().gap(px(2.)).child(arrow(false));
        let cells = if compact {
            vec![Some(page)]
        } else {
            destinations(page, last)
        };
        for (index, cell) in cells.into_iter().enumerate() {
            if let Some(n) = cell {
                let on = n == page;
                let action = if on {
                    PageAction::Edit
                } else {
                    PageAction::Go(n)
                };
                let label = if !zh {
                    if on {
                        format!("Page {n}, edit page")
                    } else {
                        format!("Page {n}")
                    }
                } else if on {
                    format!("当前第 {n} 页，输入页码")
                } else {
                    format!("第 {n} 页")
                };
                let caption = if directory {
                    format!("{n} / {last}")
                } else {
                    n.to_string()
                };
                buttons = buttons.child(
                    Form::new(p)
                        .chip(control(id, index + 2, action, &change), caption, on)
                        .when(directory, |d| {
                            d.tooltip(move |w, cx| {
                                Tooltip::new(if zh {
                                    "点击输入页码"
                                } else {
                                    "Enter page number"
                                })
                                .build(w, cx)
                            })
                        })
                        .min_w(px(28.))
                        .px(px(7.))
                        .justify_center()
                        .role(Role::Button)
                        .aria_label(label),
                );
            } else {
                buttons = buttons.child(text("…", 12., p.muted).w(px(18.)).text_center());
            }
        }
        buttons = buttons.child(arrow(true));
        let width = (last.to_string().len() as f32 * 8. + 19.).max(46.);
        let jump = row()
            .relative()
            .h(px(30.))
            .flex_shrink_0()
            .rounded(p.radius(6., 15.))
            .bg(p.shade(if p.dark { 20 } else { 10 }))
            .border_1()
            .border_color(if invalid {
                rgb(p.minus)
            } else if active.is_some() {
                rgb(p.blue)
            } else {
                p.stroke()
            });
        let jump = if active.is_some() {
            jump.child(
                div()
                    .w(px(width))
                    .pl(px(3.))
                    .relative()
                    .child(
                        div().when(preview.is_some(), |d| d.opacity(0.)).child(
                            Input::new(field)
                                .appearance(false)
                                .cleanable(false)
                                .h(px(26.))
                                .px(px(2.))
                                .py_0()
                                .text_size(px(13.)),
                        ),
                    )
                    .when_some(preview, |d, n| {
                        d.child(row().absolute().inset_0().justify_center().child(text(
                            n.to_string(),
                            13.,
                            p.ink,
                        )))
                    }),
            )
            .child(
                control(id, 10, PageAction::Submit, &change)
                    .role(Role::Button)
                    .aria_label(if zh { "跳转" } else { "Go" })
                    .size(px(24.))
                    .mr(px(2.))
                    .justify_center()
                    .rounded_full()
                    .when(!p.glass, |d| d.bg(p.action_fill()))
                    .relative()
                    .with_feedback(p.primary_feedback())
                    .on_mouse_down(MouseButton::Left, |_, w, _| w.prevent_default())
                    .child(icon(G::ArrowRight, 14., p.on_accent()))
                    .tooltip(move |w, cx| {
                        Tooltip::new(if zh {
                            "↑ ↓ 微调 · Enter 跳转 · Esc 取消"
                        } else {
                            "↑ ↓ Step · Enter Go · Esc Cancel"
                        })
                        .build(w, cx)
                    }),
            )
        } else {
            jump.child(
                control(id, 11, PageAction::Edit, &change)
                    .h_full()
                    .w(px(width + 26.))
                    .rounded_full()
                    .gap(px(5.))
                    .justify_center()
                    .role(Role::Button)
                    .aria_label(if zh {
                        "跳转到指定页"
                    } else {
                        "Go to page"
                    })
                    .relative()
                    .with_feedback(p.feedback())
                    .child(text(if zh { "跳页" } else { "Jump" }, 12., p.ink))
                    .child(icon(G::ArrowRight, 13., p.muted))
                    .tooltip(move |w, cx| {
                        Tooltip::new(if zh {
                            format!("输入或拖动选择页码 · 共 {} 页", number(last))
                        } else {
                            format!("Type or drag to jump · {} pages", number(last))
                        })
                        .build(w, cx)
                    }),
            )
        };
        let scroll = scroll.clone();
        let cancel = change.clone();
        let controls = row()
            .flex_shrink_0()
            .gap(px(9.))
            .when(active.is_some(), |el| {
                el.on_mouse_down_out(move |_, w, cx| cancel(&PageAction::Cancel, w, cx))
            })
            .on_children_prepainted(move |bounds, w, cx| {
                // Paired pagers stay mounted during a read. Move back to the
                // results only after a new page arrives below an offscreen
                // header. Failed requests and history restoration stay put.
                if let Some(inset) = self.reveal {
                    let changed = w.with_global_id(id.into(), |key, w| {
                        w.with_element_state(key, |old: Option<usize>, _| {
                            (old.is_some_and(|n| n != offset), offset)
                        })
                    });
                    let top = scroll.bounds().origin.y + px(inset);
                    let y = bounds[0].origin.y;
                    if changed && y < top {
                        let mut pos = scroll.offset();
                        pos.y = (pos.y + top + px(92.) - y).min(px(0.));
                        scroll.set_offset(pos);
                        w.request_animation_frame();
                    }
                }
                #[cfg(feature = "capture")]
                crate::capture::record(id, &bounds, cx);
                #[cfg(not(feature = "capture"))]
                let _ = cx;
            })
            .child(if directory && invalid {
                text(
                    if zh {
                        format!("请输入 1–{} 页", number(last))
                    } else {
                        format!("1–{} only", number(last))
                    },
                    12.,
                    p.minus,
                )
                .w(px(108.))
                .text_center()
                .into_any_element()
            } else if active.is_some() {
                let width = if compact {
                    108.
                } else {
                    (self.width - 300.).clamp(108., 224.)
                };
                Scrubber {
                    id,
                    label: if zh {
                        "拖动选择页码"
                    } else {
                        "Drag to preview a page"
                    },
                    page: preview.or_else(|| parse_page(&value, last)).unwrap_or(page),
                    last,
                    width,
                    seek: Rc::new(move |a, w, cx| change(&PageAction::Scrub(*a), w, cx)),
                }
                .into_any_element()
            } else {
                buttons.into_any_element()
            })
            .when(!directory || active.is_some(), |d| d.child(jump));
        Form::new(p)
            .actions()
            .w_full()
            .when(!directory || active.is_none(), |d| {
                d.child(info).child(gap())
            })
            .when(directory && active.is_some(), |d| d.justify_center())
            .child(controls)
    }
}

/// A pending drag is transient and never overwrites the draft in the input.
#[derive(Default, Clone, Copy, Debug)]
pub struct Editor {
    pub invalid: bool,
    pub preview: Option<usize>,
}
impl Editor {
    pub fn step(
        field: &Entity<InputState>,
        current: usize,
        last: usize,
        up: bool,
        w: &mut Window,
        cx: &mut App,
    ) {
        let page = parse_page(&field.read(cx).value(), last).unwrap_or(current);
        let next = if up {
            page.saturating_add(1).min(last)
        } else {
            page.saturating_sub(1).max(1)
        };
        field.update(cx, |i, cx| {
            i.set_value(next.to_string(), w, cx);
            i.select_all(w, cx);
        });
    }
    pub fn begin(field: &Entity<InputState>, current: usize, w: &mut Window, cx: &mut App) {
        field.update(cx, |i, cx| {
            i.set_text_align(TextAlign::Center, cx);
            i.set_value(current.to_string(), w, cx);
            i.focus(w, cx);
            i.select_all(w, cx);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::{destinations, parse_page};

    #[test]
    fn only_positive_pages_in_range_can_navigate() {
        for (s, p) in [("1", 1), ("  ０３   ", 3), ("３425", 3425)] {
            assert_eq!(parse_page(s, 3425), Some(p));
        }
        for s in [
            "",
            "0",
            "-3",
            "+1",
            "1.2",
            "3 4",
            "3e2",
            "3426",
            "第一",
            "99999999999999999999999999999999",
        ] {
            assert_eq!(parse_page(s, 3425), None);
        }
    }

    #[test]
    fn page_window_is_bounded_ordered_and_reaches_both_ends() {
        for last in [1, 2, 6, 7, 8, 10, 35, 3425, 24393000] {
            for n in [
                1,
                2,
                3,
                4,
                5,
                last / 2,
                last - 3.min(last - 1),
                last - 1,
                last,
            ] {
                if n == 0 || n > last {
                    continue;
                }
                let cells = destinations(n, last);
                assert!(cells.len() <= 7, "{n} / {last}: {cells:?}");
                assert_eq!(cells[0], Some(1));
                assert_eq!(*cells.last().unwrap(), Some(last));
                assert!(cells.contains(&Some(n)));
                assert!(cells.iter().flatten().is_sorted());
                for pair in cells.windows(2) {
                    if let [Some(a), Some(b)] = pair {
                        assert_eq!(*b, *a + 1);
                    }
                }
            }
        }
    }
}
