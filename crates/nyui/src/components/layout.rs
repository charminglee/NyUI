use crate::gpui::base::{StyledExt as _, TestTextExt as _};
use crate::gpui::prelude::FluentBuilder as _;
use crate::gpui::{
    AnyElement,
    App,
    IntoElement,
    ParentElement,
    RenderOnce,
    SharedString,
    StyleRefinement,
    Styled,
    Window,
    div,
};
use crate::theme::ThemeManager;

#[derive(Default, IntoElement)]
pub struct Card {
    style:    StyleRefinement,
    children: Vec<AnyElement>,
}

impl Card {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Styled for Card {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl crate::gpui::raw::ParentElement for Card {
    fn extend(&mut self, elements: impl IntoIterator<Item=AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Card {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let m = &theme.metrics;
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .flex_shrink_0()
            .bg(theme.colors.surface)
            .border(m.border)
            .border_color(theme.colors.rule)
            .rounded(m.radius.lg)
            .p(m.padding)
            .gap(m.spacing.lg)
            .refine_style(&self.style)
            .children(self.children)
    }
}

#[derive(IntoElement)]
pub struct Section {
    title:  SharedString,
    action: Option<AnyElement>,
    card:   Card,
}

impl Section {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title:  title.into(),
            action: None,
            card:   Card::new(),
        }
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
}

impl Styled for Section {
    fn style(&mut self) -> &mut StyleRefinement {
        self.card.style()
    }
}

impl crate::gpui::raw::ParentElement for Section {
    fn extend(&mut self, elements: impl IntoIterator<Item=AnyElement>) {
        crate::gpui::raw::ParentElement::extend(&mut self.card, elements);
    }
}

impl RenderOnce for Section {
    fn render(mut self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let ty = theme.typography.label;
        let header = div()
            .flex()
            .items_center()
            .gap(theme.metrics.spacing.md)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(ty.size)
                    .line_height(ty.line_height)
                    .font_weight(theme.typography.semibold)
                    .text_color(theme.colors.text)
                    .child(self.title.clone().test_text(self.title)),
            )
            .children(self.action);
        self.card.children.insert(0, header.into_any_element());
        self.card
    }
}

#[derive(Default, IntoElement)]
pub struct Divider;

impl Divider {
    pub fn new() -> Self {
        Self
    }
}

impl RenderOnce for Divider {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        div()
            .w_full()
            .flex_shrink_0()
            .h(theme.metrics.border)
            .bg(theme.colors.rule)
    }
}

#[derive(IntoElement)]
pub struct SettingRow {
    label:       SharedString,
    description: Option<SharedString>,
    control:     AnyElement,
    style:       StyleRefinement,
}

impl SettingRow {
    pub fn new(label: impl Into<SharedString>, control: impl IntoElement) -> Self {
        Self {
            label:       label.into(),
            description: None,
            control:     control.into_any_element(),
            style:       StyleRefinement::default(),
        }
    }

    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }
}

impl Styled for SettingRow {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for SettingRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let ty = &theme.typography;
        let spacing = theme.metrics.spacing;
        div()
            .flex()
            .items_center()
            .gap(spacing.lg)
            .min_w_0()
            .refine_style(&self.style)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap(spacing.xs)
                    .text_size(ty.label.size)
                    .line_height(ty.label.line_height)
                    .text_color(theme.colors.text)
                    .child(self.label.clone().test_text(self.label))
                    .when_some(self.description, |el, text| {
                        el.child(
                            div()
                                .text_size(ty.caption.size)
                                .line_height(ty.caption.line_height)
                                .text_color(theme.colors.text_muted)
                                .child(text.clone().test_text(text)),
                        )
                    }),
            )
            .child(self.control)
    }
}

#[derive(IntoElement)]
pub struct EmptyState {
    title:       SharedString,
    description: Option<SharedString>,
    image:       Option<AnyElement>,
    action:      Option<AnyElement>,
}

impl EmptyState {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title:       title.into(),
            description: None,
            image:       None,
            action:      None,
        }
    }

    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn image(mut self, image: impl IntoElement) -> Self {
        self.image = Some(image.into_any_element());
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
}

impl RenderOnce for EmptyState {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let ty = &theme.typography;
        div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(theme.metrics.spacing.md)
            .p(theme.metrics.spacing.xxl)
            .text_center()
            .children(self.image)
            .child(
                div()
                    .text_size(ty.subtitle.size)
                    .line_height(ty.subtitle.line_height)
                    .font_weight(ty.subtitle.weight)
                    .text_color(theme.colors.text)
                    .child(self.title.clone().test_text(self.title)),
            )
            .when_some(self.description, |el, text| {
                el.child(
                    div()
                        .text_size(ty.body.size)
                        .line_height(ty.body.line_height)
                        .text_color(theme.colors.text_muted)
                        .child(text.clone().test_text(text)),
                )
            })
            .children(self.action)
    }
}
