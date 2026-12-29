use std::rc::Rc;

use crate::gpui::base::{
    LayoutDirection,
    LogicalStyledExt as _,
    StyledExt as _,
    TestTextExt as _,
    Toggle,
    ToggleGroup,
};
use crate::gpui::prelude::FluentBuilder as _;
use crate::gpui::{
    App,
    ElementId,
    InteractiveElement as _,
    IntoElement,
    ParentElement as _,
    RenderOnce,
    SharedString,
    StatefulInteractiveElement as _,
    StyleRefinement,
    Styled,
    Window,
};
use crate::motion::{mix_color, transition};
use crate::theme::ThemeManager;

type OnChange<T> = Rc<dyn Fn(&T, &mut Window, &mut App)>;

struct Segment<T> {
    label:    SharedString,
    value:    T,
    disabled: bool,
}

#[derive(IntoElement)]
pub struct Segmented<T: PartialEq+'static> {
    id:         ElementId,
    selected:   T,
    options:    Vec<Segment<T>>,
    label:      Option<SharedString>,
    disabled:   bool,
    full_width: bool,
    wrap:       bool,
    chips:      bool,
    style:      StyleRefinement,
    on_change:  Option<OnChange<T>>,
}

impl<T: PartialEq+'static> Segmented<T> {
    pub fn new(id: impl Into<ElementId>, selected: T) -> Self {
        Self {
            id: id.into(),
            selected,
            options: Vec::new(),
            label: None,
            disabled: false,
            full_width: false,
            wrap: false,
            chips: false,
            style: StyleRefinement::default(),
            on_change: None,
        }
    }

    pub fn option(self, label: impl Into<SharedString>, value: T) -> Self {
        self.option_disabled(label, value, false)
    }

    pub fn option_disabled(mut self, label: impl Into<SharedString>, value: T, disabled: bool) -> Self {
        self.options.push(Segment {
            label: label.into(),
            value,
            disabled,
        });
        self
    }

    pub fn options(mut self, options: impl IntoIterator<Item=(impl Into<SharedString>, T)>) -> Self {
        for (label, value) in options {
            self = self.option(label, value);
        }
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
        self
    }

    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    pub fn chips(mut self, chips: bool) -> Self {
        self.chips = chips;
        self
    }

    pub fn on_change(mut self, callback: impl Fn(&T, &mut Window, &mut App)+'static) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }
}

impl<T: PartialEq+'static> Styled for Segmented<T> {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl<T: PartialEq+'static> RenderOnce for Segmented<T> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let c = theme.colors;
        let m = &theme.metrics;
        let ty = &theme.typography;
        let bg = if self.chips { c.surface } else { c.canvas };
        let mut group = ToggleGroup::new(self.id.clone())
            .debug_selector(|| self.id.to_string())
            .when_some(self.label, |el, label| el.aria_label(label))
            .flex()
            .flex_row_dir(cx)
            .items_center()
            .when(self.full_width, |el| el.w_full())
            .when(self.wrap, |el| el.flex_wrap())
            .when(self.chips, |el| el.gap(m.spacing.md))
            .when(!self.chips, |el| {
                el.gap(m.spacing.sm * 0.5)
                    .p(m.spacing.sm * 0.5)
                    .border(m.border)
                    .border_color(c.rule)
                    .rounded(m.radius.md)
                    .bg(bg)
            })
            .font_family(ty.family.clone())
            .text_size(ty.caption.size)
            .refine_style(&self.style);
        let tab_stop = self
            .options
            .iter()
            .position(|item| !item.disabled && item.value == self.selected)
            .or_else(|| self.options.iter().position(|item| !item.disabled));
        let mut handles = Vec::with_capacity(self.options.len());
        for (index, item) in self.options.into_iter().enumerate() {
            let id = ElementId::from((self.id.clone(), format!("segment-{index}")));
            let disabled = self.disabled || item.disabled;
            let selected = item.value == self.selected;
            let focus = window
                .use_keyed_state((id.clone(), "focus"), cx, |_, cx| cx.focus_handle())
                .read(cx)
                .clone();
            let t = transition(
                (id.clone(), "selected"),
                f32::from(selected),
                theme.motion.fast.transition(),
                window,
                cx,
            );
            let button = Toggle::new(id.clone())
                .debug_selector(|| id.to_string())
                .accessibility_label(item.label.clone())
                .pressed(selected)
                .disabled(disabled)
                .track_focus(&focus)
                .tab_stop(tab_stop == Some(index))
                .when(self.full_width, |el| el.flex_1().min_w_0())
                .when(!self.full_width, |el| el.flex_shrink_0())
                .h(m.control_height_sm)
                .px(m.spacing.lg)
                .when(self.chips, |el| {
                    el.rounded(m.radius.md)
                        .border(m.border)
                        .border_color(mix_color(c.rule, c.accent, t))
                })
                .when(!self.chips, |el| el.rounded(m.radius.sm))
                .font_weight(if selected { ty.semibold } else { ty.medium })
                .line_height(ty.caption.line_height)
                .whitespace_nowrap()
                .text_color(mix_color(c.text_muted, c.on_accent, t))
                .bg(mix_color(bg, c.accent, t))
                .when(disabled, |el| el.opacity(theme.elevation.disabled_opacity))
                .when(!disabled, |el| {
                    el.cursor_pointer()
                        .focus_visible(|s| s.shadow(m.focus_ring(c.focus)))
                        .hover(|s| s.bg(if selected { c.accent_hover } else { c.surface_hover }))
                        .active(|s| s.bg(if selected { c.accent_pressed } else { c.surface_pressed }))
                })
                .when_some(self.on_change.clone(), |el, change| {
                    el.on_change(move |next, _, window, cx| {
                        cx.stop_propagation();
                        if next {
                            change(&item.value, window, cx);
                        }
                    })
                })
                .child(item.label.clone().test_text(item.label));
            group = group.child(button);
            if !disabled {
                handles.push(focus);
            }
        }

        group.on_key_down(move |event, window, cx| {
            if event.keystroke.modifiers.modified() || window.default_prevented() {
                return;
            }
            let forward = match event.keystroke.key.as_str() {
                "right" => !LayoutDirection::global(cx).is_rtl(),
                "left" => LayoutDirection::global(cx).is_rtl(),
                _ => return,
            };
            if let Some(index) = handles.iter().position(|focus| focus.is_focused(window)) {
                let step = if forward { 1 } else { handles.len() - 1 };
                window.focus(&handles[(index + step) % handles.len()], cx);
                cx.stop_propagation();
            }
        })
    }
}
