mod button;
mod feedback;
mod form;
mod foundation;
mod motion;
mod navigation;
mod select;
mod split;

use nyui::gpui::Div;
use nyui::prelude::*;
use nyui::theme::ResolvedTheme;

fn column() -> Div {
    div().w_full().flex().flex_col().gap(px(16.))
}

fn row() -> Div {
    div().flex().flex_wrap().items_center().gap(px(12.))
}

fn section(title: &'static str, theme: &ResolvedTheme) -> Div {
    let m = theme.metrics;
    column()
        .flex_shrink_0()
        .rounded(m.radius.lg)
        .bg(theme.colors.surface)
        .border(m.border)
        .border_color(theme.colors.rule)
        .p(px(20.))
        .child(div().font_weight(theme.typography.semibold).child(title))
}
