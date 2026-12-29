use nyui::gpui::Div;
use nyui::prelude::*;

use super::column;
use crate::app::Gallery;

impl Gallery {
    pub(crate) fn settings(&self, cx: &Context<Self>) -> Div {
        let modes = Segmented::new("response", self.mode)
            .label("响应模式")
            .options([("标准", 0), ("精细", 1), ("快速", 2)])
            .on_change(cx.listener(|this, &mode, _, cx| {
                this.mode = mode;
                cx.notify();
            }));
        let reset = Button::new("reset")
            .label("重置")
            .size(ButtonSize::Small)
            .on_click(cx.listener(|_, _, window, cx| {
                let apply = cx.listener(|this, _, window, cx| {
                    this.mode = 0;
                    this.volume.update(cx, |s, cx| s.set_value(65., window, cx));
                    this.scale.update(cx, |s, cx| s.set_value(800., window, cx));
                    cx.notify();
                });
                confirm(
                    "reset-settings",
                    "重置设置",
                    "将响应模式、音量和灵敏度恢复为默认值？",
                    window,
                    cx,
                    apply,
                );
            }));
        column()
            .child(
                Section::new("控制偏好")
                    .action(reset)
                    .child(SettingRow::new("响应模式", modes).description("选择一个预设"))
                    .child(Divider::new())
                    .child(FormField::new("音量", Slider::new(&self.volume, "音量")))
                    .child(Divider::new())
                    .child(FormField::new(
                        "灵敏度 · 对数刻度",
                        NumberSlider::new(&self.scale, "灵敏度").suffix("DPI"),
                    )),
            )
            .child(Card::new().child(EmptyState::new("暂无自定义预设").description("新建的预设将显示在这里。")))
    }
}
