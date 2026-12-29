use super::{IconSource, Surface};
use crate::gpui::assets::IconName;
pub use crate::gpui::base::CheckboxState;
use crate::gpui::base::{Checkbox, CheckboxIndicator, Switch, SwitchThumb, SwitchTrack, TestTextExt as _};
use crate::gpui::prelude::FluentBuilder as _;
use crate::gpui::{
    App,
    ElementId,
    IntoElement,
    ParentElement,
    RenderOnce,
    SharedString,
    StatefulInteractiveElement,
    Styled,
    Window,
};
use crate::motion::{mix_color, transition};
use crate::theme::{ResolvedTheme, ThemeManager};

#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToggleKind {
    Switch,
    Checkbox,
}

type OnChange = Box<dyn Fn(&bool, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Toggle {
    id:           ElementId,
    kind:         ToggleKind,
    label:        SharedString,
    state:        CheckboxState,
    inline_label: bool,
    disabled:     bool,
    surface:      Surface,
    row_reveal:   Option<f32>,
    on_change:    Option<OnChange>,
}

impl Toggle {
    pub fn new(id: impl Into<ElementId>, kind: ToggleKind, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            kind,
            label: label.into(),
            state: CheckboxState::Unchecked,
            inline_label: false,
            disabled: false,
            surface: Surface::Panel,
            row_reveal: None,
            on_change: None,
        }
    }

    pub fn switch(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self::new(id, ToggleKind::Switch, label)
    }

    pub fn checkbox(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self::new(id, ToggleKind::Checkbox, label)
    }

    pub fn checked(self, value: bool) -> Self {
        self.state(
            if value {
                CheckboxState::Checked
            } else {
                CheckboxState::Unchecked
            },
        )
    }

    pub fn state(mut self, state: CheckboxState) -> Self {
        self.state = state;
        self
    }

    pub fn inline_label(mut self, inline: bool) -> Self {
        self.inline_label = inline;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn surface(mut self, surface: Surface) -> Self {
        self.surface = surface;
        self
    }

    pub fn row_reveal(mut self, opacity: f32) -> Self {
        self.row_reveal = Some(opacity.clamp(0., 1.));
        self
    }

    pub fn on_change(mut self, callback: impl Fn(&bool, &mut Window, &mut App)+'static) -> Self {
        self.on_change = Some(Box::new(callback));
        self
    }

    fn frame<T: StatefulInteractiveElement+ParentElement+Styled+IntoElement>(
        &self,
        control: T,
        theme: &ResolvedTheme,
    ) -> T {
        let c = theme.colors;
        let m = &theme.metrics;
        let inverse = self.surface == Surface::Inverse;
        let opacity = if inverse {
            theme.elevation.inverse_disabled_opacity
        } else {
            theme.elevation.disabled_opacity
        };
        let label = theme.typography.label;
        control
            .debug_selector(|| self.id.to_string())
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .gap(m.spacing.md)
            .rounded(m.radius.sm)
            .when_some(self.row_reveal, |el, alpha| {
                let hit = m.check_size + m.spacing.sm;
                el.opacity(alpha).min_h(hit).min_w(hit)
            })
            .when(self.disabled, |el| el.opacity(opacity))
            .when(!self.disabled, |el| {
                el.cursor_pointer()
                    .focus_visible(|s| {
                        s.opacity(1.)
                            .shadow(m.focus_ring(if inverse { c.on_inverse } else { c.focus }))
                    })
                    .hover(|s| s.opacity(0.85))
                    .active(|s| s.opacity(0.7))
            })
            .when(self.inline_label, |el| {
                el.text_color(if inverse { c.on_inverse } else { c.text })
                    .font_family(theme.typography.family.clone())
                    .text_size(label.size)
                    .line_height(label.line_height)
                    .font_weight(label.weight)
                    .child(self.label.clone().test_text(self.label.clone()))
            })
    }
}

impl RenderOnce for Toggle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let c = theme.colors;
        let m = &theme.metrics;
        let inverse = self.surface == Surface::Inverse;
        let checked = self.state == CheckboxState::Checked;
        let switch = self.kind == ToggleKind::Switch;
        let filled = checked || (!switch && self.state == CheckboxState::Indeterminate);
        let motion = if switch {
            &theme.motion.slide
        } else {
            &theme.motion.fast
        };
        let t = transition(
            (self.id.clone(), "checked"),
            f32::from(filled),
            motion.transition(),
            window,
            cx,
        );

        match self.kind {
            ToggleKind::Switch => {
                let inset = m.border * 2.;
                let track = SwitchTrack::new((self.id.clone(), "track"))
                    .relative()
                    .w(m.switch_width)
                    .h(m.switch_height)
                    .rounded_full()
                    .bg(mix_color(
                        if inverse {
                            c.on_inverse.opacity(0.24)
                        } else {
                            c.control_track
                        },
                        c.accent,
                        t,
                    ))
                    .child(
                        SwitchThumb::new(checked)
                            .absolute()
                            .left(inset + (m.switch_width - m.switch_height) * t)
                            .top(inset)
                            .size(m.switch_height - inset * 2.)
                            .rounded_full()
                            .bg(mix_color(c.control_thumb, c.on_accent, t)),
                    );
                let control = Switch::new(self.id.clone())
                    .checked(checked)
                    .disabled(self.disabled)
                    .accessibility_label(self.label.clone())
                    .child(track);
                self.frame(control, &theme)
                    .when_some(self.on_change, |el, change| {
                        el.on_change(move |next, _, window, cx| {
                            cx.stop_propagation();
                            change(&next, window, cx);
                        })
                    })
                    .into_any_element()
            },
            ToggleKind::Checkbox => {
                let mark = if self.state == CheckboxState::Indeterminate {
                    IconName::Minus
                } else {
                    IconName::Check
                };
                let edge = if inverse { c.on_inverse } else { c.text_muted };
                let indicator = CheckboxIndicator::new()
                    .size(m.check_size)
                    .rounded(m.radius.sm * 0.5)
                    .border(m.border)
                    .border_color(mix_color(edge, c.accent, t))
                    .bg(c.accent.opacity(t))
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(t > 0., |el| {
                        el.child(IconSource::from(mark).render(m.check_size, c.on_accent.opacity(t)))
                    });
                let control = Checkbox::new(self.id.clone())
                    .state(self.state)
                    .disabled(self.disabled)
                    .accessibility_label(self.label.clone())
                    .child(indicator);
                self.frame(control, &theme)
                    .when_some(self.on_change, |el, change| {
                        el.on_change(move |next, _, window, cx| {
                            cx.stop_propagation();
                            change(&(next == CheckboxState::Checked), window, cx);
                        })
                    })
                    .into_any_element()
            },
        }
    }
}
