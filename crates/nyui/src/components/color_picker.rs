use std::rc::Rc;

use crate::gpui::base::{self, ColorSwatch, LogicalStyledExt as _};
use crate::gpui::prelude::FluentBuilder as _;
use crate::gpui::{
    App,
    ElementId,
    InteractiveElement as _,
    IntoElement,
    ParentElement as _,
    Pixels,
    RenderOnce,
    Role,
    SharedString,
    Styled as _,
    Window,
    rgb,
};
use crate::theme::ThemeManager;

type OnChange = Rc<dyn Fn(&u32, &mut Window, &mut App)>;

/// 常驻色板，使用 0xRRGGBB。当前值为空或不在色板内时不标记选中项。
#[derive(IntoElement)]
pub struct ColorPicker {
    id:          ElementId,
    selected:    Option<u32>,
    colors:      Vec<u32>,
    label:       Option<SharedString>,
    swatch_size: Option<Pixels>,
    disabled:    bool,
    on_change:   Option<OnChange>,
}

impl ColorPicker {
    pub fn new(id: impl Into<ElementId>, selected: impl Into<Option<u32>>) -> Self {
        Self {
            id:          id.into(),
            selected:    selected.into(),
            colors:      Vec::new(),
            label:       None,
            swatch_size: None,
            disabled:    false,
            on_change:   None,
        }
    }

    pub fn colors(mut self, colors: impl IntoIterator<Item=u32>) -> Self {
        self.colors = colors.into_iter().collect();
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn swatch_size(mut self, size: Pixels) -> Self {
        self.swatch_size = Some(size);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(mut self, callback: impl Fn(&u32, &mut Window, &mut App)+'static) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }
}

impl RenderOnce for ColorPicker {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let c = &theme.colors;
        let m = &theme.metrics;
        let size = self.swatch_size.unwrap_or(m.spacing.xxl);
        let mut group = base::ColorPicker::new(self.id.clone())
            .debug_selector(|| self.id.to_string())
            // 色板始终展开，回车直接激活色块，避免触发弹出式选择器的开关操作。
            .key_context("InlineColorPicker")
            .role(Role::RadioGroup)
            .disabled(self.disabled)
            .when_some(self.label.clone(), |el, label| el.accessibility_label(label))
            .flex()
            .flex_row_dir(cx)
            .items_center()
            .flex_wrap()
            .gap(m.spacing.md)
            .when(self.disabled, |el| el.opacity(theme.elevation.disabled_opacity));
        for (index, hex) in self.colors.into_iter().enumerate() {
            let selected = self.selected == Some(hex);
            let id = (self.id.clone(), format!("swatch-{index}"));
            let swatch = ColorSwatch::new(id, rgb(hex).into())
                .debug_selector(|| format!("{}-{index}", self.id))
                .when_some(self.label.as_ref(), |el, label| {
                    el.accessibility_label(format!("{label} {hex:06X}"))
                })
                .selected(selected)
                .disabled(self.disabled)
                .size(size)
                .flex_shrink_0()
                .rounded_full()
                .bg(rgb(hex))
                .border(if selected { m.border * 2. } else { m.border })
                .border_color(if selected { c.accent } else { c.border })
                .when(!self.disabled, |el| {
                    el.cursor_pointer()
                        .hover(|s| s.border_color(c.accent))
                        .focus_visible(|s| s.shadow(m.focus_ring(c.focus)))
                })
                .when_some(self.on_change.clone(), |el, change| {
                    el.on_click(move |_, _, window, cx| {
                        cx.stop_propagation();
                        if !selected {
                            change(&hex, window, cx);
                        }
                    })
                });
            group = group.child(swatch);
        }
        group
    }
}
