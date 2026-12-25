use super::*;

const CITIES: [(&str, &str); 10] = [
    ("Lisbon", "Portugal"),
    ("Kyoto", "Japan"),
    ("Helsinki", "Finland"),
    ("Lyon", "France"),
    ("Osaka", "Japan"),
    ("Turin", "Italy"),
    ("Lima", "Peru"),
    ("Nairobi", "Kenya"),
    ("Porto", "Portugal"),
    ("Seoul", "South Korea"),
];
const PRIORITIES: [&str; 3] = ["Normal", "Low", "High"];

impl Gallery {
    pub(super) fn pages(&self) -> Pagination {
        Pagination::new("pages", 997, self.inputs.offset, 8)
    }
    pub(super) fn paginate(&mut self, action: &PageAction, w: &mut Window, cx: &mut Context<Self>) {
        let pages = self.pages();
        let mut go = None;
        match *action {
            PageAction::Edit => {
                self.inputs.editor = Some(Editor::default());
                Editor::begin(&self.page, pages.page(), w, cx);
            }
            PageAction::Cancel => {
                self.inputs.editor = None;
                w.focus(&self.focus, cx);
            }
            PageAction::Submit => {
                go = parse_page(&self.page.read(cx).value(), pages.last());
                if go.is_none()
                    && let Some(editor) = self.inputs.editor.as_mut()
                {
                    editor.invalid = true;
                    self.page.update(cx, |f, cx| {
                        f.focus(w, cx);
                        f.select_all(w, cx);
                    });
                }
            }
            PageAction::Go(index) => go = Some(index),
            PageAction::Scrub(action) => {
                let Some(editor) = self.inputs.editor.as_mut() else {
                    return;
                };
                match action {
                    Seek::Preview(i) => editor.preview = Some(i),
                    Seek::Cancel => editor.preview = None,
                    Seek::Commit(i) => go = Some(i),
                }
            }
        }
        if let Some(page) = go {
            self.inputs.offset = pages.offset_for(page);
            self.inputs.editor = None;
            w.focus(&self.focus, cx);
        }
        cx.notify();
    }

    pub(super) fn pagination(&self, width: f32, p: Palette, cx: &Context<Self>) -> Div {
        let form = Form::new(p);
        let density = [Density::Full, Density::Compact, Density::Inline][self.inputs.density];
        let pages = self.pages().density(density, width - 40.);
        let heading = format!("Page {} of {}", pages.page(), pages.last());
        let switch = Tabs::labels(
            "pager-density",
            p,
            ["Full", "Compact", "Inline"]
                .into_iter()
                .enumerate()
                .map(|(i, s)| (s, i == self.inputs.density, i)),
            false,
            cx.listener(|s, &i, _, cx| {
                s.inputs.density = i;
                s.inputs.editor = None;
                cx.notify();
            }),
        );
        let mut samples = col().gap(px(7.));
        for band in 0..2 {
            let mut line = row().gap(px(7.));
            for index in 0..4 {
                let n = self.inputs.offset + band * 4 + index + 1;
                let mut item = row()
                    .flex_1()
                    .min_w_0()
                    .h(px(56.))
                    .gap(px(9.))
                    .justify_center();
                if n <= 997 {
                    item = item
                        .bg(p.shade(10))
                        .rounded(p.radius(6., 13.))
                        .child(icon(Icon::FileText, 20., graph::color(p, n)))
                        .child(text(format!("File {n:03}"), 13., p.ink).truncate());
                }
                line = line.child(item);
            }
            samples = samples.child(line);
        }
        form.card()
            .gap(px(19.))
            .child(
                row()
                    .child(form.section(heading))
                    .child(gap())
                    .child(switch),
            )
            .child(samples)
            .child(pages.build(
                &self.page,
                self.inputs.editor,
                &self.document.scroll,
                cx,
                cx.listener(Self::paginate),
            ))
    }

