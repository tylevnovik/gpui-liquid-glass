//! Gregorian dates are ordinary `time::Date` values. The owner handles
//! display month and selection separately. Browsing never commits a date.
use super::*;
use std::ops::RangeInclusive;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalendarEvent {
    Browse(Date),
    Pick(Date),
}

#[derive(Clone, Copy)]
pub struct CalendarLabels {
    /// Monday first, regardless of the chosen visual week start.
    pub weekdays: [&'static str; 7],
    pub months: [&'static str; 12],
    pub previous: &'static str,
    pub next: &'static str,
}
impl Default for CalendarLabels {
    fn default() -> Self {
        Self {
            weekdays: ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"],
            months: [
                "January",
                "February",
                "March",
                "April",
                "May",
                "June",
                "July",
                "August",
                "September",
                "October",
                "November",
                "December",
            ],
            previous: "Previous month",
            next: "Next month",
        }
    }
}

fn month(day: Date) -> (i32, Month) {
    (day.year(), day.month())
}
fn adjusted(year: i32, m: Month, day: u8) -> Option<Date> {
    Date::from_calendar_date(year, m, day.min(m.length(year))).ok()
}
fn shift(date: Date, months: i32) -> Option<Date> {
    let index = date.year() * 12 + date.month() as i32 - 1 + months;
    let next = Month::try_from((1 + index.rem_euclid(12)) as u8).ok()?;
    adjusted(index.div_euclid(12), next, date.day())
}
fn start_slot(first: Weekday, actual: Weekday) -> usize {
    ((7 + actual.number_days_from_monday() - first.number_days_from_monday()) % 7) as usize
}
#[derive(Default)]
struct Cursor {
    jump: bool,
    date: Option<Date>,
}

#[derive(gpui::IntoElement)]
pub struct CalendarView {
    id: &'static str,
    visible: Date,
    selection: Vec<Date>,
    range: Option<RangeInclusive<Date>>,
    allowed: RangeInclusive<Date>,
    today: Option<Date>,
    decorated: Vec<Date>,
    start: Weekday,
    copy: CalendarLabels,
    action: Handler<CalendarEvent>,
}
impl CalendarView {
    pub fn new(
        id: &'static str,
        visible: Date,
        selected: Option<Date>,
        action: impl Fn(&CalendarEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            visible,
            selection: selected.into_iter().collect(),
            range: None,
            allowed: Date::MIN..=Date::MAX,
            today: None,
            decorated: vec![],
            start: Weekday::Sunday,
            copy: CalendarLabels::default(),
            action: Rc::new(action),
        }
    }
    pub fn labels(mut self, labels: CalendarLabels) -> Self {
        self.copy = labels;
        self
    }
    pub fn week_starts(mut self, day: Weekday) -> Self {
        self.start = day;
        self
    }
    pub fn today(mut self, date: Date) -> Self {
        self.today = Some(date);
        self
    }
    pub fn decorated(mut self, dates: impl IntoIterator<Item = Date>) -> Self {
        self.decorated = dates.into_iter().collect();
        self
    }
    pub fn selected(mut self, dates: impl IntoIterator<Item = Date>) -> Self {
        self.selection = dates.into_iter().collect();
        self.range = None;
        self
    }
    pub fn range(mut self, a: Date, b: Date) -> Self {
        self.range = Some(a.min(b)..=a.max(b));
        self.selection = vec![a, b];
        self
    }
    pub fn allowed(mut self, range: RangeInclusive<Date>) -> Self {
        let (a, b) = range.into_inner();
        self.allowed = a..=b.max(a);
        self
    }

    fn clipped(&self, d: Date) -> Date {
        d.clamp(*self.allowed.start(), *self.allowed.end())
    }

    fn jump(&self, date: Date, p: Palette) -> Div {
        let year = date.year();
        let first = year.saturating_sub(100).max(self.allowed.start().year());
        let last = year.saturating_add(100).min(self.allowed.end().year());
        let months = (1..=12)
            .filter_map(|n| Month::try_from(n).ok())
            .filter_map(|m| adjusted(year, m, date.day()))
            .map(|d| self.clipped(d))
            .fold(Vec::new(), |mut days, d| {
                if days.last().is_none_or(|&prev| month(prev) != month(d)) {
                    days.push(d);
                }
                days
            });
        let selected = months
            .iter()
            .position(|d| month(*d) == month(date))
            .unwrap_or_default();
        let names = months
            .iter()
            .map(|d| self.copy.months[d.month() as usize - 1])
            .collect::<Vec<_>>();
        let choose = self.action.clone();
        let select_year = self.action.clone();
        let range = self.allowed.clone();
        let name = self.copy.months[date.month() as usize - 1];
        row()
            .justify_center()
            .gap(px(10.))
            .h(px(248.))
            .child(
                WheelPicker::new(
                    format!("{}-month", self.id),
                    name,
                    names,
                    selected,
                    move |&i, w, cx| choose(&CalendarEvent::Browse(months[i]), w, cx),
                )
                .width(146.),
            )
            .child(
                WheelPicker::new(
                    format!("{}-year", self.id),
                    year.to_string(),
                    (first..=last).map(|y| y.to_string()),
                    (year - first) as usize,
                    move |&i, w, cx| {
                        if let Some(d) = adjusted(first + i as i32, date.month(), date.day()) {
                            select_year(
                                &CalendarEvent::Browse(d.clamp(*range.start(), *range.end())),
                                w,
                                cx,
                            )
                        }
                    },
                )
                .width(98.),
            )
            .text_color(rgb(p.ink))
    }
}

impl RenderOnce for CalendarView {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::get(cx);
        let id = self.id;
        let view = self.clipped(self.visible);
        let cursor = w.use_keyed_state(id, cx, |_, _| Cursor::default());
        let jumping = cursor.read(cx).jump;
        let date = cursor
            .read(cx)
            .date
            .filter(|&d| self.allowed.contains(&d) && month(d) == month(view))
            .or_else(|| {
                self.selection
                    .iter()
                    .copied()
                    .find(|&d| month(d) == month(view) && self.allowed.contains(&d))
            })
            .unwrap_or(view);
        let title = format!(
            "{} {}",
            self.copy.months[view.month() as usize - 1],
            view.year()
        );
        let step = |forward: bool| {
            let target = shift(date, if forward { 1 } else { -1 })
                .map(|d| self.clipped(d))
                .filter(|&d| month(view) != month(d));
            let label = if forward {
                self.copy.next
            } else {
                self.copy.previous
            };
            let action = self.action.clone();

            ActionButton::new((id, usize::from(forward)), label, move |_, w, cx| {
                if let Some(d) = target {
                    action(&CalendarEvent::Browse(d), w, cx)
                }
            })
            .style(ButtonStyle::Plain)
            .symbol_only(if forward {
                Symbol::ChevronRight
            } else {
                Symbol::ChevronLeft
            })
            .disabled(target.is_none())
        };
        let titlebar = targets(
            id,
            row()
                .w_full()
                .child(
                    tap((id, 2usize))
                        .h(px(36.))
                        .relative()
                        .gap(px(5.))
                        .rounded_full()
                        .px(px(8.))
                        .aria_label(title.clone())
                        .aria_expanded(jumping)
                        .with_feedback(p.feedback())
                        .child(bold(title.clone(), 16., p.ink))
                        .child(icon(
                            if jumping {
                                Symbol::ChevronDown
                            } else {
                                Symbol::ChevronRight
                            },
                            16.,
                            p.blue,
                        ))
                        .on_click(w.listener_for(&cursor, |s, _, _, cx| {
                            s.jump = !s.jump;
                            s.date = None;
                            cx.notify()
                        })),
                )
                .child(crate::components::gap())
                .child(step(false))
                .child(step(true)),
        );
        let root = col().w_full().gap(px(5.)).child(titlebar);
        if jumping {
            return root
                .child(self.jump(view, p))
                .id((id, 3usize))
                .on_key_down(w.listener_for(&cursor, |s, e: &KeyDownEvent, _, cx| {
                    if e.keystroke.key == "escape" || e.keystroke.key == "enter" {
                        s.jump = false;
                        cx.notify();
                        cx.stop_propagation()
                    }
                }))
                .into_any_element();
        }
        let first = view.replace_day(1).expect("day one");
        let skip = start_slot(self.start, first.weekday());
        let days = view.month().length(view.year()) as usize;
        let mut grid = col()
            .w_full()
            .gap(px(2.))
            .child(row().children((0..7).map(|i| {
                let name =
                    self.copy.weekdays[(self.start.number_days_from_monday() as usize + i) % 7];
                text(name, 11.5, p.muted).flex_1().text_center().h(px(24.))
            })));
        let focus = w
            .use_keyed_state((id, 4usize), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let focused = focus.is_focused(w) && w.last_input_was_keyboard();
        for line in 0..6 {
            let mut week = row().w_full().h(px(35.));
            for i in 0..7 {
                let slot = 7 * line + i;
                if slot < skip || slot >= skip + days {
                    week = week.child(div().flex_1());
                    continue;
                }
                let day = slot - skip + 1;
                let d = first.replace_day(day as u8).expect("day in month");
                let on = self.selection.contains(&d);
                let span = self.range.as_ref().is_some_and(|r| r.contains(&d));
                let allowed = self.allowed.contains(&d);
                let color = if on {
                    p.on_accent()
                } else if Some(d) == self.today {
                    p.blue
                } else {
                    p.ink
                };
                let choose = self.action.clone();
                let focus = focus.clone();
                let circle = row()
                    .relative()
                    .size(px(34.))
                    .rounded_full()
                    .justify_center()
                    .when(on, |r| r.bg(p.action_fill()))
                    .when(focused && date == d, |r| r.shadow(focus_ring(p.blue)))
                    .when(allowed, |r| r.with_feedback(p.feedback()))
                    .child(text(day.to_string(), 15., color).font_weight(if on {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::NORMAL
                    }))
                    .when(self.decorated.contains(&d), |r| {
                        r.child(
                            div()
                                .absolute()
                                .bottom(px(2.))
                                .size(px(4.))
                                .rounded_full()
                                .bg(rgb(color)),
                        )
                    });
                let mut cell = row().flex_1().relative().justify_center();
                if let Some(r) = self.range.as_ref().filter(|_| span) {
                    cell = cell.child(
                        div()
                            .absolute()
                            .inset_0()
                            .top(px(2.))
                            .bottom(px(2.))
                            .when(i == 0 || day == 1, |b| b.rounded_l_full())
                            .when(i == 6 || day == days, |b| b.rounded_r_full())
                            .when(*r.start() == d, |b| b.left(relative(0.5)))
                            .when(*r.end() == d, |b| b.right(relative(0.5)))
                            .bg(tint(p.blue, 27)),
                    );
                }
                let cell = cell
                    .child(circle)
                    .id((id, day + 9))
                    .role(Role::GridCell)
                    .aria_label(d.to_string())
                    .aria_selected(on || span)
                    .when_else(
                        allowed,
                        |el| {
                            el.cursor_pointer().on_click(w.listener_for(
                                &cursor,
                                move |s, _, w, cx| {
                                    s.date = Some(d);
                                    w.focus(&focus, cx);
                                    choose(&CalendarEvent::Pick(d), w, cx);
                                    cx.notify()
                                },
                            ))
                        },
                        |el| el.opacity(0.3),
                    )
                    .a11y_disabled(!allowed);
                week = week.child(cell);
            }
            #[cfg(feature = "capture")]
            let week = week.on_children_prepainted(move |b, _, cx| {
                crate::capture::record(&format!("{id}-week-{line}"), &b, cx)
            });
            grid = grid.child(week);
        }
        root.child(
            grid.id((id, 5usize))
                .role(Role::Grid)
                .aria_label(title)
                .track_focus(&focus)
                .tab_stop(true)
                .on_key_down(w.listener_for(&cursor, move |s, e: &KeyDownEvent, w, cx| {
                    let delta = |n| date.checked_add(time::Duration::days(n));
                    let next = match e.keystroke.key.as_str() {
                        "left" => delta(-1),
                        "right" => delta(1),
                        "up" => delta(-7),
                        "down" => delta(7),
                        "home" => Some(first),
                        "end" => first.replace_day(days as u8).ok(),
                        "pageup" => shift(date, -1),
                        "pagedown" => shift(date, 1),
                        "enter" | "space" if !e.is_held => {
                            (self.action)(&CalendarEvent::Pick(date), w, cx);
                            None
                        }
                        _ => return,
                    };
                    if let Some(d) = next.filter(|d| self.allowed.contains(d)) {
                        s.date = Some(d);
                        if month(date) != month(d) {
                            (self.action)(&CalendarEvent::Browse(d), w, cx)
                        }
                    }
                    w.prevent_default();
                    cx.stop_propagation();
                    cx.notify();
                })),
        )
        .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{Date, Month, Weekday, shift, start_slot};
    #[test]
    fn calendar_edges() {
        let d = Date::from_calendar_date(2024, Month::January, 31).unwrap();
        assert_eq!(shift(d, 1).unwrap().day(), 29);
        assert_eq!(shift(d, 13).unwrap().day(), 28);
        assert_eq!(shift(d, -1).unwrap().year(), 2023);
        assert_eq!(shift(Date::MIN, -1), None);
        assert_eq!(shift(Date::MAX, 1), None);
        assert_eq!(start_slot(Weekday::Sunday, Weekday::Monday), 1);
        assert_eq!(start_slot(Weekday::Monday, Weekday::Sunday), 6);
    }
}
