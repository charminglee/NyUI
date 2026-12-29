use std::rc::Rc;

use crate::components::toast::toast_motion;
use crate::components::{Button, ButtonVariant, Dialog, Toast};
use crate::gpui::base::{Root, RootPlugin, ToastManager};
use crate::gpui::{
    App,
    ClickEvent,
    Context,
    ElementId,
    Empty,
    Entity,
    FocusHandle,
    InteractiveElement as _,
    IntoElement,
    ParentElement as _,
    Render,
    SharedString,
    Window,
    div,
};
use crate::strings;

type BuildDialog = dyn Fn(&FocusHandle, &mut Window, &mut App) -> Dialog;

struct HostedDialog {
    build:    Box<BuildDialog>,
    focus:    FocusHandle,
    previous: Option<FocusHandle>,
}

pub struct NyOverlayPlugin {
    pub toasts: ToastManager<ElementId, Toast>,
    dialog:     Option<HostedDialog>,
}

impl NyOverlayPlugin {
    pub(crate) fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            toasts: ToastManager::new(toast_motion(cx)),
            dialog: None,
        }
    }
}

impl RootPlugin for NyOverlayPlugin {
    fn has_open_layers(&self, _: &App) -> bool {
        self.dialog.is_some() || !self.toasts.is_empty()
    }
}

impl Render for NyOverlayPlugin {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(dialog) = &self.dialog else {
            return Empty.into_any_element();
        };
        let focus = dialog.focus.clone();
        // 同一业务 ID 连续打开时，旧弹窗的按下状态不能延续到新弹窗。
        div()
            .id(&focus)
            .child(
                (dialog.build)(&focus, window, cx)
                    .hosted(focus.clone(), move |window, cx| close(window, cx, Some(&focus))),
            )
            .into_any_element()
    }
}

fn plugin(window: &Window, cx: &App) -> Option<Entity<NyOverlayPlugin>> {
    window.root::<Root>().flatten()?.read(cx).plugin()
}

fn show(window: &mut Window, cx: &mut App, build: Box<BuildDialog>) {
    let plugin = plugin(window, cx).expect("请在 nyui::init 后通过 nyui::open_window 创建窗口");
    plugin.update(cx, |host, cx| {
        let previous = match host.dialog.take() {
            Some(dialog) => dialog.previous,
            None => window.focused(cx),
        };
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        host.dialog = Some(HostedDialog { build, focus, previous });
        cx.notify();
    });
}

fn close(window: &mut Window, cx: &mut App, expected: Option<&FocusHandle>) -> bool {
    let Some(plugin) = plugin(window, cx) else {
        return false;
    };
    plugin.update(cx, |host, cx| {
        let Some(dialog) = host
            .dialog
            .take_if(|dialog| expected.is_none_or(|focus| focus == &dialog.focus))
        else {
            return false;
        };
        if dialog.focus.is_focused(window) || dialog.focus.contains_focused(window, cx) || window.focused(cx).is_none()
        {
            match dialog.previous {
                Some(focus) => focus.focus(window, cx),
                None => window.blur(cx),
            }
        }
        cx.notify();
        true
    })
}

pub fn has_dialog(window: &Window, cx: &App) -> bool {
    plugin(window, cx).is_some_and(|plugin| plugin.read(cx).dialog.is_some())
}

/// 程序主动关闭弹窗，不触发用户的取消或确认回调。
pub fn close_dialog(window: &mut Window, cx: &mut App) {
    close(window, cx, None);
}

/// 替换当前窗口的弹窗。每帧重新构建内容，自定义操作可调用 `close_dialog` 关闭。
pub fn open_dialog(window: &mut Window, cx: &mut App, build: impl Fn(&mut Window, &mut App) -> Dialog+'static) {
    show(window, cx, Box::new(move |_, window, cx| build(window, cx)));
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
