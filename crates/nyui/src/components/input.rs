use super::{IconSource, Surface};
use crate::gpui::base::input::{
    Input,
    InputAccessibility,
    InputBase,
    InputBaseState,
    InputEditorStyle,
    InputModeKind,
    Textarea,
};
pub use crate::gpui::base::input::{InputEvent, InputState, TextareaState};
use crate::gpui::prelude::FluentBuilder as _;
use crate::gpui::{
    AnyElement,
    App,
    ElementId,
    Entity,
    InteractiveElement as _,
    IntoElement,
    MouseButton,
    ParentElement as _,
    Pixels,
    RenderOnce,
    Role,
    SharedString,
    Styled as _,
    Window,
    div,
};
use crate::motion::{mix_color, transition};
use crate::theme::ThemeManager;

#[derive(Default)]
pub(super) struct InputFrame {
    pub disabled: bool,
    pub invalid:  bool,
    pub surface:  Surface,
    pub label:    Option<SharedString>,
}

impl InputFrame {
    pub fn render<M: InputModeKind>(
        self,
        state: &Entity<InputBaseState<M>>,
        window: &mut Window,
        cx: &mut App,
    ) -> InputBase {
        let theme = ThemeManager::current(cx);
        let c = theme.colors;
        let m = &theme.metrics;
        let ty = &theme.typography;
        let presentation = state.read(cx).presentation();
        let editor = presentation.is_code_editor();
        let multiline = presentation.is_multi_line();
        let (name, role) = if editor {
            ("code-editor", Role::MultilineTextInput)
        } else if multiline {
            ("text-area", Role::MultilineTextInput)
        } else if presentation.is_masked() {
            ("text-input", Role::PasswordInput)
        } else {
            ("text-input", Role::TextInput)
        };
        let id = ElementId::from((name, state.entity_id()));
        let handle = presentation.focus_handle().clone().tab_stop(!self.disabled);
        let focused = !self.disabled && handle.is_focused(window);
        let t = transition(
            (id.clone(), "focus"),
            f32::from(focused),
            theme.motion.fast.transition(),
            window,
            cx,
        );
        let (background, foreground, muted, edge, focus, disabled_opacity) = match self.surface {
            Surface::Panel => (
                c.surface,
                c.text,
                c.text_muted,
                if editor { c.rule } else { c.input_border },
                c.focus,
                theme.elevation.disabled_opacity,
            ),
            Surface::Inverse => (
                c.inverse_surface,
                c.on_inverse,
                c.on_inverse_muted,
                c.inverse_border,
                c.on_inverse,
                theme.elevation.inverse_disabled_opacity,
            ),
        };
        let border = if self.invalid {
            c.danger
        } else {
            mix_color(edge, focus, t)
        };
        let placeholder = (!presentation.placeholder().is_empty()).then(|| presentation.placeholder().clone());
        state.update(cx, |state, cx| {
            state.set_disabled(self.disabled, cx);
            state.set_accessibility(
                InputAccessibility::new(Some(role))
                    .with_label(self.label.or_else(|| placeholder.clone()))
                    .with_placeholder(placeholder)
                    .with_value_exposed(!presentation.is_masked()),
            );
            state.set_editor_style(InputEditorStyle {
                foreground,
                muted_foreground: muted,
                background,
                border,
                selection: c.selection,
                caret: foreground,
                ..Default::default()
            });
        });
        let font = if editor { ty.mono } else { ty.body };
        InputBase::new(id.clone())
            .debug_selector(|| id.to_string())
            .role(None)
            // Input 和 Textarea 在下方直接 render，避免在语义宿主与编辑器之间插入额外的元素 ID。
            .semantic_owner(state.entity_id())
            .disabled(self.disabled)
            .focused(focused)
            .flex()
            .w_full()
            .min_w_0()
            .items_center()
            .gap(m.spacing.md)
            .px(m.spacing.lg)
            .when(multiline, |el| el.py(m.spacing.md))
            .rounded(m.radius.sm)
            .border(m.border)
            .border_color(border)
            .bg(background)
            .text_color(foreground)
            .font_family(
                if editor {
                    ty.mono_family.clone()
                } else {
                    ty.family.clone()
                },
            )
            .text_size(font.size)
            .line_height(font.line_height)
            .font_weight(font.weight)
            .when(self.disabled, |el| {
                el.opacity(disabled_opacity)
                    .capture_any_mouse_down(|event, window, cx| {
                        if cfg!(feature = "mouse-navigation") && matches!(event.button, MouseButton::Navigate(_)) {
                            window.prevent_default();
                        } else {
                            cx.stop_propagation();
                        }
                    })
            })
            .when(!self.disabled, |el| {
                el.cursor_text().on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    if !window.default_prevented() && !handle.is_focused(window) {
                        handle.focus(window, cx);
                    }
                })
            })
    }
}

