use nyui::prelude::*;

use crate::app::Gallery;

impl Gallery {
    pub(crate) fn split(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let (c, m) = (theme.colors, theme.metrics);
        let pane = |icon: IconName, label: &'static str, background, foreground| {
            div()
                .size_full()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(m.spacing.md)
                .overflow_hidden()
                .bg(background)
                .text_color(foreground)
                .text_size(theme.typography.label.size)
                .font_weight(theme.typography.label.weight)
                .child(IconSource::from(icon).render(px(22.0), foreground))
                .child(label)
        };
        let nested = SplitPane::vertical(
            "demo-stack",
            pane(IconName::FileText, "文档预览", c.highlight, c.on_highlight),
            pane(IconName::Terminal, "输出", c.inverse_surface, c.on_inverse),
        )
        .first_size(px(196.0))
        .reset_size(px(196.0))
        .minimums(px(84.0), px(84.0));
        let layout = SplitPane::horizontal(
            "demo-workspace",
            pane(IconName::Folder, "文件目录", c.surface_muted, c.text),
            nested,
        )
        .first_size(px(188.0))
        .reset_size(px(188.0))
        .minimums(px(112.0), px(220.0))
        .first_max(px(340.0));
        let edge = SplitPane::horizontal(
            "demo-edge",
            pane(IconName::PanelLeft, "侧边栏", c.inverse_surface, c.on_inverse),
            pane(IconName::LayoutGrid, "工作区", c.surface_muted, c.text),
        )
        .edge_divider()
        .first_size(px(188.0))
        .reset_size(px(188.0))
        .minimums(px(112.0), px(196.0));
        div()
            .flex()
            .flex_col()
            .gap(m.spacing.xl)
            .child(
                super::section("嵌套分栏", &theme)
                    .child(
                        div()
                            .text_color(c.text_muted)
                            .child("拖动分隔线调整宽度或高度，双击恢复初始尺寸。"),
                    )
                    .child(div().w_full().h(px(320.0)).flex_shrink_0().child(layout)),
            )
            .child(
                super::section("贴边分栏", &theme)
                    .child(
                        div()
                            .text_color(c.text_muted)
                            .child("将指针移到两块面板的交界处，拖动高亮的分隔线。"),
                    )
                    .child(div().w_full().h(px(140.0)).flex_shrink_0().child(edge)),
            )
    }
}
