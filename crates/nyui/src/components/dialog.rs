use crate::components::Surface;
use crate::gpui::prelude::FluentBuilder as _;
use crate::gpui::{
    AnyElement,
    App,
    Div,
    ElementId,
    FocusHandle,
    InteractiveElement as _,
    IntoElement,
    ParentElement as _,
    RenderOnce,
    SharedString,
    StatefulInteractiveElement as _,
    Styled as _,
    Window,
    base,
    div,
    px,
};
use crate::motion::presence_pair;
use crate::theme::ThemeManager;

type OnDismiss = Box<dyn Fn(&mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Dialog {
    id:             ElementId,
    surface:        Surface,
    title:          SharedString,
    title_style:    Option<base::TextStyleToken>,
    subtitle:       Option<SharedString>,
    subtitle_style: Option<base::TextStyleToken>,
    description:    Option<SharedString>,
    notice:         Option<SharedString>,
    notice_style:   Option<base::TextStyleToken>,
    content:        Vec<AnyElement>,
    actions:        Vec<AnyElement>,
    on_dismiss:     Option<OnDismiss>,
    host:           Option<DialogHost>,
}

impl Dialog {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id:             id.into(),
            surface:        Surface::Panel,
            title:          title.into(),
            title_style:    None,
            subtitle:       None,
            subtitle_style: None,
            description:    None,
            notice:         None,
            notice_style:   None,
            content:        Vec::new(),
            actions:        Vec::new(),
            on_dismiss:     None,
            host:           None,
        }
    }

    pub fn surface(mut self, surface: Surface) -> Self {
        self.surface = surface;
        self
    }

    pub fn title_style(mut self, style: base::TextStyleToken) -> Self {
        self.title_style = Some(style);
        self
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn subtitle_style(mut self, style: base::TextStyleToken) -> Self {
        self.subtitle_style = Some(style);
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn notice(mut self, message: impl Into<SharedString>) -> Self {
        self.notice = Some(message.into());
        self
    }

    pub fn notice_style(mut self, style: base::TextStyleToken) -> Self {
        self.notice_style = Some(style);
        self
    }

    pub fn body(mut self, element: impl IntoElement) -> Self {
        self.content.push(element.into_any_element());
        self
    }

    pub fn action(mut self, element: impl IntoElement) -> Self {
        self.actions.push(element.into_any_element());
        self
    }

    pub fn on_dismiss(mut self, callback: impl Fn(&mut Window, &mut App)+'static) -> Self {
        self.on_dismiss = Some(Box::new(callback));
        self
    }

    /// 仅绘制面板，宽度跟随父容器。遮罩、焦点和过渡由宿主管理。
    pub fn into_panel(self) -> impl IntoElement {
        DialogPanel(self)
    }

    pub(crate) fn hosted(
        mut self,
        focus: FocusHandle,
        layer: usize,
        topmost: bool,
        progress: f32,
        close: impl Fn(&mut Window, &mut App) -> bool+'static,
    ) -> Self {
        self.host = Some(DialogHost {
            focus,
            layer,
            topmost,
            progress,
        });
        let dismiss = self.on_dismiss.take();
        self.on_dismiss(move |window, cx| {
            if close(window, cx)
                && let Some(dismiss) = &dismiss
            {
                dismiss(window, cx);
            }
        })
    }
}

struct DialogHost {
    focus:    FocusHandle,
    layer:    usize,
    topmost:  bool,
    progress: f32,
}

#[derive(IntoElement)]
struct DialogPanel(Dialog);

impl RenderOnce for DialogPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let panel = self.0;
        let theme = ThemeManager::current(cx);
        let m = &theme.metrics;
        let c = &theme.colors;
        let ty = &theme.typography;
        let apply_style = |el: Div, style: base::TextStyleToken| {
            el.text_size(style.size)
                .line_height(style.line_height)
                .font_weight(style.weight)
        };
        let (bg, header, footer, border, rule, text, muted) = match panel.surface {
            Surface::Panel => (
                c.surface,
                c.surface,
                c.surface_muted,
                c.border,
                c.rule,
                c.text,
                c.text_muted,
            ),
            Surface::Inverse => (
                c.inverse_surface,
                c.inverse_header,
                c.inverse_footer,
                c.inverse_border,
                c.inverse_rule,
                c.on_inverse,
                c.on_inverse_muted,
            ),
        };
        let viewport = window.viewport_size();
        let outer_gap = m.spacing.md * 5.;
        div()
            .debug_selector(|| panel.id.to_string())
            .id((panel.id.clone(), "panel"))
            .occlude()
            .on_click(|_, _, cx| cx.stop_propagation())
            .w_full()
            .max_h((viewport.height - outer_gap).max(px(0.)))
            .rounded(m.radius.xl)
            .shadow(theme.elevation.overlay_shadow.to_vec())
            .overflow_hidden()
            .bg(bg)
            .text_color(text)
            .text_size(ty.body.size)
            .line_height(ty.body.line_height)
            .font_weight(ty.body.weight)
            .border(m.border)
            .border_color(border)
            .flex()
            .flex_col()
            .child(
                div()
                    .debug_selector(|| format!("{}-content", panel.id))
                    .id((panel.id.clone(), "content"))
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(
                        div()
                            .debug_selector(|| format!("{}-header", panel.id))
                            .px(m.dialog_padding)
                            .py(m.spacing.xl)
                            .bg(header)
                            .border_b(m.border)
                            .border_color(rule)
                            .flex()
                            .flex_col()
                            .gap(m.spacing.xs)
                            .child(
                                apply_style(div(), panel.title_style.unwrap_or(ty.subtitle))
                                    .debug_selector(|| format!("{}-title", panel.id))
                                    .child(panel.title),
                            )
                            .when_some(panel.subtitle, |el, subtitle| {
                                el.child(
                                    div()
                                        .debug_selector(|| format!("{}-subtitle", panel.id))
                                        .when_some(panel.subtitle_style, apply_style)
                                        .text_color(muted)
                                        .child(subtitle),
                                )
                            }),
                    )
                    .when(
                        panel.description.is_some() || !panel.content.is_empty() || panel.notice.is_some(),
                        |body| {
                            body.child(
                                div()
                                    .px(m.dialog_padding)
                                    .py(m.spacing.xl)
                                    .flex()
                                    .flex_col()
                                    .gap(m.spacing.lg)
                                    .children(panel.description)
                                    .children(panel.content)
                                    .when_some(panel.notice, |el, notice| {
                                        el.child(
                                            div()
                                                .debug_selector(|| format!("{}-notice", panel.id))
                                                .text_color(muted)
                                                .text_size(ty.label.size)
                                                .when_some(panel.notice_style, apply_style)
                                                .child(notice),
                                        )
                                    }),
                            )
                        },
                    ),
            )
            .when(!panel.actions.is_empty(), |el| {
                el.child(
                    div()
                        .debug_selector(|| format!("{}-actions", panel.id))
                        .flex_shrink_0()
                        .px(m.dialog_padding)
                        .py(m.spacing.lg)
                        .bg(footer)
                        .border_t(m.border)
                        .border_color(rule)
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .justify_end()
                        .gap(m.spacing.md)
                        .children(panel.actions),
                )
            })
    }
}

