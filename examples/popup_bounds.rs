//! Hidden Windows regression for menus clamped to the trailing edge.
//! Run with --features capture. No server or files are required.
use anyhow::{Result, ensure};
use gpui_liquid_glass::{
    Choice, Mode, Motion, Settings, Surface, WindowConfig, action_menu, appearance,
    capture::{self, Preview},
    gpui::{prelude::*, *},
};
use std::time::{Duration, Instant};

// Exercise different widths and phases of the layout grid.
const COMMANDS: [&str; 8] = [
    "另存一份结果副本",
    "复制本次运行的链接",
    "复制当前研究样本链接",
    "复制样本链接（仅自己）",
    "在新窗口中查看当前记录",
    "将所选记录添加到现有收藏",
    "将所选记录添加到新的收藏夹",
    "将当前页面另存为一份本地副本",
];

#[derive(Default)]
struct Panel {
    case: usize,
    chosen: Vec<usize>,
}

impl Render for Panel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(
            div()
                .absolute()
                .top(px(124. + self.case as f32 * 0.5))
                .right(px(24. + self.case as f32 * 1.25))
                .child(action_menu(
                    "actions",
                    "更多",
                    vec![
                        Choice::command(COMMANDS[self.case], 0),
                        Choice::command("导出", 1),
                        Choice::command("复制标题", 2),
                    ],
                    cx.listener(|panel, &i: &usize, _, _| panel.chosen.push(i)),
                )),
        )
    }
}

fn main() {
    capture::run_with_config(
        Settings {
            mode: Mode::Dark,
            surface: Surface::Glass,
            motion: Motion::Full,
        },
        WindowConfig {
            initial_size: (930., 650.),
            min_size: (480., 400.),
            custom_titlebar: false,
        },
        |_, _| Panel::default(),
        async move |window, view, cx| {
            let start = Instant::now();
            for (pass, surface) in [Surface::Glass, Surface::Solid].into_iter().enumerate() {
                for case in 0..COMMANDS.len() {
                    let base =
                        start + Duration::from_secs((pass * COMMANDS.len() + case) as u64 * 3);
                    capture::set_frame_time(Some(base));
                    cx.update(|cx| {
                        window.update(cx, |_, w, cx| -> Result<()> {
                            appearance::set_material(surface, w, cx);
                            view.update(cx, |panel, cx| {
                                panel.case = case;
                                panel.chosen.clear();
                                cx.notify();
                            });
                            let draw = |ms, w: &mut Window, cx: &mut App| {
                                capture::set_frame_time(Some(base + Duration::from_millis(ms)));
                                w.refresh();
                                w.draw(cx).clear(cx);
                            };
                            draw(0, w, cx);
                            draw(1, w, cx);
                            let trigger = capture::check_target("actions", 0, (15., 15.), w, cx)?;
                            capture::click("actions", 0, w, cx)?;
                            for step in 1..=36 {
                                draw(step * 20, w, cx);
                            }
                            let scale = w.scale_factor();
                            let menu = cx.global::<Preview>().rects["sheet-menu"][0];
                            let gap = f32::from(w.viewport_size().width - menu.right()) * scale;
                            let expected = f32::from(w.pixel_snap(px(8.))) * scale;
                            println!("{scale} {surface:?} case={case} gap={gap:.4} {menu:?}");
                            ensure!(
                                (gap - expected).abs() < 0.01,
                                "edge moved by {:.3} device px",
                                gap - expected
                            );
                            ensure!(trigger == cx.global::<Preview>().rects["actions"][0]);
                            let i = case % 3;
                            capture::click("sheet-options", i, w, cx)?;
                            ensure!(view.read(cx).chosen == [i], "wrong command or duplicate");
                            for step in 1..=12 {
                                draw(720 + step * 80, w, cx);
                            }
                            Ok(())
                        })
                    })??;
                }
            }
            capture::set_frame_time(None);
            Ok(())
        },
    );
}
