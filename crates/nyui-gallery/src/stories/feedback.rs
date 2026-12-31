use nyui::gpui::Div;
use nyui::prelude::*;

use super::{column, row, section};
use crate::app::Gallery;

const MESSAGES: [(StatusTone, &str, &str); 4] = [
    (StatusTone::Info, "信息", "正在整理文件…"),
    (StatusTone::Success, "成功", "文件已保存"),
    (StatusTone::Warning, "警告", "文件名重复，请重新命名"),
    (StatusTone::Error, "错误", "保存失败，请检查目录权限"),
];

fn preview(surface: Surface, window: &mut Window, cx: &mut App) {
    open_dialog(window, cx, move |_, _| {
        Dialog::new("preview", "文件详情")
            .surface(surface)
            .subtitle("工作区 / NyUI")
            .description("示例文件包含亮色和深色两套主题。")
            .body("theme.rs")
            .notice("按 Esc 也可以关闭窗口。")
            .action(
                Button::new("close-preview")
                    .label("关闭")
                    .variant(ButtonVariant::Primary)
                    .on_click(|_, window, cx| close_dialog(window, cx)),
            )
    });
}

impl Gallery {
    pub(crate) fn workspace_sheet(&self, window: &Window, cx: &Context<Self>) -> Sheet {
        let tabs = Tabs::new("workspace-tabs", self.sheet_tab)
            .label("工作区设置")
            .option("标签", 0)
            .option("快捷键", 1)
            .on_change(cx.listener(|this, &tab, _, cx| {
                this.sheet_tab = tab;
                cx.notify();
            }));
        let sheet = Sheet::new("workspace-sheet", self.sheet_open)
            .title("工作区设置")
            .body(tabs)
            .on_close(cx.listener(|this, _, _, cx| {
                this.sheet_open = false;
                cx.notify();
            }));
        if self.sheet_tab == 0 {
            let color = rgb(self.label_color);
            sheet
                .body(
                    row()
                        .child(StatusDot::new("color-preview", "标签颜色").bg(color))
                        .child(Badge::new("工作区").border_color(color))
                        .child(format!("#{:06X}", self.label_color)),
                )
                .body(
                    ColorPicker::new("label-color", self.label_color)
                        .label("标签色")
                        .colors([0x087C68, 0x0284C7, 0x7C3AED, 0xCE3E35, 0xD97706])
                        .on_change(cx.listener(|this, &hex, _, cx| {
                            this.label_color = hex;
                            cx.notify();
                        })),
                )
        } else {
            let active = self.recorder.is_focused(window);
            let value = self.shortcut.clone().unwrap_or_else(|| "未设置".into());
            let record = KeyRecorder::new(
                "shortcut",
                &self.recorder,
                cx.listener(|this, event, window, cx| {
                    match event {
                        RecorderEvent::KeyDown(key) => {
                            this.shortcut = Some(key.display(cx.platform_info().os).to_string())
                        },
                        RecorderEvent::Stop => {},
                        _ => return,
                    }
                    window.blur(cx);
                    cx.notify();
                }),
            )
            .h(px(80.))
            .child(
                if active {
                    "按下组合键，Esc 取消".to_owned()
                } else {
                    value
                },
            );
            sheet
                .body(record)
                .body(
                    Button::new("record-key")
                        .label("录制快捷键")
                        .on_click(cx.listener(|this, _, window, cx| {
                            window.focus(&this.recorder, cx);
                            cx.notify();
                        })),
                )
        }
    }

    pub(crate) fn feedback(&self, cx: &Context<Self>) -> Div {
        let theme = ThemeManager::current(cx);
        let dialogs = [(Surface::Panel, "标准弹窗"), (Surface::Inverse, "反色弹窗")].map(|(surface, label)| {
            Button::new(label)
                .label(label)
                .on_click(move |_, window, cx| preview(surface, window, cx))
        });
        let notifications = MESSAGES.into_iter().map(|(tone, label, message)| {
            Button::new(label).label(label).on_click(move |_, window, cx| {
                show_toast(window, cx, move || {
                    Toast::new((gpui::ElementId::from("preview-toast"), label), tone, message).action(
                        Button::new((gpui::ElementId::from("details"), label))
                            .label("详情")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Small),
                        |_, window, cx| preview(Surface::Panel, window, cx),
                    )
                });
            })
        });
        let notices = MESSAGES.into_iter().map(|(tone, label, message)| {
            InlineNotice::new((gpui::ElementId::from("inline"), label), message)
                .tone(tone)
                .when(tone == StatusTone::Info, |notice| {
                    notice.activity_icon(IconName::LoaderCircle)
                })
        });
        let mut actions = row().children(dialogs);
        #[cfg(windows)]
        {
            let label = if self.lite_demo.is_some() {
                "结束轻量窗口演示"
            } else {
                "演示轻量窗口"
            };
            actions = actions.child(Button::new("lite-demo").label(label).on_click(cx.listener(
                |this, _, window, cx| {
                    if this.lite_demo.take().is_none() {
                        let mut tick = match crate::lite::start(ThemeManager::current(cx).to_tokens()) {
                            Ok(tick) => tick,
                            Err(error) => {
                                show_toast(window, cx, move || {
                                    Toast::new("lite-error", StatusTone::Error, error.to_string())
                                });
                                return;
                            },
                        };
                        this.lite_demo = Some(cx.spawn(async move |this, cx| {
                            loop {
                                cx.background_executor()
                                    .timer(std::time::Duration::from_millis(16))
                                    .await;
                                match tick() {
                                    Ok(true) => continue,
                                    Ok(false) => break,
                                    Err(err) => {
                                        eprintln!("轻量窗口演示失败 {err}");
                                        break;
                                    },
                                }
                            }
                            let _ = this.update(cx, |this, cx| {
                                this.lite_demo = None;
                                cx.notify();
                            });
                        }));
                    }
                    cx.notify();
                },
            )));
        }
        column()
            .child(
                section("弹窗与通知", &theme)
                    .child(
                        actions.child(Button::new("open-workspace").label("工作区抽屉").on_click(cx.listener(
                            |this, _, _, cx| {
                                this.sheet_open = true;
                                cx.notify();
                            },
                        ))),
                    )
                    .child(row().children(notifications)),
            )
            .child(section("行内提示", &theme).children(notices))
            .child(
                section("进度条", &theme)
                    .child(
                        row()
                            .child(
                                Button::new("advance")
                                    .size(ButtonSize::Small)
                                    .label(if self.progress == 10 { "重置" } else { "推进 10%" })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.progress = (this.progress + 1) % 11;
                                        cx.notify();
                                    })),
                            )
                            .child(format!("当前进度 {}%", self.progress * 10)),
                    )
                    .child(
                        ProgressBar::new("progress", "保存进度")
                            .value(self.progress as f32 / 10.)
                            .height(px(6.)),
                    )
                    .child("静态电量 72%")
                    .child(
                        ProgressBar::new("battery", "剩余电量")
                            .animated(false)
                            .value(0.72)
                            .tone(ProgressTone::Success),
                    )
                    .child("等待响应")
                    .child(ProgressBar::new("pending", "等待响应")),
            )
    }
}