    pub(super) fn city_options(&self) -> Vec<usize> {
        CITIES
            .iter()
            .enumerate()
            .filter_map(|(i, (name, country))| {
                (!self.inputs.tags.contains(&i)
                    && (name.to_lowercase().contains(&self.tag_query)
                        || country.to_lowercase().contains(&self.tag_query)))
                .then_some(i)
            })
            .collect()
    }
    pub(super) fn suggest(
        &mut self,
        action: &SuggestionAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match *action {
            SuggestionAction::Dismiss => {
                self.inputs.tag_open = false;
            }
            SuggestionAction::Highlight(i) => {
                self.inputs.highlight = i;
                self.options.reveal(i);
            }
            SuggestionAction::Pick(i) => {
                let choices = self.city_options();
                let Some(&city) = choices.get(i) else {
                    return;
                };
                self.inputs.tags.push(city);
                self.inputs.highlight = 0;
                self.inputs.tag_open = false;
                self.tag_input.update(cx, |f, cx| f.set_value("", w, cx));
                self.options.reset();
                w.focus(&self.focus, cx);
            }
        }
        cx.notify();
    }
    pub(super) fn autocomplete(&self, p: Palette, w: &Window, cx: &Context<Self>) -> Div {
        let form = Form::new(p);
        let open = self.inputs.tag_open;
        let options = open.then(|| {
            let choices = self.city_options();
            let help = if choices.is_empty() {
                "No more matching cities"
            } else {
                "City or country · Enter to add"
            };
            Suggestions {
                items: choices
                    .into_iter()
                    .map(|i| Suggestion::new(CITIES[i].0, CITIES[i].1))
                    .collect(),
                selected: self.inputs.highlight,
                help: help.into(),
                close_label: "Dismiss suggestions",
                list_label: "Cities",
                pane: &self.options,
                top_inset: 68.,
                viewport_height: w.viewport_size().height.into(),
            }
        });
        let field = div()
            .w_full()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|s, _, _, cx| {
                    s.inputs.tag_open = true;
                    cx.notify();
                }),
            )
            .child(search_field(p, &self.tag_input));
        let list = self.autocomplete.build(
            "tag-search",
            field,
            options,
            cx,
            cx.listener(Self::suggest),
            cx.listener(|s, e, _, cx| s.options.wheel(e, cx)),
        );
        let tags = form.actions();
        #[cfg(feature = "capture")]
        let tags =
            tags.on_children_prepainted(|b, _, cx| glass::capture::record("city-chips", &b, cx));
        let mut tags = tags;
        for &city in &self.inputs.tags {
            let name = CITIES[city].0;
            let chip = form
                .chip(tap(("city", city)), name, true)
                .aria_label(format!("Remove {name}"))
                .child(icon(Icon::X, 13., p.muted))
                .on_click(cx.listener(move |s, _, _, cx| {
                    s.inputs.tags.retain(|&i| i != city);
                    s.inputs.highlight = 0;
                    cx.notify();
                }));
            tags = tags.child(chip);
        }
        let browse = form
            .tool("browse", Icon::Search, "Browse cities")
            .on_click(cx.listener(|s, _, w, cx| {
                s.tag_input.update(cx, |f, cx| f.focus(w, cx));
                s.inputs.tag_open = true;
                cx.notify();
            }));
        form.card()
            .gap(px(16.))
            .child(
                row()
                    .child(form.section("Destinations"))
                    .child(gap())
                    .child(probe("browse-cities", browse)),
            )
            .child(div().w_full().max_w(px(480.)).child(list))
            .child(form.hint(format!(
                "{} of {} selected",
                self.inputs.tags.len(),
                CITIES.len()
            )))
            .child(tags.min_h(px(34.)))
    }

    pub(super) fn submit(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let title = self.task.read(cx).value().trim().to_owned();
        self.inputs.problem = title.is_empty();
        if self.inputs.problem {
            self.inputs.submitted = None;
            self.task.update(cx, |f, cx| f.focus(w, cx));
        } else {
            let priority = PRIORITIES[self.inputs.priority];
            let reminder = if self.inputs.reminder {
                " · Reminder on"
            } else {
                ""
            };
            self.inputs.submitted = Some(format!("Saved   {title} · {priority}{reminder}"));
            w.focus(&self.focus, cx);
        }
        cx.notify();
    }
    pub(super) fn form(&self, width: f32, p: Palette, cx: &Context<Self>) -> Div {
        let form = Form::new(p);
        let task = Input::new(&self.task)
            .cleanable(true)
            .appearance(false)
            .h(px(34.))
            .px(px(11.))
            .rounded(p.radius(6., 17.))
            .bg(p.control())
            .text_size(px(13.));
        let picker = Picker::new(
            "priority",
            PRIORITIES[self.inputs.priority],
            PRIORITIES
                .into_iter()
                .enumerate()
                .map(|(i, name)| Choice::new(name, i == self.inputs.priority, i))
                .collect(),
            cx.listener(|s, &i, _, cx| {
                s.inputs.priority = i;
                s.inputs.submitted = None;
                cx.notify();
            }),
        )
        .style(glass::PickerStyle::Caption)
        .top_inset(68.)
        .track_scroll(&self.document.scroll)
        .probe("priority-button");
        let save = form
            .primary("save-task", "Save task")
            .on_click(cx.listener(|s, _, w, cx| s.submit(w, cx)));
        let switch = Switch::new(
            "reminder",
            "Reminder",
            self.inputs.reminder,
            cx.listener(|s, _, _, cx| {
                s.inputs.reminder = !s.inputs.reminder;
                s.inputs.submitted = None;
                cx.notify();
            }),
        );
        let status = if self.inputs.problem {
            form.callout("Enter a task name.", p.minus)
        } else if let Some(info) = &self.inputs.submitted {
            form.callout(info.clone(), p.plus).line_clamp(2)
        } else {
            form.hint("This example keeps the task in memory.")
                .py(px(9.))
        };
        form.card()
            .gap(px(18.))
            .child(form.section("New task"))
            .child(
                form.fields(width - 40., 230., 2)
                    .child(form.field("Task", probe("task-name", task)))
                    .child(form.field("Priority", row().child(picker))),
            )
            .child(
                row()
                    .child(switch)
                    .child(gap())
                    .child(probe("submit-task", save)),
            )
            .child(status)
    }
    pub(super) fn menu(&self, p: Palette, cx: &Context<Self>) -> Div {
        let form = Form::new(p);
        let menu = action_menu(
            "actions",
            "Add a stop",
            vec![
                Choice::heading("Coast"),
                Choice::command("Harbor", "Harbor").hint("Pier 4"),
                Choice::command("Dunes", "Dunes").hint("Lookout"),
                Choice::heading("Inland"),
                Choice::command("Grove", "Grove").hint("Footpath"),
                Choice::disabled("Bridge closed".to_owned()),
            ],
            cx.listener(|s, &stop: &&'static str, _, cx| {
                s.inputs.commands.push(stop);
                cx.notify();
            }),
        )
        .track_scroll(&self.document.scroll)
        .top_inset(68.)
        .probe("stops-button");
        let count = self.inputs.commands.len();
        let undo = if count == 0 {
            form.disabled("undo-stop", "Undo")
        } else {
            form.secondary("undo-stop", "Undo")
                .on_click(cx.listener(|s, _, _, cx| {
                    s.inputs.commands.pop();
                    cx.notify();
                }))
        };
        let mut path = form.stack();
        if count == 0 {
            path = path.child(
                form.hint("Choose Add a stop to start your route.")
                    .py(px(32.)),
            );
        }
        for (i, stop) in self
            .inputs
            .commands
            .iter()
            .enumerate()
            .skip(count.saturating_sub(5))
        {
            path = path.child(
                row()
                    .gap(px(10.))
                    .child(icon(Icon::Route, 16., p.blue))
                    .child(text(format!("{}    {stop}", i + 1), 13., p.ink)),
            );
        }
        form.card()
            .gap(px(18.))
            .child(
                row()
                    .gap(px(10.))
                    .child(form.section("Route planner"))
                    .child(gap())
                    .child(menu),
            )
            .child(path.min_h(px(106.)))
            .child(
                row()
                    .child(form.hint(format!("Stops added   {count}")))
                    .child(gap())
                    .child(probe("undo", undo)),
            )
    }
}
