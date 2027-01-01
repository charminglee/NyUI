use std::rc::Rc;

use super::{Button, ButtonSize, ButtonVariant, ScrollArea};
use crate::debug_layout::outline_element;
use crate::gpui::assets::IconName;
use crate::gpui::prelude::FluentBuilder as _;
use crate::gpui::{
    AnyElement,
    App,
    ClickEvent,
    ElementId,
    Empty,
    FocusHandle,
    InteractiveElement as _,
    IntoElement,
    ParentElement as _,
    Pixels,
    RenderOnce,
    Role,
    SharedString,
    StatefulInteractiveElement as _,
    Styled as _,
    Window,
    base,
    deferred,
    div,
    px,
};
use crate::i18n::strings;
use crate::motion::presence_pair;
use crate::overlay::guard_layers;
use crate::theme::ThemeManager;

type OnClose = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Sheet {
    id: ElementId,
    open: bool,
    title: SharedString,
    width: Pixels,
    content: Vec<AnyElement>,
    overlay_closable: bool,
    on_close: Option<OnClose>,
}

impl Sheet {
    /// 由宿主控制开关。关闭时保留同一 ID 的组件，直至抽屉退场并归还焦点。
    pub fn new(id: impl Into<ElementId>, open: bool) -> Self {
        Self {
            id: id.into(),
            open,
            title: SharedString::default(),
            width: px(360.),
            content: Vec::new(),
            overlay_closable: true,
            on_close: None,
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }

    pub fn body(mut self, element: impl IntoElement) -> Self {
        self.content.push(element.into_any_element());
        self
    }

    pub fn overlay_closable(mut self, closable: bool) -> Self {
        self.overlay_closable = closable;
        self
    }

    pub fn on_close(mut self, close: impl Fn(&ClickEvent, &mut Window, &mut App)+'static) -> Self {
        self.on_close = Some(Rc::new(close));
        self
    }
}

impl RenderOnce for Sheet {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let sample = presence_pair(
            (self.id.clone(), "open"),
            self.open,
            theme.motion.dialog.clone(),
            window,
            cx,
        );
        if !sample.should_render() {
            return Empty.into_any_element();
        }
        let focus = window.use_keyed_state((self.id.clone(), "focus"), cx, |window, cx| {
            let previous = window.focused(cx);
            cx.on_release_in(window, move |_: &mut FocusHandle, window, cx| {
                // 卸载后关闭按钮可能仍持有焦点。若宿主已聚焦其他可见控件，就不再抢回焦点。
                if window.focused(cx).is_none_or(|current| !current.is_rendered(window)) {
                    if let Some(previous) = previous {
                        previous.focus(window, cx);
                    } else {
                        window.blur(cx);
                    }
                }
            })
            .detach();
            let focus = cx.focus_handle();
            let target = focus.clone();
            window.defer(cx, move |window, cx| {
                window.release_pointer();
                target.focus(window, cx);
            });
            focus
        });
        let m = &theme.metrics;
        let c = theme.colors;
        let ty = &theme.typography;
        let width = self.width.clamp(px(0.), window.viewport_size().width);
        let header = div()
            .flex()
            .items_center()
            .flex_shrink_0()
            .gap(m.spacing.md)
            .px(m.padding)
            .py(m.spacing.md)
            .border_b(m.border)
            .border_color(c.rule)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(ty.subtitle.size)
                    .line_height(ty.subtitle.line_height)
                    .font_weight(ty.subtitle.weight)
                    .child(self.title.clone()),
            )
            .when_some(self.on_close.clone(), |el, close| {
                el.child(
                    Button::new((self.id.clone(), "close"))
                        .icon_only(IconName::X, strings(cx).close.clone())
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Small)
                        .disabled(!self.open)
                        .on_click(move |event, window, cx| {
                            cx.stop_propagation();
                            close(event, window, cx);
                        }),
                )
            });
        let surface = div().id((self.id.clone(), "panel"));
        #[cfg(feature = "mouse-navigation")]
        let surface = surface.child(super::mouse_navigation::modal_navigation(focus.read(cx).clone()));
        let surface = surface
            .debug_selector(|| self.id.to_string())
            .role(Role::Dialog)
            .aria_label(self.title)
            .absolute()
            .top_0()
            .right(width * (sample.progress - 1.))
            .w(width)
            .h_full()
            .flex()
            .flex_col()
            .occlude()
            .bg(c.surface)
            .text_color(c.text)
            .font_family(ty.family.clone())
            .text_size(ty.body.size)
            .line_height(ty.body.line_height)
            .shadow(theme.elevation.overlay_shadow.to_vec())
            .child(header)
            .child(
                ScrollArea::new((self.id.clone(), "content")).flex_1().child(
                    div()
                        .p(m.padding)
                        .flex()
                        .flex_col()
                        .gap(m.spacing.lg)
                        .children(self.content),
                ),
            );
        let host = base::Sheet::new(cx)
            .focus_handle(focus.read(cx).clone())
            .overlay_closable(self.overlay_closable)
            .overlay(
                div()
                    .absolute()
                    .inset_0()
                    .occlude()
                    .bg(c.scrim.opacity(sample.progress)),
            )
            .surface(outline_element(surface))
            .on_close(move |event, window, cx| {
                cx.stop_propagation();
                if self.open
                    && let Some(close) = &self.on_close
                {
                    close(event, window, cx);
                }
            });
        let root = div().id(self.id).absolute().inset_0().child(deferred(host));
        guard_layers(root, !self.open).into_any_element()
    }
}
