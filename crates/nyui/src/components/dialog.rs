use crate::components::Surface;
use crate::gpui::prelude::FluentBuilder as _;
use crate::gpui::{
    AnyElement,
    App,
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
    id:          ElementId,
    surface:     Surface,
    title:       SharedString,
    subtitle:    Option<SharedString>,
    description: Option<SharedString>,
    notice:      Option<SharedString>,
    content:     Vec<AnyElement>,
    actions:     Vec<AnyElement>,
    on_dismiss:  Option<OnDismiss>,
    host_focus:  Option<FocusHandle>,
}

impl Dialog {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id:          id.into(),
            surface:     Surface::Panel,
            title:       title.into(),
            subtitle:    None,
            description: None,
            notice:      None,
            content:     Vec::new(),
            actions:     Vec::new(),
            on_dismiss:  None,
            host_focus:  None,
        }
    }

    pub fn surface(mut self, surface: Surface) -> Self {
        self.surface = surface;
        self
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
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

    pub(crate) fn hosted(mut self, focus: FocusHandle, close: impl Fn(&mut Window, &mut App) -> bool+'static) -> Self {
        self.host_focus = Some(focus);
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

impl RenderOnce for Dialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let m = &theme.metrics;
        let c = &theme.colors;
        let ty = &theme.typography;
        let (bg, header, footer, border, rule, text, muted) = match self.surface {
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
        let hosted = self.host_focus.is_some();
        let focus = self.host_focus.unwrap_or_else(|| {
            window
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
                .clone()
        });
        let progress = presence_pair((self.id.clone(), "open"), true, theme.motion.dialog.clone(), window, cx).progress;
        let viewport = window.viewport_size();
        let outer_gap = m.spacing.xl * 2.;
        let panel = div()
            .debug_selector(|| self.id.to_string())
            .id((self.id.clone(), "panel"))
            .occlude()
            .on_click(|_, _, cx| cx.stop_propagation())
            .w(px(480.).min((viewport.width - outer_gap).max(px(0.))))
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
                    .debug_selector(|| format!("{}-content", self.id))
                    .id((self.id.clone(), "content"))
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(
                        div()
                            .px(m.dialog_padding)
                            .py(m.spacing.xl)
                            .bg(header)
                            .border_b(m.border)
                            .border_color(rule)
                            .flex()
                            .flex_col()
                            .gap(m.spacing.xs)
                            .child(
                                div()
                                    .text_size(ty.subtitle.size)
                                    .line_height(ty.subtitle.line_height)
                                    .font_weight(ty.subtitle.weight)
                                    .child(self.title.clone()),
                            )
                            .when_some(self.subtitle, |el, subtitle| {
                                el.child(div().text_color(muted).child(subtitle))
                            }),
                    )
                    .when(
                        self.description.is_some() || !self.content.is_empty() || self.notice.is_some(),
                        |body| {
                            body.child(
                                div()
                                    .px(m.dialog_padding)
                                    .py(m.spacing.xl)
                                    .flex()
                                    .flex_col()
                                    .gap(m.spacing.lg)
                                    .children(self.description.clone())
                                    .children(self.content)
                                    .when_some(self.notice, |el, notice| {
                                        el.child(div().text_color(muted).text_size(ty.label.size).child(notice))
                                    }),
                            )
                        },
                    ),
            )
            .when(!self.actions.is_empty(), |panel| {
                panel.child(
                    div()
                        .debug_selector(|| format!("{}-actions", self.id))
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
                        .children(self.actions),
                )
            });
        let dialog = base::Dialog::new(cx)
            .focus_handle(focus)
            .when(hosted, |dialog| {
                dialog.on_ok(|_, _, cx| {
                    cx.propagate();
                    false
                })
            })
            .accessibility_label(self.title)
            .when_some(self.description, |dialog, text| dialog.accessibility_description(text))
            .when_some(self.on_dismiss, |dialog, dismiss| {
                dialog.on_close(move |_, window, cx| dismiss(window, cx))
            })
            .opacity(progress)
            .backdrop(div().size_full().bg(c.scrim))
            .popup(panel);
        div().absolute().id(self.id).child(dialog)
    }
}
