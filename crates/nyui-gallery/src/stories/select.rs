use std::cmp::Reverse;

use nyui::gpui::{MouseButton, MouseDownEvent, NavigationDirection};
use nyui::prelude::*;

use super::{column, row, section};
use crate::app::Gallery;

const ORDER: [&str; 3] = ["名称", "最近修改", "大小"];
const KINDS: [(&str, IconName); 3] = [
    ("文档", IconName::FileText),
    ("图片", IconName::Image),
    ("表格", IconName::FileSpreadsheet),
];

impl Gallery {
    pub(crate) fn select(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let c = theme.colors;
        let m = theme.metrics;
        let mut order = SelectMenu::single(
            "ordering",
            self.choice,
            cx.listener(|this, &next, _, cx| {
                this.choice = next;
                cx.notify();
            }),
        )
        .title("排序依据");
        for (index, icon) in [IconName::ArrowDownAZ, IconName::Clock, IconName::HardDrive]
            .into_iter()
            .enumerate()
        {
            order = order.option_with_icon(("sort", index), ORDER[index], index, icon);
        }
        let mut filter = SelectMenu::multiple(
            "kinds",
            self.options.clone(),
            cx.listener(|this, next: &[usize], _, cx| {
                this.options = next.to_vec();
                cx.notify();
            }),
        )
        .title("文件类型")
        .min_width(px(168.))
        .clearable();
        for (index, (label, icon)) in KINDS.into_iter().enumerate() {
            filter = filter.option_with_icon(("type", index), label, index, icon);
        }
        let summary = if self.options.is_empty() {
            "全部类型".to_owned()
        } else {
            self.options.iter().map(|&i| KINDS[i].0).collect::<Vec<_>>().join("、")
        };
        let controls = row()
            .child("排序依据")
            .child(Select::new(Button::new("sort-by").label(ORDER[self.choice]), "排序依据").menu(order))
            .child(div().ml(m.spacing.md).child("文件类型"))
            .child(
                Select::new(
                    Button::new("filter-by").icon(IconName::ListFilter).label(summary),
                    "文件类型",
                )
                .menu(filter),
            );

        let mut files = [
            ("01  项目笔记.txt", 0, "09:32", 16),
            ("02  海岸.jpg", 1, "14:08", 864),
            ("03  数据汇总.xlsx", 2, "16:20", 58),
            ("04  会议纪要.pdf", 0, "11:45", 152),
        ];
        match self.choice {
            1 => files.sort_by_key(|file| Reverse(file.2)),
            2 => files.sort_by_key(|file| Reverse(file.3)),
            _ => {},
        }
        let visible = files
            .into_iter()
            .filter(|(_, kind, _, _)| self.options.is_empty() || self.options.contains(kind));
        let preview = div()
            .flex()
            .flex_col()
            .gap(m.spacing.xs)
            .children(visible.map(|(name, kind, time, size)| {
                row()
                    .px(m.spacing.lg)
                    .py(m.spacing.md)
                    .rounded(m.radius.sm)
                    .bg(c.surface_muted)
                    .child(IconSource::from(KINDS[kind].1).render(m.icon_size, c.text_muted))
                    .child(div().flex_1().child(name))
                    .child(div().text_color(c.text_muted).child(time))
                    .child(
                        div()
                            .w(px(84.))
                            .text_right()
                            .text_color(c.text_muted)
                            .child(format!("{size} KB")),
                    )
            }));
        let triggers = row().children(
            [(true, "带阴影"), (false, "无阴影")]
                .into_iter()
                .map(|(shadow, label)| {
                    Button::new(("context-trigger", usize::from(shadow)))
                        .icon(IconName::SquareMenu)
                        .label(label)
                        .on_click(cx.listener(move |this, event: &gpui::ClickEvent, _, cx| {
                            this.menu = Some((event.position(), shadow));
                            cx.notify();
                        }))
                }),
        );
        let menu = self.menu.map(|(position, shadow)| {
            let actions = div()
                .flex()
                .flex_col()
                .px(m.spacing.xs)
                .gap(m.spacing.xxs)
                .on_mouse_down_out(cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    if !matches!(event.button, MouseButton::Navigate(_)) {
                        this.menu = None;
                        cx.notify();
                    }
                }))
                .child(on_mouse_navigation(cx.listener(|this, &direction, _, cx| {
                    if direction == NavigationDirection::Back {
                        this.menu = None;
                        cx.notify();
                    }
                })))
                .children(KINDS.into_iter().enumerate().map(|(index, (label, icon))| {
                    Button::new(("only", index))
                        .icon(icon)
                        .variant(ButtonVariant::Ghost)
                        .label(format!("只看{label}"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.options = vec![index];
                            this.menu = None;
                            cx.notify();
                        }))
                }))
                .child(popup_menu_separator(&c))
                .child(
                    Button::new("reset-filter")
                        .variant(ButtonVariant::Ghost)
                        .icon(IconName::RotateCcw)
                        .label("重置筛选")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.options.clear();
                            this.menu = None;
                            cx.notify();
                        })),
                );
            ContextMenu::new("quick-filter", position, px(160.), actions).shadow(shadow)
        });
        column()
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, _, cx| {
                if event.keystroke.key == "escape" && this.menu.take().is_some() {
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .child(section("单选与多选", &theme).child(controls).child(preview))
            .child(section("快捷筛选菜单", &theme).child(triggers))
            .children(menu)
    }
}
