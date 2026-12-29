use crate::components::{IconSource, StatusTone};
use crate::gpui::base::TestTextExt as _;
use crate::gpui::prelude::FluentBuilder as _;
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
    Styled as _,
    TestSupportExt as _,
    Window,
    div,
};
use crate::motion::mix_color;
use crate::theme::ThemeManager;

#[derive(IntoElement)]
pub struct InlineNotice {
    id:       ElementId,
    message:  SharedString,
    tone:     StatusTone,
    activity: Option<IconSource>,
}

impl InlineNotice {
    pub fn new(id: impl Into<ElementId>, message: impl Into<SharedString>) -> Self {
        Self {
            id:       id.into(),
            message:  message.into(),
            tone:     StatusTone::Info,
            activity: None,
        }
    }

    pub fn tone(mut self, tone: StatusTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn activity_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.activity = Some(icon.into());
        self
    }
}

impl RenderOnce for InlineNotice {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let m = &theme.metrics;
        let c = &theme.colors;
        let accent = self.tone.color(c);
        let bg = match self.tone {
            StatusTone::Info => c.highlight,
            _ => mix_color(c.surface, accent, 0.12),
        };
        let caption = theme.typography.caption;
        div()
            .debug_selector(|| self.id.to_string())
            .id(self.id.clone())
            .test_support()
            .role(Role::Status)
            .aria_label(self.message.clone())
            .flex()
            .items_center()
            .gap(m.spacing.md)
            .w_full()
            .min_w_0()
            .flex_shrink_0()
            .overflow_hidden()
            .px(m.padding)
            .py(m.spacing.md)
            .rounded(m.radius.md)
            .bg(bg)
            .border(m.border)
            .border_color(mix_color(bg, accent, 0.24))
            .text_color(c.text)
            .text_size(caption.size)
            .line_height(caption.line_height)
            .font_weight(caption.weight)
            .when_some(self.activity, |row, icon| {
                let image = if !cx.reduce_motion() && window.is_visible() {
                    icon.render_spinning(m.icon_size, accent, theme.motion.spin)
                } else {
                    icon.render(m.icon_size, accent)
                };
                row.child(
                    div()
                        .debug_selector(|| format!("{}-activity", self.id))
                        .size(m.icon_size)
                        .flex_shrink_0()
                        .child(image),
                )
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(self.message.clone().test_text(self.message)),
            )
    }
}
