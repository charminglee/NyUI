use crate::components::StatusTone;
use crate::gpui::base::{StyledExt as _, TestTextExt as _};
use crate::gpui::{
    App,
    ElementId,
    InteractiveElement as _,
    IntoElement,
    ParentElement as _,
    RenderOnce,
    Role,
    SharedString,
    StatefulInteractiveElement as _,
    StyleRefinement,
    Styled,
    TestSupportExt as _,
    Window,
    div,
};
use crate::theme::ThemeManager;

#[derive(IntoElement)]
pub struct StatusDot {
    id:    ElementId,
    label: SharedString,
    tone:  StatusTone,
    style: StyleRefinement,
}

impl StatusDot {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id:    id.into(),
            label: label.into(),
            tone:  StatusTone::Info,
            style: StyleRefinement::default(),
        }
    }

    pub fn tone(mut self, tone: StatusTone) -> Self {
        self.tone = tone;
        self
    }
}

impl Styled for StatusDot {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for StatusDot {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        div()
            .debug_selector(|| self.id.to_string())
            .id(self.id)
            .test_support()
            .role(Role::Image)
            .aria_label(self.label)
            .size(theme.metrics.spacing.md)
            .flex_shrink_0()
            .rounded_full()
            .bg(self.tone.color(&theme.colors))
            .refine_style(&self.style)
    }
}

#[derive(IntoElement)]
pub struct Badge {
    id:    Option<ElementId>,
    label: SharedString,
    tone:  Option<StatusTone>,
    style: StyleRefinement,
}

impl Badge {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            id:    None,
            label: label.into(),
            tone:  None,
            style: StyleRefinement::default(),
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn tone(mut self, tone: StatusTone) -> Self {
        self.tone = Some(tone);
        self
    }
}

impl Styled for Badge {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Badge {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let m = &theme.metrics;
        let (text, line) = match self.tone {
            Some(tone) => {
                let color = tone.color(&theme.colors);
                (color, color.opacity(0.45))
            },
            None => (theme.colors.text_muted, theme.colors.border),
        };
        let badge = div()
            .px(m.spacing.md)
            .py(m.spacing.xs * 0.5)
            .rounded(m.radius.sm)
            .border(m.border)
            .border_color(line)
            .text_size(theme.typography.hint.size)
            .text_color(text)
            .refine_style(&self.style)
            .child(self.label.clone().test_text(self.label));
        if let Some(id) = self.id {
            badge.debug_selector(|| id.to_string()).id(id).into_any_element()
        } else {
            badge.into_any_element()
        }
    }
}
