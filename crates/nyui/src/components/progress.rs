use std::time::Duration;

use crate::gpui::base::Progress;
use crate::gpui::{
    App,
    Bounds,
    ElementId,
    Hsla,
    InteractiveElement as _,
    IntoElement,
    ParentElement as _,
    Pixels,
    RenderOnce,
    SharedString,
    Styled as _,
    Window,
    canvas,
    fill,
    point,
    px,
    size,
};
use crate::i18n::strings;
use crate::motion::{Transition, transition};
use crate::theme::ThemeManager;

#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum ProgressTone {
    #[default]
    Accent,
    OnAccent,
    Success,
    Warning,
    Danger,
    Custom(Hsla),
}

#[derive(IntoElement)]
pub struct ProgressBar {
    id:       ElementId,
    label:    SharedString,
    value:    Option<f32>,
    animated: bool,
    height:   Pixels,
    tone:     ProgressTone,
}

impl ProgressBar {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id:       id.into(),
            label:    label.into(),
            value:    None,
            animated: true,
            height:   px(6.0),
            tone:     ProgressTone::Accent,
        }
    }

    /// 进度为 0～1 的比例，省略时显示不定进度。
    pub fn value(mut self, value: f32) -> Self {
        self.value = Some(if value.is_finite() { value.clamp(0.0, 1.0) } else { 0.0 });
        self
    }

    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }

    pub fn height(mut self, height: Pixels) -> Self {
        self.height = height.max(px(0.0));
        self
    }

    pub fn tone(mut self, tone: ProgressTone) -> Self {
        self.tone = tone;
        self
    }
}

impl RenderOnce for ProgressBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let c = theme.colors;
        let color = match self.tone {
            ProgressTone::Accent => c.accent,
            ProgressTone::OnAccent => c.on_accent,
            ProgressTone::Success => c.success,
            ProgressTone::Warning => c.warning,
            ProgressTone::Danger => c.danger,
            ProgressTone::Custom(color) => color,
        };
        let track = if self.tone == ProgressTone::OnAccent {
            color.opacity(0.26)
        } else {
            c.rule
        };
        let value = self.value.map(|target| {
            let policy = if self.animated {
                theme.motion.progress.transition()
            } else {
                Transition::new(Duration::ZERO)
            };
            transition((self.id.clone(), "value"), target, policy, window, cx)
        });
        let radius = self.height * 0.5;
        let sweep = theme.motion.sweep;
        Progress::new(self.id.clone())
            .debug_selector(|| self.id.to_string())
            .accessibility_label((strings(cx).progress_aria)(&self.label, self.value))
            .value(self.value.unwrap_or_default() * 100.0)
            .indeterminate(self.value.is_none())
            .w_full()
            .h(self.height)
            .flex_shrink_0()
            .rounded(radius)
            .bg(track)
            .overflow_hidden()
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, cx| {
                        if !bounds.intersects(&window.content_mask().bounds) {
                            return;
                        }
                        let (left, right) = match value {
                            Some(value) => (0.0, value.clamp(0.0, 1.0)),
                            None if cx.reduce_motion() || !self.animated || !window.is_visible() => (0.36, 0.64),
                            None => {
                                window.request_animation_frame();
                                let phase = ThemeManager::cycle_phase(cx.background_executor().now(), sweep, cx);
                                let end = 1.28 * phase;
                                ((end - 0.28).max(0.0), end.min(1.0))
                            },
                        };
                        if right > left {
                            let origin = point(bounds.left() + bounds.size.width * left, bounds.top());
                            let extent = size(bounds.size.width * (right - left), bounds.size.height);
                            window.paint_quad(
                                fill(Bounds::new(origin, extent), color).corner_radii(radius.min(extent.width * 0.5)),
                            );
                        }
                    },
                )
                .size_full(),
            )
    }
}
