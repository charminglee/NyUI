use std::time::{Duration, Instant};

use crate::components::{Button, IconSource, StatusTone};
use crate::debug_layout::outline_element;
use crate::gpui::assets::IconName;
use crate::gpui::base::{
    self,
    ToastManager,
    ToastMotion,
    ToastOptions,
    ToastStack,
    ToastStackState,
    ToastTransitionStatus,
};
use crate::gpui::prelude::FluentBuilder as _;
use crate::gpui::{
    self,
    App,
    ClickEvent,
    Context,
    ElementId,
    InteractiveElement as _,
    IntoElement,
    ParentElement as _,
    RenderOnce,
    SharedString,
    StatefulInteractiveElement as _,
    Styled as _,
    Task,
    Window,
    div,
};
use crate::motion::{Presence, mix_color, presence_pair};
use crate::theme::ThemeManager;
use crate::tokens::MotionSpec;

pub type ToastKind = StatusTone;
pub(crate) type OnDismiss = Box<dyn Fn(&mut Window, &mut App)>;
type OnAction = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

pub(crate) fn toast_motion(cx: &App) -> ToastMotion {
    let motion = &ThemeManager::current(cx).motion.toast;
    ToastMotion {
        duration: if cx.reduce_motion() {
            Duration::ZERO
        } else {
            motion.enter.duration
        },
        exit_duration: if cx.reduce_motion() {
            Duration::ZERO
        } else {
            motion.exit.duration
        },
        ..ToastMotion::default()
    }
}

struct ToastState {
    message:  SharedString,
    kind:     ToastKind,
    duration: Option<Duration>,
    manager:  ToastManager<(), ()>,
    stack:    ToastStackState,
    timer:    ToastTimer,
}

pub(crate) struct ToastTimer {
    remaining: Option<Duration>,
    wake:      Option<(Instant, Task<()>)>,
}

impl ToastState {
    fn new(toast: &Toast, motion: ToastMotion, now: Instant) -> Self {
        let mut manager = ToastManager::new(motion);
        manager.push(
            (),
            (),
            ToastOptions {
                timeout: toast.duration,
            },
            now,
        );
        Self {
            message: toast.message.clone(),
            kind: toast.kind,
            duration: toast.duration,
            manager,
            stack: ToastStackState::default(),
            timer: ToastTimer::new(toast.duration),
        }
    }

    fn dismiss(&mut self, cx: &mut Context<Self>) -> bool {
        let changed = self.manager.dismiss(&(), cx.background_executor().now());
        if changed {
            self.timer.wake = None;
            cx.notify();
        }
        changed
    }

    fn advance(&mut self, now: Instant, cx: &mut Context<Self>) -> Option<ToastTransitionStatus> {
        // 定时器只负责唤醒，是否到期及退场由 ToastManager 判定。
        self.manager.advance(now, self.timer.wake.is_none());
        let (_, _, phase) = self.manager.iter().next()?;
        self.timer.sync(
            now,
            phase == ToastTransitionStatus::Present && !self.stack.is_expanded(),
            cx,
        );
        Some(phase)
    }
}

impl ToastTimer {
    pub(crate) fn new(remaining: Option<Duration>) -> Self {
        Self { remaining, wake: None }
    }

    pub(crate) fn sync<T: 'static>(&mut self, now: Instant, active: bool, cx: &mut Context<T>) {
        if active {
            if self.wake.is_none()
                && let Some(delay) = self.remaining
            {
                let task = cx.spawn(async move |state, cx| {
                    cx.background_executor().timer(delay).await;
                    let _ = state.update(cx, |_, cx| cx.notify());
                });
                self.wake = Some((now, task));
            }
        } else if let Some((start, _)) = self.wake.take() {
            self.remaining = self
                .remaining
                .map(|time| time.saturating_sub(now.saturating_duration_since(start)));
        }
    }
}

#[derive(IntoElement)]
pub struct Toast {
    pub(crate) id: ElementId,
    kind: ToastKind,
    message: SharedString,
    icon: Option<IconSource>,
    icon_motion: Option<MotionSpec>,
    pub(crate) duration: Option<Duration>,
    action: Option<(Button, OnAction)>,
    pub(crate) on_dismiss: Option<OnDismiss>,
}

