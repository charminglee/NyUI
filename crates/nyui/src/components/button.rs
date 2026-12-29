use super::IconSource;
use crate::gpui::assets::IconName;
use crate::gpui::base::{self, RoleOverride, TestTextExt as _};
use crate::gpui::prelude::FluentBuilder as _;
use crate::gpui::{
    AnyElement,
    App,
    ClickEvent,
    ElementId,
    FocusHandle,
    Hsla,
    InteractiveElement as _,
    IntoElement,
    ParentElement as _,
    RenderOnce,
    SharedString,
    StatefulInteractiveElement as _,
    Styled as _,
    Window,
    div,
};
use crate::i18n::strings;
use crate::motion::{mix_color, transition};
use crate::theme::ThemeManager;

#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    #[default]
    Secondary,
    Ghost,
    Danger,
    Inverse,
}

#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    Compact,
    Small,
    #[default]
    Medium,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ButtonOverride {
    pub background: Option<Hsla>,
    pub foreground: Option<Hsla>,
}

type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Button {
    id:           ElementId,
    label:        SharedString,
    icon:         Option<IconSource>,
    icon_only:    bool,
    spin_icon:    bool,
    children:     Vec<AnyElement>,
    variant:      ButtonVariant,
    size:         ButtonSize,
    toggled:      Option<bool>,
    disabled:     bool,
    loading:      bool,
    tokens:       ButtonOverride,
    focus_handle: Option<FocusHandle>,
    on_click:     Option<OnClick>,
    trigger:      bool,
}

impl Button {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id:           id.into(),
            label:        SharedString::default(),
            icon:         None,
            icon_only:    false,
            spin_icon:    false,
            children:     Vec::new(),
            variant:      ButtonVariant::default(),
            size:         ButtonSize::default(),
            toggled:      None,
            disabled:     false,
            loading:      false,
            tokens:       ButtonOverride::default(),
            focus_handle: None,
            on_click:     None,
            trigger:      false,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn icon_only(mut self, icon: impl Into<IconSource>, a11y: impl Into<SharedString>) -> Self {
        self.icon_only = true;
        self.icon(icon).label(a11y)
    }

    pub fn child(mut self, content: impl IntoElement) -> Self {
        self.children.push(content.into_any_element());
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn toggled(mut self, toggled: bool) -> Self {
        self.toggled = Some(toggled);
        self
    }

    pub fn spin_icon(mut self, spin: bool) -> Self {
        self.spin_icon = spin;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn token_override(mut self, tokens: ButtonOverride) -> Self {
        self.tokens = tokens;
        self
    }

    pub fn focus_handle(mut self, handle: &FocusHandle) -> Self {
        self.focus_handle = Some(handle.clone());
        self
    }

    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App)+'static) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }

    pub(crate) fn id(&self) -> &ElementId {
        &self.id
    }

    pub(crate) fn is_disabled(&self) -> bool {
        self.loading || self.disabled
    }

    pub(crate) fn into_trigger(mut self) -> Self {
        self.trigger = true;
        self
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let c = theme.colors;
        let m = &theme.metrics;
        let ty = &theme.typography;
        let disabled = self.is_disabled();
        let inverse = self.variant == ButtonVariant::Inverse;
        let selected = self.toggled == Some(true);
        let (height, padding, font) = match self.size {
            ButtonSize::Compact => (m.control_height_sm - m.spacing.xs, m.spacing.sm, ty.caption),
            ButtonSize::Small => (m.control_height_sm, m.spacing.md, ty.label),
            ButtonSize::Medium => (m.control_height, m.padding, ty.body),
        };
        let clear = c.surface.opacity(0.);
        let (bg, hover, pressed, fg, border) = match self.variant {
            ButtonVariant::Inverse => (
                if selected {
                    c.inverse_pressed
                } else {
                    c.on_inverse.opacity(0.)
                },
                c.inverse_hover,
                c.inverse_pressed,
                c.on_inverse,
                if selected { c.on_inverse } else { c.inverse_border },
            ),
            _ if selected => (
                c.highlight,
                mix_color(c.highlight, c.accent, 0.14),
                mix_color(c.highlight, c.accent, 0.24),
                c.on_highlight,
                c.accent,
            ),
            ButtonVariant::Primary => (c.accent, c.accent_hover, c.accent_pressed, c.on_accent, clear),
            ButtonVariant::Danger => (c.danger, c.danger_hover, c.danger_pressed, c.on_danger, clear),
            ButtonVariant::Secondary => (c.surface, c.surface_hover, c.surface_pressed, c.text, c.border),
            ButtonVariant::Ghost => (clear, c.surface_hover, c.surface_pressed, c.text, clear),
        };
        let fg = self.tokens.foreground.unwrap_or(fg);
        let hovered = window.use_keyed_state((self.id.clone(), "hover"), cx, |_, _| false);
        let t = transition(
            (self.id.clone(), "background"),
            f32::from(!disabled && *hovered.read(cx)),
            theme.motion.hover.transition(),
            window,
            cx,
        );
        let label = if self.loading {
            strings(cx).loading.clone()
        } else {
            self.label
        };
        let icon = if self.loading && self.icon_only {
            Some(IconSource::from(IconName::LoaderCircle))
        } else {
            self.icon.filter(|_| !self.loading)
        };
        let icon = icon.map(|icon| {
            let image = if (self.loading || self.spin_icon && !disabled) && !cx.reduce_motion() && window.is_visible() {
                icon.render_spinning(m.icon_size, fg, theme.motion.spin)
            } else {
                icon.render(m.icon_size, fg)
            };
            div()
                .debug_selector(|| format!("{}-icon", self.id))
                .size(m.icon_size)
                .flex_shrink_0()
                .child(image)
        });
        let opacity = if inverse {
            theme.elevation.inverse_disabled_opacity
        } else {
            theme.elevation.disabled_opacity
        };
        base::Button::new(self.id.clone())
            .debug_selector(|| self.id.to_string())
            .disabled(disabled)
            .when(self.trigger, |el| {
                el.role(RoleOverride::Presentational).focusable(false)
            })
            .when(!self.trigger, |el| {
                el.when(!label.is_empty(), |el| el.accessibility_label(label.clone()))
                    .when_some(self.toggled, |el, selected| el.aria_toggled(selected.into()))
                    .when_some(self.focus_handle, |el, handle| el.track_focus(&handle))
                    .when_some(self.on_click, |el, callback| el.on_click(callback))
            })
            .h(height)
            .when(self.icon_only, |el| el.w(height))
            .when(!self.icon_only, |el| el.px(padding))
            .gap(m.spacing.sm)
            .flex_shrink_0()
            .rounded(m.radius.sm)
            .border(m.border)
            .border_color(border)
            .bg(mix_color(self.tokens.background.unwrap_or(bg), hover, t))
            .text_color(fg)
            .font_family(ty.family.clone())
            .font_weight(ty.label.weight)
            .text_size(font.size)
            .line_height(font.line_height)
            .when(disabled, |el| el.opacity(opacity))
            .when(!disabled, |el| {
                el.cursor_pointer()
                    .active(|s| s.bg(pressed))
                    .focus_visible(|s| s.shadow(m.focus_ring(if inverse { c.on_inverse } else { c.focus })))
            })
            .on_hover(move |over, _, cx| {
                hovered.update(cx, |value, cx| {
                    *value = *over;
                    cx.notify();
                });
            })
            .children(icon)
            .when(!self.icon_only && !label.is_empty(), |el| {
                el.child(label.clone().test_text(label))
            })
            .when(!self.icon_only && !self.loading, |el| el.children(self.children))
    }
}
