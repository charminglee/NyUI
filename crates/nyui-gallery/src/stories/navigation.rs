use nyui::prelude::*;

use crate::app::Gallery;

impl Gallery {
    pub(crate) fn navigation(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let (c, m) = (theme.colors, theme.metrics);
        let mut panels = div().flex().gap(m.spacing.xl);
        for (id, title, surface, background, text) in [
            ("plain", "标准表面", Surface::Panel, c.surface, c.text_muted),
            (
                "inverse",
                "反色表面",
                Surface::Inverse,
                c.inverse_surface,
                c.on_inverse_muted,
            ),
        ] {
            let rows = [
                (IconName::Clock, "最近打开", 12),
                (IconName::Star, "星标文件", 4),
                (IconName::Archive, "已归档", 28),
            ];
            let nav = NavList::new(id)
                .active_key(Some(format!("{id}-{}", self.nav).into()))
                .items(rows.into_iter().enumerate().map(|(index, (icon, label, count))| {
                    NavigationItem::new(format!("{id}-{index}"), label)
                        .surface(surface)
                        .icon(icon)
                        .count(count)
                        .on_select(cx.listener(move |this, _, _, cx| {
                            this.nav = index;
                            this.ripple = None;
                            cx.notify();
                        }))
                }));
            panels = panels.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(m.spacing.md)
                    .p(m.spacing.lg)
                    .rounded(m.radius.lg)
                    .border(m.border)
                    .border_color(
                        if surface == Surface::Panel {
                            c.rule
                        } else {
                            c.inverse_border
                        },
                    )
                    .bg(background)
                    .child(
                        div()
                            .px(m.padding)
                            .text_color(text)
                            .text_size(theme.typography.caption.size)
                            .child(title),
                    )
                    .child(nav),
            );
        }
        let effects = [
            ("纯色", HighlightPaint::Static(c.accent)),
            ("渐变", HighlightPaint::Gradient(c.success, theme.syntax.property)),
            (
                "循环",
                HighlightPaint::Cycle([c.accent, c.warning, c.success, theme.syntax.function]),
            ),
        ];
        let mut samples = div().flex().gap(m.spacing.lg);
        for (index, (label, paint)) in effects.into_iter().enumerate() {
            let effect = HighlightEffect::new(paint)
                .radius(m.radius.md)
                .border_width(px(2.0))
                .ripple(self.ripple.filter(|_| self.nav == index));
            let item = NavigationItem::new(format!("effect-{index}"), label)
                .number(index + 1)
                .background_layer(effect)
                .on_select(cx.listener(move |this, event, _, cx| {
                    this.nav = index;
                    this.ripple = Some(Ripple::from_click(event, cx));
                    cx.notify();
                }));
            samples = samples.child(div().flex_1().min_w_0().child(item));
        }
        div()
            .flex()
            .flex_col()
            .gap(m.spacing.xl)
            .child(super::section("同步导航", &theme).child(panels))
            .child(
                super::section("高亮与波纹", &theme)
                    .child(
                        div()
                            .text_color(c.text_muted)
                            .child("点击下方任意一项，在点击位置展开波纹，并切换到对应的导航行。"),
                    )
                    .child(samples),
            )
    }
}
