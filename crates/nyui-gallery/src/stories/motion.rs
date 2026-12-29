use nyui::gpui::relative;
use nyui::motion::{Spring, presence_pair, spring, transition};
use nyui::prelude::*;

use crate::app::Gallery;

impl Gallery {
    pub(crate) fn motion(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let (c, m, motion) = (theme.colors, theme.metrics, &theme.motion);
        let target = if self.active_motion { 1.0_f32 } else { 0.0 };
        let eased = transition("demo-eased", target, motion.theme.transition(), window, cx);
        let spring = spring(
            "demo-spring",
            target,
            Spring::new(motion.theme.duration).with_damping(0.6),
            window,
            cx,
        );
        let presence = presence_pair("demo-presence", self.active_motion, motion.dialog.clone(), window, cx);
        let track = |name: &'static str, progress: f32, color| {
            div()
                .flex()
                .items_center()
                .gap(m.spacing.lg)
                .child(div().w(px(80.0)).text_color(c.text_muted).child(name))
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .h(px(32.0))
                        .rounded_full()
                        .bg(c.surface_muted)
                        .child(
                            div()
                                .absolute()
                                .top(px(6.0))
                                .left(relative(0.12 + 0.76 * progress))
                                .ml(px(-10.0))
                                .size(px(20.0))
                                .rounded_full()
                                .bg(color),
                        ),
                )
        };
        let controls = div()
            .flex()
            .items_center()
            .gap(m.spacing.lg)
            .child(
                Button::new("demo-reverse")
                    .variant(ButtonVariant::Primary)
                    .icon(IconName::MoveHorizontal)
                    .label(
                        if self.active_motion {
                            "返回起点"
                        } else {
                            "移向终点"
                        },
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.active_motion = !this.active_motion;
                        cx.notify();
                    })),
            )
            .child(div().text_color(c.text_muted).child(
                if cx.reduce_motion() {
                    "已开启减少动画，所有示例直接切换到目标状态。"
                } else {
                    "在移动途中再次点击，观察两种轨迹如何转向。"
                },
            ));
        let message = div()
            .h(px(52.0))
            .w_full()
            .flex()
            .items_center()
            .rounded(m.radius.md)
            .bg(c.highlight)
            .text_color(c.on_highlight)
            .px(m.padding)
            .gap(m.spacing.md)
            .relative()
            .top(px(10.0) * (1.0 - presence.progress))
            .opacity(presence.progress)
            .child(IconSource::from(IconName::CircleCheck).render(m.icon_size, c.on_highlight))
            .child("已到达目标状态");
        div()
            .flex()
            .flex_col()
            .gap(m.spacing.xl)
            .child(
                super::section("缓动与弹簧", &theme)
                    .child(controls)
                    .child(track("缓动", eased, c.accent))
                    .child(track("弹簧", spring, c.success)),
            )
            .child(
                super::section("入场与退场", &theme)
                    .child(div().text_color(c.text_muted).child(format!(
                        "上方按钮同时控制提示条。入场 {} 毫秒，退场 {} 毫秒。",
                        motion.dialog.enter.duration.as_millis(),
                        motion.dialog.exit.duration.as_millis(),
                    )))
                    .child(div().h(px(62.0)).when(presence.should_render(), |el| el.child(message))),
            )
    }
}
