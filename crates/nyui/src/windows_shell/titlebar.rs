use crate::components::{IconSource, Surface};
use crate::gpui::base::{Button, Tooltip};
use crate::gpui::prelude::FluentBuilder as _;
use crate::gpui::{
    AnyElement,
    App,
    AppContext as _,
    ClickEvent,
    Context,
    ElementId,
    InteractiveElement as _,
    IntoElement,
    ParentElement as _,
    Pixels,
    Render,
    RenderOnce,
    SharedString,
    StatefulInteractiveElement as _,
    Styled as _,
    Window,
    WindowControlArea,
    div,
    px,
};
use crate::i18n::strings;
use crate::theme::ThemeManager;

type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type OnClose = Box<dyn Fn(&mut Window, &mut App) -> bool>;

pub struct TitleBarButton {
    pub id:           ElementId,
    pub icon:         IconSource,
    pub tooltip:      SharedString,
    pub danger_hover: bool,
    pub on_click:     OnClick,
}

#[derive(IntoElement)]
pub struct TitleBar {
    id:       ElementId,
    height:   Pixels,
    surface:  Surface,
    left:     Option<AnyElement>,
    center:   Option<AnyElement>,
    controls: Vec<TitleBarButton>,
    on_close: Option<OnClose>,
}

impl TitleBar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id:       id.into(),
            height:   px(36.),
            surface:  Surface::Panel,
            left:     None,
            center:   None,
            controls: Vec::new(),
            on_close: None,
        }
    }

    pub fn height(mut self, height: Pixels) -> Self {
        self.height = height;
        self
    }

    pub fn surface(mut self, surface: Surface) -> Self {
        self.surface = surface;
        self
    }

    pub fn left(mut self, element: impl IntoElement) -> Self {
        self.left = Some(element.into_any_element());
        self
    }

    pub fn center(mut self, element: impl IntoElement) -> Self {
        self.center = Some(element.into_any_element());
        self
    }

    pub fn extra_control(mut self, button: TitleBarButton) -> Self {
        self.controls.push(button);
        self
    }

    /// 关闭按钮仅在回调返回 true 时移除窗口。系统关闭请求仍由宿主注册处理。
    pub fn standard_controls(mut self, on_close: impl Fn(&mut Window, &mut App) -> bool+'static) -> Self {
        self.on_close = Some(Box::new(on_close));
        self
    }
}

impl RenderOnce for TitleBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let c = theme.colors;
        let m = &theme.metrics;
        let (muted, text, hover, pressed, focus) = match self.surface {
            Surface::Panel => (c.text_muted, c.text, c.surface_hover, c.surface_pressed, c.focus),
            Surface::Inverse => (
                c.on_inverse_muted,
                c.on_inverse,
                c.inverse_hover,
                c.inverse_pressed,
                c.on_inverse,
            ),
        };
        let button = |id: ElementId, label: SharedString, danger: bool| {
            Button::new(id)
                .accessibility_label(label.clone())
                .w(px(46.))
                .h_full()
                .flex_shrink_0()
                .text_color(muted)
                .hover(|s| {
                    s.bg(if danger { c.danger_hover } else { hover })
                        .text_color(if danger { c.on_danger } else { text })
                })
                .active(|s| s.bg(if danger { c.danger_pressed } else { pressed }))
                .focus_visible(|s| s.shadow(m.focus_ring(focus)))
                .when(!label.is_empty(), |el| {
                    el.tooltip(move |_, cx| cx.new(|_| ControlTip(label.clone())).into())
                })
        };
        let mut bar = div()
            .id(self.id.clone())
            .debug_selector(|| self.id.to_string())
            .w_full()
            .h(self.height)
            .flex()
            .flex_shrink_0()
            .items_center()
            .text_color(text)
            .child(
                div()
                    .debug_selector(|| format!("{}-drag", self.id))
                    .window_control_area(WindowControlArea::Drag)
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .items_center()
                    .h_full()
                    .children(self.left)
                    .when_some(self.center, |el, center| {
                        el.child(div().flex_1().flex().justify_center().min_w_0().child(center))
                    }),
            );
        if !self.controls.is_empty() {
            let extras = window.with_element_namespace(self.id.clone(), |window| {
                div()
                    .id("extras")
                    .h_full()
                    .flex()
                    .flex_shrink_0()
                    .children(self.controls.into_iter().map(|item| {
                        let hovered = window.use_keyed_state(item.id.clone(), cx, |_, _| false);
                        let color = if *hovered.read(cx) {
                            if item.danger_hover { c.on_danger } else { text }
                        } else {
                            muted
                        };
                        button(item.id.clone(), item.tooltip, item.danger_hover)
                            .debug_selector(|| format!("{}-{}", self.id, item.id))
                            .on_hover(move |over, _, cx| {
                                hovered.update(cx, |value, cx| {
                                    *value = *over;
                                    cx.notify();
                                })
                            })
                            .on_click(item.on_click)
                            .child(item.icon.render(m.icon_size, color))
                    }))
            });
            bar = bar.child(extras);
        }
        if let Some(close) = self.on_close {
            let labels = strings(cx);
            let system = |id: &'static str, label: &SharedString, glyph: &'static str| {
                button((self.id.clone(), id).into(), label.clone(), id == "close")
                    .debug_selector(|| format!("{}-{id}", self.id))
                    .font_family("Segoe MDL2 Assets")
                    .text_size(px(10.))
                    .child(glyph)
            };
            let (zoom, glyph) = if window.is_maximized() {
                (&labels.restore, "\u{E923}")
            } else {
                (&labels.maximize, "\u{E922}")
            };
            // 非客户区鼠标交互交给系统，保留贴靠布局，也避免一次点击触发两次缩放。
            bar = bar
                .child(
                    system("min", &labels.minimize, "\u{E921}")
                        .window_control_area(WindowControlArea::Min)
                        .on_click(|event, window, _| {
                            if matches!(event, ClickEvent::Keyboard(_)) {
                                window.minimize_window();
                            }
                        }),
                )
                .child(
                    system("max", zoom, glyph)
                        .window_control_area(WindowControlArea::Max)
                        .on_click(|event, window, _| {
                            if matches!(event, ClickEvent::Keyboard(_)) {
                                window.zoom_window();
                            }
                        }),
                )
                .child(
                    system("close", &labels.close, "\u{E8BB}").on_click(move |_, window, cx| {
                        if close(window, cx) {
                            window.remove_window();
                        }
                    }),
                );
        }
        bar
    }
}

struct ControlTip(SharedString);

impl Render for ControlTip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let m = &theme.metrics;
        let ty = theme.typography.caption;
        Tooltip::new("titlebar-tip")
            .bg(theme.colors.inverse_surface)
            .text_color(theme.colors.on_inverse)
            .text_size(ty.size)
            .line_height(ty.line_height)
            .px(m.spacing.md)
            .py(m.spacing.xs)
            .rounded(m.radius.sm)
            .child(self.0.clone())
    }
}

#[cfg(test)]
#[path = "../tests/windows_shell/titlebar.rs"]
mod tests;
