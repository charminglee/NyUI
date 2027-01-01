use std::cell::RefCell;

use super::{NyOverlayPlugin, plugin};
use crate::components::Toast;
use crate::components::toast::{OnDismiss, ToastTimer, toast_motion};
use crate::debug_layout::outline_element;
use crate::gpui::base::{ToastManager, ToastOptions, ToastStack, ToastStackState, ToastTransitionStatus};
use crate::gpui::{
    Anchor,
    App,
    Context,
    Div,
    ElementId,
    FocusHandle,
    ParentElement as _,
    RenderOnce as _,
    Styled as _,
    Window,
    div,
    px,
};
use crate::theme::ThemeManager;

struct HostedToast {
    revision:   u64,
    build:      Box<dyn Fn() -> Toast>,
    on_dismiss: Option<OnDismiss>,
    timer:      RefCell<ToastTimer>,
}

pub(super) struct Notifications {
    manager:  ToastManager<ElementId, HostedToast>,
    stack:    ToastStackState,
    focus:    FocusHandle,
    revision: u64,
    paused:   bool,
}

impl Notifications {
    pub(super) fn new(cx: &App) -> Self {
        Self {
            manager:  ToastManager::new(toast_motion(cx)),
            stack:    ToastStackState::default(),
            focus:    cx.focus_handle(),
            revision: 0,
            paused:   false,
        }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.manager.is_empty()
    }

    pub(super) fn render(
        &mut self,
        modal: bool,
        window: &mut Window,
        cx: &mut Context<NyOverlayPlugin>,
    ) -> Option<Div> {
        if self.manager.is_empty() {
            return None;
        }
        let now = cx.background_executor().now();
        for (_, toast) in self.manager.advance(now, self.paused).removed {
            if let Some(dismiss) = toast.on_dismiss {
                window.defer(cx, dismiss);
            }
        }
        if self.manager.is_empty() {
            self.stack = ToastStackState::default();
            return None;
        }
        let metrics = ThemeManager::current(cx).metrics;
        let margin = metrics.spacing.md * 2.5;
        let width = metrics
            .toast_width
            .min((window.viewport_size().width - margin * 2.).max(px(0.)));
        let mut stack = ToastStack::new("nyui-notifications", self.stack.clone())
            .motion(toast_motion(cx))
            .focus_handle(self.focus.clone())
            .placement(Anchor::BottomRight)
            .w(width);
        for (id, toast, status) in self.manager.iter() {
            let id = id.clone();
            let revision = toast.revision;
            let key = ElementId::NamedInteger("nyui-toast".into(), revision);
            let body = (toast.build)().item(
                key.clone(),
                status,
                move |window, cx| dismiss(&id, Some(revision), window, cx),
                window,
                cx,
            );
            stack = stack.item(key, outline_element(body));
        }
        // 基座渲染时才刷新键盘焦点，先构建栈再决定是否暂停计时。
        let stack = div()
            .absolute()
            .right(margin)
            .bottom(margin)
            .child(stack.render(window, cx));
        self.paused = modal || self.stack.is_expanded();
        for (_, toast, status) in self.manager.iter() {
            toast
                .timer
                .borrow_mut()
                .sync(now, status == ToastTransitionStatus::Present && !self.paused, cx);
        }
        Some(stack)
    }
}

/// 将通知加入当前窗口右下方的栈。构建器可重复调用，相同 ID 替换旧通知并重新计时。
pub fn show_toast(window: &mut Window, cx: &mut App, build: impl Fn() -> Toast+'static) {
    let plugin = plugin(window, cx).expect("请在 nyui::init 后通过 nyui::open_window 创建窗口");
    let toast = build();
    plugin.update(cx, |host, cx| {
        let queue = &mut host.toasts;
        if queue.is_empty() {
            queue.manager = ToastManager::new(toast_motion(cx));
        }
        queue.revision = queue.revision.wrapping_add(1);
        queue.manager.push(
            toast.id,
            HostedToast {
                revision:   queue.revision,
                build:      Box::new(build),
                on_dismiss: toast.on_dismiss,
                timer:      RefCell::new(ToastTimer::new(toast.duration)),
            },
            ToastOptions {
                timeout: toast.duration,
            },
            cx.background_executor().now(),
        );
        cx.notify();
    });
}

fn dismiss(id: &ElementId, expected: Option<u64>, window: &mut Window, cx: &mut App) -> bool {
    let Some(plugin) = plugin(window, cx) else {
        return false;
    };
    plugin.update(cx, |host, cx| {
        let manager = &mut host.toasts.manager;
        if let Some(revision) = expected
            && manager.get(id).is_none_or(|toast| toast.revision != revision)
        {
            return false;
        }
        let changed = manager.dismiss(id, cx.background_executor().now());
        if changed {
            cx.notify();
        }
        changed
    })
}

/// 启动指定通知的退场。已经退场或已卸载时返回 false。
pub fn dismiss_toast(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> bool {
    dismiss(&id.into(), None, window, cx)
}

/// 通知进入退场动画后，直到真正卸载前仍返回 true。
pub fn has_toast(id: impl Into<ElementId>, window: &Window, cx: &App) -> bool {
    plugin(window, cx).is_some_and(|plugin| plugin.read(cx).toasts.manager.get(&id.into()).is_some())
}