#[derive(IntoElement)]
pub struct TextInput {
    state:        Entity<InputState>,
    frame:        InputFrame,
    leading_icon: Option<IconSource>,
    trailing:     Option<AnyElement>,
}

impl TextInput {
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            state:        state.clone(),
            frame:        InputFrame::default(),
            leading_icon: None,
            trailing:     None,
        }
    }

    pub fn leading_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.leading_icon = Some(icon.into());
        self
    }

    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.frame.invalid = invalid;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.frame.disabled = disabled;
        self
    }

    pub fn surface(mut self, surface: Surface) -> Self {
        self.frame.surface = surface;
        self
    }
}

impl RenderOnce for TextInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let m = &theme.metrics;
        let (muted, height) = match self.frame.surface {
            Surface::Panel => (theme.colors.text_muted, m.control_height),
            Surface::Inverse => (theme.colors.on_inverse_muted, m.control_height + m.border * 2.),
        };
        self.frame
            .render(&self.state, window, cx)
            .h(height)
            .when_some(self.leading_icon, |el, icon| {
                el.child(icon.render(theme.metrics.icon_size, muted))
            })
            .child(Input::new(&self.state).render(window, cx))
            .children(self.trailing)
    }
}

#[derive(IntoElement)]
pub struct TextArea {
    state:  Entity<TextareaState>,
    frame:  InputFrame,
    height: Option<Pixels>,
}

impl TextArea {
    pub fn new(state: &Entity<TextareaState>) -> Self {
        Self {
            state:  state.clone(),
            frame:  InputFrame::default(),
            height: None,
        }
    }

    pub fn height(mut self, height: Pixels) -> Self {
        self.height = Some(height);
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.frame.invalid = invalid;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.frame.disabled = disabled;
        self
    }

    pub fn surface(mut self, surface: Surface) -> Self {
        self.frame.surface = surface;
        self
    }
}

impl RenderOnce for TextArea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let height = self
            .height
            .unwrap_or_else(|| ThemeManager::current(cx).metrics.control_height * 3.);
        self.frame
            .render(&self.state, window, cx)
            .h(height)
            .child(Textarea::new(&self.state).render(window, cx))
    }
}

#[derive(IntoElement)]
pub struct FormField {
    title:       SharedString,
    control:     AnyElement,
    help:        Option<SharedString>,
    error:       Option<SharedString>,
    label_width: Option<Pixels>,
    stacked:     bool,
}

impl FormField {
    pub fn new(title: impl Into<SharedString>, control: impl IntoElement) -> Self {
        Self {
            title:       title.into(),
            control:     control.into_any_element(),
            help:        None,
            error:       None,
            label_width: None,
            stacked:     false,
        }
    }

    pub fn help(mut self, help: impl Into<SharedString>) -> Self {
        self.help = Some(help.into());
        self
    }

    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }

    pub fn label_width(mut self, width: Pixels) -> Self {
        self.label_width = Some(width);
        self
    }

    pub fn stacked(mut self) -> Self {
        self.stacked = true;
        self
    }
}

impl RenderOnce for FormField {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let c = theme.colors;
        let gap = theme.metrics.spacing;
        let ty = &theme.typography;
        let invalid = self.error.is_some();
        let title = div()
            .text_size(ty.label.size)
            .line_height(ty.label.line_height)
            .font_weight(ty.label.weight)
            .text_color(c.text)
            .child(self.title);
        let description = self.error.or(self.help).map(|text| {
            div()
                .text_size(ty.caption.size)
                .line_height(ty.caption.line_height)
                .text_color(if invalid { c.danger } else { c.text_muted })
                .child(text)
        });
        let field = div().w_full().flex().font_family(ty.family.clone());
        if self.stacked {
            field
                .flex_col()
                .gap(gap.sm)
                .child(title)
                .child(self.control)
                .children(description)
        } else {
            field
                .items_center()
                .gap(gap.xl)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .min_w_0()
                        .gap(gap.xs)
                        .when_some(self.label_width, |el, width| el.w(width).flex_shrink_0())
                        .when(self.label_width.is_none(), |el| el.flex_1())
                        .child(title)
                        .children(description),
                )
                .child(div().flex().min_w_0().flex_1().justify_end().child(self.control))
        }
    }
}
