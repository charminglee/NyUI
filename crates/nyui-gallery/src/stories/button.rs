use nyui::prelude::*;

use crate::app::Gallery;

impl Gallery {
    pub(crate) fn button(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let (c, m) = (theme.colors, theme.metrics);
        let sample = |id: &'static str| {
            Button::new(id).on_click(cx.listener(|this, _, _, cx| {
                this.clicks += 1;
                cx.notify();
            }))
        };
        let variants = super::row()
            .child(sample("primary").variant(ButtonVariant::Primary).label("主要操作"))
            .child(sample("secondary").variant(ButtonVariant::Secondary).label("次要操作"))
            .child(sample("ghost").variant(ButtonVariant::Ghost).label("轻量操作"))
            .child(sample("danger").variant(ButtonVariant::Danger).label("危险操作"))
            .child(
                div()
                    .rounded(m.radius.md)
                    .bg(c.inverse_surface)
                    .p(m.spacing.sm)
                    .child(sample("inverse").variant(ButtonVariant::Inverse).label("反色操作")),
            );
        let counter = super::row()
            .child(
                div()
                    .text_color(c.text_muted)
                    .child(format!("已点击 {} 次", self.clicks)),
            )
            .child(
                Button::new("reset-clicks")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Small)
                    .icon(IconName::RotateCcw)
                    .label("清零")
                    .disabled(self.clicks == 0)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.clicks = 0;
                        cx.notify();
                    })),
            );
        let sizes = super::row()
            .child(sample("compact").size(ButtonSize::Compact).label("紧凑"))
            .child(sample("small").size(ButtonSize::Small).label("小号"))
            .child(sample("medium").size(ButtonSize::Medium).label("标准"))
            .child(
                sample("with-icon")
                    .variant(ButtonVariant::Primary)
                    .icon(IconName::Plus)
                    .label("新建"),
            )
            .child(sample("icon-only").icon_only(IconName::Search, "搜索"));
        let states = super::row()
            .child(
                Button::new("bookmark")
                    .toggled(self.bookmarked)
                    .icon(
                        if self.bookmarked {
                            IconName::BookmarkCheck
                        } else {
                            IconName::Bookmark
                        },
                    )
                    .label(if self.bookmarked { "已收藏" } else { "收藏" })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.bookmarked = !this.bookmarked;
                        this.clicks += 1;
                        cx.notify();
                    })),
            )
            .child(sample("busy").variant(ButtonVariant::Primary).loading(true))
            .child(sample("busy-icon").icon_only(IconName::RefreshCw, "刷新").loading(true))
            .child(sample("disabled").disabled(true).label("禁用"));
        super::column()
            .child(super::section("五种按钮", &theme).child(variants).child(counter))
            .child(super::section("尺寸与图标", &theme).child(sizes))
            .child(super::section("切换、加载与禁用", &theme).child(states))
    }
}
