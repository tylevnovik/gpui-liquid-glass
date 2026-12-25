use super::*;
use glass::{CheckState, Checkbox, Disclosure, ListRow, ListSection, RadioGroup};

pub(super) struct Preferences {
    pub silent: bool,
    pub channels: [bool; 3],
    pub expanded: bool,
    pub sound: usize,
    pub priority: usize,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            silent: false,
            channels: [true, false, true],
            expanded: false,
            sound: 1,
            priority: 0,
        }
    }
}
impl Gallery {
    pub(super) fn settings_demo(&self, p: Palette, cx: &Context<Self>) -> Div {
        let f = Form::new(p);
        let s = &self.prefs;
        let n = s.channels.iter().filter(|&&v| v).count();
        let master = Checkbox::new(
            "all-alerts",
            "All channels",
            CheckState::aggregate(s.channels),
            cx.listener(|g, &on, _, cx| {
                g.prefs.channels.fill(on);
                cx.notify()
            }),
        );
        let choices = ["Mentions", "Direct messages", "Reactions"]
            .into_iter()
            .enumerate()
            .map(|(i, label)| {
                Checkbox::new(
                    ("alert", i),
                    label,
                    s.channels[i],
                    cx.listener(move |g, &on, _, cx| {
                        g.prefs.channels[i] = on;
                        cx.notify()
                    }),
                )
            });
        let options = col()
            .pl(px(34.))
            .pr(px(12.))
            .pb(px(10.))
            .child(probe("all-alerts-row", master))
            .child(probe(
                "channels",
                row().flex_wrap().gap(px(14.)).pl(px(19.)).children(choices),
            ));
        let controls = Disclosure::new(
            "alert-details",
            "Alerts",
            s.expanded,
            options,
            cx.listener(|g, &open, _, cx| {
                g.prefs.expanded = open;
                cx.notify()
            }),
        )
        .detail(format!("{n} of 3"));
        let silent = Switch::new(
            "silent-mode",
            "Silent mode",
            s.silent,
            cx.listener(|g, _, _, cx| {
                g.prefs.silent = !g.prefs.silent;
                cx.notify()
            }),
        );
        let sounds = ["None", "Chime", "Ripple", "Echo"];
        let tones = RadioGroup::new(
            "sound-options",
            "Alert sound",
            sounds,
            Some(s.sound),
            cx.listener(|g, &i, _, cx| {
                g.prefs.sound = i;
                cx.notify()
            }),
        )
        .horizontal()
        .disable(2);
        let when = ["Always", "When unlocked", "Never"];
        let preview = Picker::new(
            "previews",
            when[s.priority],
            when.into_iter()
                .enumerate()
                .map(|(i, v)| Choice::new(v, s.priority == i, i))
                .collect(),
            cx.listener(|g, &i, _, cx| {
                g.prefs.priority = i;
                cx.notify()
            }),
        )
        .style(glass::PickerStyle::End)
        .top_inset(68.)
        .track_scroll(&self.document.scroll)
        .probe("preview-policy");
        let priority = ListRow::new("preview", "Show previews")
            .icon(Icon::Eye, 0x1985ee)
            .accessory(preview);
        f.stack()
            .gap(px(18.))
            .child(
                ListSection::new("Notifications")
                    .inset(55.)
                    .child(
                        ListRow::new("silent", "Silent mode")
                            .icon(Icon::BellOff, 0xe84a5e)
                            .accessory(silent.accessory()),
                    )
                    .child(priority)
                    .child(controls),
            )
            .child(
                ListSection::new("Alert sound")
                    .child(row().px(px(10.)).py(px(8.)).child(tones))
                    .footer(if s.silent {
                        "Sounds are muted. Your choice will be kept.".into()
                    } else {
                        format!("{}  ·  Ripple is unavailable.", sounds[s.sound])
                    }),
            )
    }
}
