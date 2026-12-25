use super::*;
use glass::{
    CalendarEvent, CalendarView, Date, DatePicker, Month, Time, TimePicker, Weekday, WheelPicker,
};

pub(super) struct Schedule {
    pub day: Date,
    pub visible: Date,
    pub end: Option<Date>,
    pub mode: usize,
    pub extra: Vec<Date>,
    pub sunday: bool,
    pub date: Date,
    pub clock: Time,
    pub military: bool,
    pub interval: usize,
}

fn day(day: u8) -> Date {
    Date::from_calendar_date(2028, Month::February, day).unwrap()
}

impl Default for Schedule {
    fn default() -> Self {
        Self {
            day: day(14),
            visible: day(14),
            end: None,
            mode: 0,
            extra: vec![],
            sunday: false,
            date: day(14),
            clock: Time::from_hms(9, 30, 0).unwrap(),
            military: false,
            interval: 1,
        }
    }
}
impl Schedule {
    pub(super) fn reset_calendar(&mut self) {
        self.day = day(14);
        self.visible = self.day;
        self.mode = 0;
        self.end = None;
        self.extra.clear();
        self.sunday = false;
    }
    pub(super) fn reset_clock(&mut self) {
        self.date = day(14);
        self.clock = Time::from_hms(9, 30, 0).unwrap();
        self.military = false;
        self.interval = 1;
    }
    fn pick(&mut self, d: Date) {
        self.visible = d;
        match self.mode {
            2 => {
                if self.extra.contains(&d) {
                    self.extra.retain(|v| *v != d)
                } else {
                    self.extra.push(d)
                }
            }
            1 if self.end.is_none() => self.end = Some(d),
            _ => {
                self.day = d;
                self.end = None;
            }
        }
    }
}

impl Gallery {
    pub(super) fn calendar(&self, p: Palette, cx: &Context<Self>) -> Div {
        let s = &self.dates;
        let f = Form::new(p);
        let mode = Tabs::labels(
            "pick-mode",
            p,
            ["Single", "Range", "Multiple"]
                .into_iter()
                .enumerate()
                .map(|(i, label)| (label, i == s.mode, i)),
            false,
            cx.listener(|g, &i, _, cx| {
                g.dates.mode = i;
                g.dates.end = None;
                g.dates.extra = vec![g.dates.day];
                cx.notify()
            }),
        );
        let first = Switch::new(
            "sunday",
            "Sunday first",
            s.sunday,
            cx.listener(|g, _, _, cx| {
                g.dates.sunday = !g.dates.sunday;
                cx.notify()
            }),
        );
        let mut calendar = CalendarView::new(
            "month",
            s.visible,
            Some(s.day),
            cx.listener(|g, event, _, cx| {
                match *event {
                    CalendarEvent::Browse(d) => g.dates.visible = d,
                    CalendarEvent::Pick(d) => g.dates.pick(d),
                }
                cx.notify()
            }),
        )
        .week_starts(if s.sunday {
            Weekday::Sunday
        } else {
            Weekday::Monday
        })
        .today(day(10))
        .decorated([day(9), day(23), day(29)])
        .allowed(
            Date::from_calendar_date(2024, Month::January, 1).unwrap()
                ..=Date::from_calendar_date(2032, Month::December, 31).unwrap(),
        );
        let label = if s.mode == 2 {
            calendar = calendar.selected(s.extra.clone());
            format!("{} dates selected", s.extra.len())
        } else if let Some(end) = s.end {
            calendar = calendar.range(s.day, end);
            format!("{}   –   {}", s.day.min(end), s.day.max(end))
        } else {
            s.day.to_string()
        };
        f.card()
            .gap(px(9.))
            .child(row().child(mode).child(gap()).child(first))
            .child(glass::components::hairline(p))
            .child(col().w_full().max_w(px(398.)).mx_auto().child(calendar))
            .child(row().justify_center().child(bold(label, 14., p.blue)))
    }
    pub(super) fn wheels(&self, p: Palette, cx: &Context<Self>) -> Div {
        const STEP: [u8; 4] = [1, 5, 10, 15];
        let s = &self.dates;
        let f = Form::new(p);
        let date = DatePicker::new(
            "date",
            s.date,
            cx.listener(|g, &date, _, cx| {
                g.dates.date = date;
                cx.notify()
            }),
        )
        .track_scroll(&self.document.scroll)
        .top_inset(64.);
        let mut time = TimePicker::new(
            "time",
            s.clock,
            cx.listener(|g, &v, _, cx| {
                g.dates.clock = v;
                cx.notify()
            }),
        )
        .minute_interval(STEP[s.interval]);
        if !s.military {
            time = time.periods("AM", "PM")
        }
        let interval = WheelPicker::new(
            "precision",
            "Interval",
            STEP.map(|m| format!("{m} min")),
            s.interval,
            cx.listener(|g, &i, _, cx| {
                g.dates.interval = i;
                cx.notify()
            }),
        )
        .width(124.);
        let clock = Switch::new(
            "military",
            "24-hour clock",
            s.military,
            cx.listener(|g, _, _, cx| {
                g.dates.military = !g.dates.military;
                cx.notify()
            }),
        );
        f.card()
            .gap(px(15.))
            .child(f.section("Starts").child(gap()).child(date))
            .child(glass::components::hairline(p))
            .child(
                row()
                    .justify_center()
                    .gap(px(44.))
                    .child(
                        col()
                            .gap(px(8.))
                            .items_center()
                            .child(f.hint("Time"))
                            .child(time),
                    )
                    .child(
                        col()
                            .gap(px(8.))
                            .items_center()
                            .child(f.hint("Interval"))
                            .child(interval),
                    ),
            )
            .child(glass::components::hairline(p))
            .child(
                row()
                    .child(bold(
                        format!("{}   {:02}:{:02}", s.date, s.clock.hour(), s.clock.minute()),
                        16.,
                        p.ink,
                    ))
                    .child(gap())
                    .child(clock),
            )
    }
}
