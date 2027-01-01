mod toast;

use std::rc::Rc;

pub use toast::{dismiss_toast, has_toast, show_toast};

use crate::components::{Button, ButtonVariant, Dialog};
use crate::gpui::base::{POPUP_PRIORITY, Root, RootPlugin};
use crate::gpui::{
    AnyElement,
    App,
    ClickEvent,
    Context,
    ElementId,
    Entity,
    FocusHandle,
    InteractiveElement,
    IntoElement,
    ParentElement,
    Render,
    SharedString,
    Styled as _,
    Window,
    deferred,
    div,
};
use crate::motion::presence_pair;
use crate::theme::ThemeManager;
use crate::{debug_layout, strings};

type BuildDialog = dyn Fn(&FocusHandle, &mut Window, &mut App) -> Dialog;

struct HostedDialog {
    build:    Box<BuildDialog>,
    focus:    FocusHandle,
    previous: Option<FocusHandle>,
    exiting:  bool,
}

pub struct NyOverlayPlugin {
    toasts:  toast::Notifications,
    dialogs: Vec<HostedDialog>,
}

impl NyOverlayPlugin {
    pub(crate) fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            toasts:  toast::Notifications::new(cx),
            dialogs: Vec::new(),
        }
    }

    fn pop(&mut self, window: &mut Window, cx: &mut App) {
        let Some(dialog) = self.dialogs.pop() else {
            return;
        };
        if dialog.focus.is_focused(window) || dialog.focus.contains_focused(window, cx) || window.focused(cx).is_none()
        {
            match dialog.previous {
                Some(focus) => focus.focus(window, cx),
                None => window.blur(cx),
            }
        }
    }
}

impl RootPlugin for NyOverlayPlugin {
    fn decorate(&self, surface: AnyElement, _: &Root, _: &mut Window, _: &mut App) -> impl IntoElement {
        debug_layout::outline_element(surface)
    }

    fn has_open_layers(&self, _: &App) -> bool {
        !self.dialogs.is_empty() || !self.toasts.is_empty()
    }
}

impl Render for NyOverlayPlugin {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut progress = Vec::with_capacity(self.dialogs.len());
        for dialog in &self.dialogs {
            let sample = presence_pair(
                (ElementId::from(&dialog.focus), "dialog"),
                !dialog.exiting,
                ThemeManager::current(cx).motion.dialog.clone(),
                window,
                cx,
            );
            if !sample.should_render() {
                break;
            }
            progress.push(sample.progress);
        }
        if progress.len() < self.dialogs.len() {
            self.pop(window, cx);
        }
        let mut root = div()
            .absolute()
            .inset_0()
            .children(self.toasts.render(!self.dialogs.is_empty(), window, cx));
        for (index, (dialog, opacity)) in self.dialogs.iter().zip(progress).enumerate() {
            let focus = dialog.focus.clone();
            let topmost = index + 1 == self.dialogs.len();
            let content = (dialog.build)(&focus, window, cx);
            // 同一业务 ID 连续打开时，旧弹窗的按下状态不能延续到新弹窗。
            root = root.child(div().id(&focus).child(content.hosted(
                focus.clone(),
                index,
                topmost,
                opacity,
                move |window, cx| close(window, cx, Some(&focus)),
            )));
        }
        guard_layers(root, self.dialogs.last().is_some_and(|dialog| dialog.exiting))
    }
}

/// 调用方按绘制顺序挂载所有浮层后，用最上层的退场状态保护整棵树。
pub fn guard_layers<E: ParentElement+InteractiveElement>(root: E, exiting: bool) -> E {
    if !exiting {
        return root;
    }
    // 弹窗和菜单延迟绘制，普通的绝对定位遮罩无法挡住它们。
    let shield = div()
        .absolute()
        .inset_0()
        .occlude()
        .capture_any_mouse_down(|_, window, cx| {
            window.prevent_default();
            cx.stop_propagation();
        })
        .capture_any_mouse_up(|_, window, cx| {
            window.prevent_default();
            cx.stop_propagation();
        })
        .on_scroll(|_, _, cx| cx.stop_propagation());
    root.capture_key_down(|_, window, cx| {
        window.prevent_default();
        cx.stop_propagation();
    })
    .capture_key_up(|_, window, cx| {
        window.prevent_default();
        cx.stop_propagation();
    })
    .child(deferred(shield).with_priority(POPUP_PRIORITY + 1))
}

