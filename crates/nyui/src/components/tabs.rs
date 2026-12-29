use std::rc::Rc;

use crate::gpui::base::{LogicalStyledExt as _, StyledExt as _, TestTextExt as _};
use crate::gpui::prelude::FluentBuilder as _;
use crate::gpui::{
    App,
    Axis,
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
    base,
};
use crate::motion::{mix_color, transition};
use crate::theme::ThemeManager;

type OnChange<T> = Rc<dyn Fn(&T, &mut Window, &mut App)>;

struct Tab<T> {
    label:    SharedString,
    value:    T,
    disabled: bool,
}

#[derive(IntoElement)]
pub struct Tabs<T: PartialEq+'static> {
    id:        ElementId,
    selected:  T,
    options:   Vec<Tab<T>>,
    label:     Option<SharedString>,
    axis:      Axis,
    style:     StyleRefinement,
    on_change: Option<OnChange<T>>,
}

impl<T: PartialEq+'static> Tabs<T> {
    pub fn new(id: impl Into<ElementId>, selected: T) -> Self {
        Self {
            id: id.into(),
            selected,
            options: Vec::new(),
            label: None,
            axis: Axis::Horizontal,
            style: StyleRefinement::default(),
            on_change: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn axis(mut self, axis: Axis) -> Self {
        self.axis = axis;
        self
    }

    pub fn option(self, label: impl Into<SharedString>, value: T) -> Self {
        self.option_disabled(label, value, false)
    }

    pub fn option_disabled(mut self, label: impl Into<SharedString>, value: T, disabled: bool) -> Self {
        self.options.push(Tab {
            label: label.into(),
            value,
            disabled,
        });
        self
    }

    pub fn on_change(mut self, change: impl Fn(&T, &mut Window, &mut App)+'static) -> Self {
        self.on_change = Some(Rc::new(change));
        self
    }
}

impl<T: PartialEq+'static> Styled for Tabs<T> {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl<T: PartialEq+'static> RenderOnce for Tabs<T> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let c = theme.colors;
        let m = &theme.metrics;
        let ty = &theme.typography;
        let horizontal = self.axis == Axis::Horizontal;
        let mut tabs = base::Tabs::new(self.id.clone())
            .debug_selector(|| self.id.to_string())
            .axis(self.axis)
            .when_some(self.label, |el, label| el.aria_label(label))
            .flex()
            .when(horizontal, |el| el.flex_row_dir(cx))
            .when(!horizontal, |el| el.flex_col())
            .font_family(ty.family.clone())
            .text_size(ty.label.size)
            .refine_style(&self.style);
        let count = self.options.len();
        for (index, item) in self.options.into_iter().enumerate() {
            let id = ElementId::from((self.id.clone(), format!("tab-{index}")));
            let selected = item.value == self.selected;
            let t = transition(
                (id.clone(), "selected"),
                f32::from(selected),
                theme.motion.fast.transition(),
                window,
                cx,
            );
            let tab = base::Tab::new(id.clone())
                .debug_selector(|| id.to_string())
                .accessibility_label(item.label.clone())
                .set_position(index + 1, count)
                .selected(selected)
                .disabled(item.disabled)
                .h(m.control_height)
                .min_w_0()
                .px(m.spacing.lg)
                .when(horizontal, |el| el.border_b(m.border * 2.))
                .when(!horizontal, |el| el.border_l(m.border * 2.))
                .border_color(mix_color(c.rule, c.accent, t))
                .text_color(mix_color(c.text_muted, c.accent, t))
                .line_height(ty.label.line_height)
                .font_weight(if selected { ty.semibold } else { ty.medium })
                .when(item.disabled, |el| el.opacity(theme.elevation.disabled_opacity))
                .when(!item.disabled, |el| {
                    el.cursor_pointer()
                        .focus_visible(|s| s.shadow(m.focus_ring(c.focus)))
                        .hover(|s| s.bg(c.surface_hover))
                        .active(|s| s.bg(c.surface_pressed))
                })
                .when_some(self.on_change.clone(), |el, change| {
                    el.on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        if !selected {
                            change(&item.value, window, cx);
                        }
                    })
                })
                .child(item.label.clone().test_text(item.label));
            tabs = tabs.child(tab);
        }
        tabs
    }
}
