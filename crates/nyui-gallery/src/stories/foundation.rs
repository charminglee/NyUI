use nyui::gpui::{Div, Hsla, Rgba};
use nyui::prelude::*;

use super::{column, row, section};
use crate::app::{Gallery, Look};

fn hex(color: Hsla) -> String {
    let c = Rgba::from(color);
    let [r, g, b] = [c.r, c.g, c.b].map(|v| (v * 255.).round() as u8);
    format!("#{r:02X}{g:02X}{b:02X}")
}

impl Gallery {
    pub(crate) fn foundation(&self, cx: &Context<Self>) -> Div {
        let theme = ThemeManager::current(cx);
        let (c, m, ty) = (theme.colors, theme.metrics, &theme.typography);
        let previews = [false, true].map(|dark| {
            let look = Look { dark, ..self.look };
            let swatch = ThemeManager::registry(cx).get(&look.id()).unwrap().colors;
            let (title, icon) = if dark {
                ("深色", IconName::Moon)
            } else {
                ("亮色", IconName::Sun)
            };
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .gap(px(14.))
                .p(px(20.))
                .rounded(m.radius.lg)
                .border_1()
                .border_color(swatch.rule)
                .bg(swatch.surface)
                .text_color(swatch.text)
                .child(
                    row()
                        .child(IconSource::from(icon).render(px(18.), swatch.text))
                        .child(div().font_weight(ty.semibold).child(title))
                        .child(div().flex_1())
                        .child(
                            div()
                                .font_family(ty.mono_family.clone())
                                .text_color(swatch.text_muted)
                                .child(hex(swatch.accent)),
                        ),
                )
                .child(
                    div().flex().h(px(68.)).rounded(m.radius.md).overflow_hidden().children(
                        [
                            (swatch.accent, swatch.on_accent, "主色"),
                            (swatch.highlight, swatch.on_highlight, "高亮"),
                            (swatch.inverse_surface, swatch.on_inverse, "反色"),
                        ]
                        .map(|(bg, fg, label)| {
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .items_center()
                                .justify_center()
                                .gap(px(4.))
                                .bg(bg)
                                .text_color(fg)
                                .child(
                                    div()
                                        .text_size(ty.heading.size)
                                        .line_height(ty.heading.line_height)
                                        .font_weight(ty.semibold)
                                        .child("Aa"),
                                )
                                .child(div().text_size(ty.caption.size).child(label))
                        }),
                    ),
                )
        });
        let semantic = [
            ("画布", c.canvas),
            ("表面", c.surface),
            ("边框", c.border),
            ("正文", c.text),
            ("成功", c.success),
            ("警告", c.warning),
            ("危险", c.danger),
        ]
        .map(|(label, color)| {
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(
                    div()
                        .h(px(40.))
                        .rounded(m.radius.sm)
                        .bg(color)
                        .border_1()
                        .border_color(c.text.opacity(0.08)),
                )
                .child(div().mt(px(4.)).text_size(ty.label.size).child(label))
                .child(
                    div()
                        .text_size(ty.caption.size)
                        .font_family(ty.mono_family.clone())
                        .text_color(c.text_muted)
                        .child(hex(color)),
                )
        });
        let styles = [
            ("标题", ty.heading),
            ("小标题", ty.subtitle),
            ("正文", ty.body),
            ("标签", ty.label),
            ("说明", ty.caption),
            ("提示", ty.hint),
            ("Mono", ty.mono),
        ];
        let scale = div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .children(styles.into_iter().map(|(name, style)| {
                row()
                    .child(div().w(px(68.)).text_color(c.text_muted).child(name))
                    .child(
                        div()
                            .flex_1()
                            .text_size(style.size)
                            .line_height(style.line_height)
                            .font_weight(style.weight)
                            .when(name == "Mono", |el| el.font_family(ty.mono_family.clone()))
                            .child(
                                if name == "Mono" {
                                    "NyUI::init()"
                                } else {
                                    "字阶 Aa 123"
                                },
                            ),
                    )
                    .child(
                        div()
                            .font_family(ty.mono_family.clone())
                            .text_size(ty.caption.size)
                            .text_color(c.text_muted)
                            .child(format!("{} / {}", style.size.as_f32(), style.line_height.as_f32())),
                    )
            }));
        let r = m.radius;
        let radii = [
            ("none", r.none),
            ("sm", r.sm),
            ("md", r.md),
            ("lg", r.lg),
            ("xl", r.xl),
            ("full", r.full),
        ];
        let corners = div()
            .flex()
            .flex_wrap()
            .gap(px(12.))
            .children(radii.map(|(name, radius)| {
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(6.))
                    .w(px(84.))
                    .child(
                        div()
                            .w_full()
                            .h(px(55.))
                            .rounded(radius)
                            .bg(c.highlight)
                            .border_1()
                            .border_color(c.accent),
                    )
                    .child(
                        div()
                            .font_family(ty.mono_family.clone())
                            .text_size(ty.caption.size)
                            .child(
                                if name == "full" {
                                    name.to_owned()
                                } else {
                                    format!("{name} · {}", radius.as_f32())
                                },
                            ),
                    )
            }));
        column()
            .child(div().flex().gap(px(16.)).children(previews))
            .child(section("语义色", &theme).child(div().flex().gap(px(12.)).children(semantic)))
            .child(
                div()
                    .flex()
                    .gap(px(16.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(section("字阶与行高", &theme).child(scale)),
                    )
                    .child(div().flex_1().min_w_0().child(section("圆角", &theme).child(corners))),
            )
    }
}