impl Toast {
    pub fn new(id: impl Into<ElementId>, kind: ToastKind, message: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            kind,
            message: message.into(),
            icon: None,
            icon_motion: None,
            duration: Some(Duration::from_millis(4200)),
            action: None,
            on_dismiss: None,
        }
    }

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn icon_motion(mut self, motion: MotionSpec) -> Self {
        self.icon_motion = Some(motion);
        self
    }

    pub fn duration(mut self, duration: Option<Duration>) -> Self {
        self.duration = duration;
        self
    }

    pub fn action(mut self, button: Button, callback: impl Fn(&ClickEvent, &mut Window, &mut App)+'static) -> Self {
        self.action = Some((button, Box::new(callback)));
        self
    }

    pub fn on_dismiss(mut self, callback: impl Fn(&mut Window, &mut App)+'static) -> Self {
        self.on_dismiss = Some(Box::new(callback));
        self
    }

    pub(crate) fn item(
        self,
        key: ElementId,
        status: ToastTransitionStatus,
        dismiss: impl Fn(&mut Window, &mut App) -> bool+Clone+'static,
        window: &mut Window,
        cx: &mut App,
    ) -> base::Toast {
        let theme = ThemeManager::current(cx);
        let c = &theme.colors;
        let m = &theme.metrics;
        let ty = theme.typography.label;
        let color = self.kind.color(c);
        let icon = self.icon.unwrap_or_else(|| match self.kind {
            ToastKind::Info => IconName::Info.into(),
            ToastKind::Success => IconName::CircleCheck.into(),
            ToastKind::Warning => IconName::TriangleAlert.into(),
            ToastKind::Error => IconName::CircleX.into(),
        });
        let icon = if let Some(motion) = self.icon_motion {
            let t = Presence::new((key.clone(), "icon"), true)
                .transition(motion.transition())
                .sample(window, cx)
                .progress;
            div()
                .size(m.icon_size)
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .opacity(t.clamp(0., 1.))
                .child(icon.render(m.icon_size * (0.85 + 0.15 * t).clamp(0.82, 1.06), color))
                .into_any_element()
        } else {
            icon.render(m.icon_size, color)
        };
        let exiting = status == ToastTransitionStatus::Ending;
        let progress = presence_pair(
            (key.clone(), "visible"),
            !exiting,
            theme.motion.toast.clone(),
            window,
            cx,
        );
        if status != ToastTransitionStatus::Present {
            window.request_animation_frame();
        }
        base::Toast::new(key)
            .debug_selector(|| self.id.to_string())
            .aria_label(self.message.clone())
            .transition_status(status)
            .opacity(progress.progress)
            .relative()
            .top(m.spacing.md * (1. - progress.progress))
            .w_full()
            .flex()
            .items_center()
            .gap(m.spacing.lg)
            .px(m.spacing.md * 2.)
            .py(m.padding)
            .rounded(m.radius.lg)
            .bg(c.surface)
            .text_color(c.text)
            .text_size(ty.size)
            .line_height(ty.line_height)
            .font_weight(ty.weight)
            .border(m.border)
            .border_color(mix_color(c.border, color, 0.48))
            .occlude()
            .when(!exiting, |body| {
                let dismiss = dismiss.clone();
                body.cursor_pointer().on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    dismiss(window, cx);
                })
            })
            .child(icon)
            .child(div().min_w_0().flex_1().child(self.message))
            .when_some(self.action, |body, (button, action)| {
                body.child(
                    button
                        .when(exiting, |btn| btn.disabled(true))
                        .on_click(move |event, window, cx| {
                            cx.stop_propagation();
                            if dismiss(window, cx) {
                                action(event, window, cx);
                            }
                        }),
                )
            })
    }
}

impl RenderOnce for Toast {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let now = cx.background_executor().now();
        let motion = toast_motion(cx);
        let state = window.use_keyed_state((self.id.clone(), "toast"), cx, |_, _| {
            ToastState::new(&self, motion, now)
        });
        let (status, removed) = state.update(cx, |state, cx| {
            if state.kind != self.kind || state.message != self.message || state.duration != self.duration {
                *state = ToastState::new(&self, motion, now);
            }
            let mounted = !state.manager.is_empty();
            let status = state.advance(now, cx);
            (status, mounted && status.is_none())
        });
        let Some(status) = status else {
            if removed && let Some(dismiss) = self.on_dismiss {
                window.defer(cx, dismiss);
            }
            return gpui::Empty.into_any_element();
        };
        let id = self.id.clone();
        let stack = state.read(cx).stack.clone();
        let item = self.item(
            id.clone(),
            status,
            move |_, cx| state.update(cx, ToastState::dismiss),
            window,
            cx,
        );
        ToastStack::new((id.clone(), "stack"), stack)
            .motion(motion)
            .w(ThemeManager::current(cx).metrics.toast_width)
            .max_w_full()
            .flex_shrink_0()
            .item((id, "item"), outline_element(item))
            .into_any_element()
    }
}