impl RenderOnce for Dialog {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let hosted = self.host.is_some();
        let host = self.host.take().unwrap_or_else(|| {
            let focus = window
                .use_keyed_state((self.id.clone(), "focus"), cx, |window, cx| {
                    let focus = cx.focus_handle();
                    let previous = window.focused(cx);
                    cx.on_release_in(window, move |focus: &mut FocusHandle, window, cx| {
                        if let Some(previous) = previous
                            && (window.focused(cx).is_none() || focus.contains_focused(window, cx))
                        {
                            previous.focus(window, cx);
                        }
                    })
                    .detach();
                    let handle = focus.clone();
                    window.defer(cx, move |window, cx| handle.focus(window, cx));
                    focus
                })
                .read(cx)
                .clone();
            let progress =
                presence_pair((self.id.clone(), "open"), true, theme.motion.dialog.clone(), window, cx).progress;
            DialogHost {
                focus,
                layer: 0,
                topmost: true,
                progress,
            }
        });
        let max_width = window.viewport_size().width - theme.metrics.spacing.xl * 2.;
        let id = self.id.clone();
        let popup = div().w(px(480.).min(max_width.max(px(0.))));
        #[cfg(feature = "mouse-navigation")]
        let popup = popup.child(super::mouse_navigation::modal_navigation(host.focus.clone()));
        let dialog = base::Dialog::new(cx)
            .focus_handle(host.focus)
            .layer(host.layer, host.topmost)
            .when(hosted, |dialog| {
                dialog.on_ok(|_, _, cx| {
                    cx.propagate();
                    false
                })
            })
            .accessibility_label(self.title.clone())
            .when_some(self.description.clone(), |dialog, text| {
                dialog.accessibility_description(text)
            })
            .when_some(self.on_dismiss.take(), |dialog, dismiss| {
                dialog.on_close(move |_, window, cx| dismiss(window, cx))
            })
            .opacity(host.progress)
            .backdrop(div().size_full().bg(theme.colors.scrim))
            .popup(popup.child(self.into_panel()));
        div().absolute().id(id).child(dialog)
    }
}
