//! Compact date control. Present the calendar adjacent to its value.
use super::*;
use std::ops::RangeInclusive;

struct Compact {
    open: bool,
    visible: Date,
}

#[derive(gpui::IntoElement)]
pub struct DatePicker {
    id: &'static str,
    value: Date,
    change: Handler<Date>,
    allowed: RangeInclusive<Date>,
    copy: CalendarLabels,
    first: Weekday,
    scroll: Option<ScrollHandle>,
    inset: f32,
    caption: Option<SharedString>,
}
impl DatePicker {
    pub fn new(
        id: &'static str,
        value: Date,
        change: impl Fn(&Date, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            value,
            change: Rc::new(change),
            allowed: Date::MIN..=Date::MAX,
            copy: CalendarLabels::default(),
            first: Weekday::Sunday,
            scroll: None,
            inset: 0.,
            caption: None,
        }
    }
    pub fn caption(mut self, s: impl Into<SharedString>) -> Self {
        self.caption = Some(s.into());
        self
    }
    pub fn labels(mut self, labels: CalendarLabels) -> Self {
        self.copy = labels;
        self
    }
    pub fn week_starts(mut self, weekday: Weekday) -> Self {
        self.first = weekday;
        self
    }
    pub fn allowed(mut self, range: RangeInclusive<Date>) -> Self {
        self.allowed = range;
        self
    }
    pub fn track_scroll(mut self, scroll: &ScrollHandle) -> Self {
        self.scroll = Some(scroll.clone());
        self
    }
    pub fn top_inset(mut self, inset: f32) -> Self {
        self.inset = inset;
        self
    }
}
impl RenderOnce for DatePicker {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            value,
            change,
            allowed,
            copy,
            first,
            scroll,
            inset,
            caption,
        } = self;
        let state = w.use_keyed_state((ElementId::from(id), "date"), cx, |_, _| Compact {
            open: false,
            visible: value,
        });
        let s = state.read(cx);
        let calendar = CalendarView::new(
            id,
            s.visible,
            Some(value),
            w.listener_for(&state, move |s, e: &CalendarEvent, w, cx| {
                match *e {
                    CalendarEvent::Browse(next) => s.visible = next,
                    CalendarEvent::Pick(next) => {
                        s.open = false;
                        change(&next, w, cx)
                    }
                }
                cx.notify()
            }),
        )
        .allowed(allowed)
        .labels(copy)
        .week_starts(first);
        let caption = caption.unwrap_or_else(|| {
            format!(
                "{} {}, {}",
                copy.months[value.month() as usize - 1],
                value.day(),
                value.year()
            )
            .into()
        });
        let mut popover = Popover::new(
            id,
            caption,
            s.open,
            calendar,
            w.listener_for(&state, move |s, &open: &bool, _, cx| {
                s.open = open;
                if open {
                    s.visible = value
                }
                cx.notify()
            }),
        )
        .width(356.)
        .top_inset(inset);
        if let Some(handle) = scroll {
            popover = popover.track_scroll(&handle)
        }
        popover
    }
}
