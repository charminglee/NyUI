mod button;
mod feedback;
mod form;
mod foundation;
mod motion;
mod navigation;
mod select;
mod settings;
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

fn section(title: &'static str, theme: &ResolvedTheme) -> Section {
    Section::new(title)
        .p(theme.metrics.padding + theme.metrics.spacing.sm)
        .gap(theme.metrics.spacing.xl)
}