fn plugin(window: &Window, cx: &App) -> Option<Entity<NyOverlayPlugin>> {
    window.root::<Root>().flatten()?.read(cx).plugin()
}

fn show(window: &mut Window, cx: &mut App, push: bool, build: Box<BuildDialog>) {
    let plugin = plugin(window, cx).expect("请在 nyui::init 后通过 nyui::open_window 创建窗口");
    plugin.update(cx, |host, cx| {
        let previous = if (!push || host.dialogs.last().is_some_and(|d| d.exiting))
            && let Some(dialog) = host.dialogs.pop()
        {
            dialog.previous
        } else {
            window.focused(cx)
        };
        let focus = cx.focus_handle();
        window.release_pointer();
        focus.focus(window, cx);
        host.dialogs.push(HostedDialog {
            build,
            focus,
            previous,
            exiting: false,
        });
        cx.notify();
    });
}

fn close(window: &mut Window, cx: &mut App, expected: Option<&FocusHandle>) -> bool {
    let Some(plugin) = plugin(window, cx) else {
        return false;
    };
    plugin.update(cx, |host, cx| {
        let Some(dialog) = host.dialogs.last_mut() else {
            return false;
        };
        if dialog.exiting || expected.is_some_and(|focus| focus != &dialog.focus) {
            return false;
        }
        if cx.reduce_motion() || ThemeManager::current(cx).motion.dialog.exit.duration.is_zero() {
            host.pop(window, cx);
        } else {
            dialog.exiting = true;
        }
        cx.notify();
        true
    })
}

pub fn has_dialog(window: &Window, cx: &App) -> bool {
    plugin(window, cx).is_some_and(|plugin| plugin.read(cx).dialogs.iter().any(|dialog| !dialog.exiting))
}

/// 程序主动关闭顶层弹窗，不触发用户的取消或确认回调。
pub fn close_dialog(window: &mut Window, cx: &mut App) {
    close(window, cx, None);
}

/// 替换当前窗口的顶层弹窗。每帧重新构建内容，自定义操作可调用 `close_dialog` 关闭。
pub fn open_dialog(window: &mut Window, cx: &mut App, build: impl Fn(&mut Window, &mut App) -> Dialog+'static) {
    show(window, cx, false, Box::new(move |_, window, cx| build(window, cx)));
}

/// 在现有弹窗上打开新一层，关闭后恢复下层焦点。
pub fn push_dialog(window: &mut Window, cx: &mut App, build: impl Fn(&mut Window, &mut App) -> Dialog+'static) {
    show(window, cx, true, Box::new(move |_, window, cx| build(window, cx)));
}

/// 仅在激活确定按钮时执行回调，调用前已关闭弹窗。
pub fn confirm(
    id: impl Into<ElementId>,
    title: impl Into<SharedString>,
    message: impl Into<SharedString>,
    window: &mut Window,
    cx: &mut App,
    on_confirm: impl Fn(&ClickEvent, &mut Window, &mut App)+'static,
) {
    let id = id.into();
    let title = title.into();
    let message = message.into();
    let on_confirm = Rc::new(on_confirm);
    show(
        window,
        cx,
        false,
        Box::new(move |focus, _, cx| {
            let labels = strings(cx);
            let cancel = focus.clone();
            let accept = focus.clone();
            let on_confirm = on_confirm.clone();
            Dialog::new(id.clone(), title.clone())
                .description(message.clone())
                .action(
                    Button::new((id.clone(), "cancel"))
                        .label(labels.cancel.clone())
                        .on_click(move |_, window, cx| {
                            close(window, cx, Some(&cancel));
                        }),
                )
                .action(
                    Button::new((id.clone(), "confirm"))
                        .label(labels.confirm.clone())
                        .variant(ButtonVariant::Primary)
                        .on_click(move |event, window, cx| {
                            if close(window, cx, Some(&accept)) {
                                on_confirm(event, window, cx);
                            }
                        }),
                )
        }),
    );
}
