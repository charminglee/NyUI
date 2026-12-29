use nyui::gpui::{AnyElement, Div};
use nyui::prelude::*;

use super::{column, row, section};
use crate::app::Gallery;

const MESSAGES: [(StatusTone, &str, &str); 4] = [
    (StatusTone::Info, "信息", "正在整理文件…"),
    (StatusTone::Success, "成功", "文件已保存"),
    (StatusTone::Warning, "警告", "文件名重复，请重新命名"),
    (StatusTone::Error, "错误", "保存失败，请检查目录权限"),
];

impl Gallery {
    pub(crate) fn feedback(&self, cx: &Context<Self>) -> Div {
        let theme = ThemeManager::current(cx);
        let dialogs = [(Surface::Panel, "标准弹窗"), (Surface::Inverse, "反色弹窗")].map(|(surface, label)| {
            Button::new(label)
                .label(label)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.dialog = Some(surface);
                    cx.notify();
                }))
        });
        let notifications = MESSAGES.into_iter().map(|(tone, label, _)| {
            Button::new(label)
                .label(label)
                .on_click(cx.listener(move |this, _, _, cx| {
                    let serial = this.toast.map_or(0, |(n, _)| n + 1);
                    this.toast = Some((serial, tone));
                    cx.notify();
                }))
        });
        let notices = MESSAGES.into_iter().map(|(tone, label, message)| {
            InlineNotice::new((gpui::ElementId::from("inline"), label), message)
                .tone(tone)
                .when(tone == StatusTone::Info, |notice| {
                    notice.activity_icon(IconName::LoaderCircle)
                })
        });
        column()
            .child(
                section("弹窗与通知", &theme)
                    .child(row().children(dialogs))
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

    pub(crate) fn overlays(&self, cx: &Context<Self>) -> Option<AnyElement> {
        if let Some(surface) = self.dialog {
            let view = cx.weak_entity();
            let close = Button::new("close-preview")
                .label("关闭")
                .variant(ButtonVariant::Primary)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.dialog = None;
                    cx.notify();
                }));
            return Some(
                Dialog::new("preview", "文件详情")
                    .surface(surface)
                    .subtitle("工作区 / NyUI")
                    .description("示例文件包含亮色和深色两套主题。")
                    .body("theme.rs")
                    .notice("按 Esc 也可以关闭窗口。")
                    .action(close)
                    .on_dismiss(move |_, cx| {
                        let _ = view.update(cx, |this, cx| {
                            this.dialog = None;
                            cx.notify();
                        });
                    })
                    .into_any_element(),
            );
        }
        let (serial, tone) = self.toast?;
        let message = MESSAGES.iter().find(|(t, _, _)| *t == tone)?.2;
        let view = cx.weak_entity();
        Some(
            div()
                .absolute()
                .bottom(px(24.))
                .right(px(24.))
                .child(
                    Toast::new(("preview-toast", serial), tone, message)
                        .action(
                            Button::new("details")
                                .label("详情")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Small),
                            cx.listener(|this, _, _, cx| {
                                this.toast = None;
                                this.dialog = Some(Surface::Panel);
                                cx.notify();
                            }),
                        )
                        .on_dismiss(move |_, cx| {
                            let _ = view.update(cx, |this, cx| {
                                if this.toast == Some((serial, tone)) {
                                    this.toast = None;
                                    cx.notify();
                                }
                            });
                        }),
                )
                .into_any_element(),
        )
    }
}
