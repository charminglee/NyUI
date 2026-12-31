use super::select::{dismiss_select, has_mounted_select};
use crate::gpui::base::History;
use crate::gpui::base::actions::Cancel;
use crate::gpui::{
    App,
    ElementId,
    FocusHandle,
    InteractiveElement as _,
    IntoElement,
    MouseButton,
    MouseDownEvent,
    NavigationDirection,
    RenderOnce,
    Styled as _,
    Window,
    canvas,
    div,
};

type OnNavigate<T> = Box<dyn Fn(&T, &mut Window, &mut App)>;
type Available<T> = Box<dyn Fn(&T, &App) -> bool>;

/// 作为窗口根布局的第一个子项持续挂载。历史按窗口与 ID 保存，页面值可包含子页或选中项。
/// 每次渲染记录当前页。回放时，回调应切换到目标页并通知视图刷新。
#[derive(IntoElement)]
pub struct MouseNavigation<T: Clone+PartialEq+'static> {
    id:        ElementId,
    current:   T,
    navigate:  OnNavigate<T>,
    available: Option<Available<T>>,
}

impl<T: Clone+PartialEq+'static> MouseNavigation<T> {
    pub fn new(id: impl Into<ElementId>, current: T, navigate: impl Fn(&T, &mut Window, &mut App)+'static) -> Self {
        Self {
            id: id.into(),
            current,
            navigate: Box::new(navigate),
            available: None,
        }
    }

    /// 回放时从历史中移除已失效的目标，例如被删除的分类。
    pub fn available(mut self, available: impl Fn(&T, &App) -> bool+'static) -> Self {
        self.available = Some(Box::new(available));
        self
    }
}

impl<T: Clone+PartialEq+'static> RenderOnce for MouseNavigation<T> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let history = window.use_keyed_state(self.id, cx, |_, _| History::<T>::new());
        if history.read(cx).current() != Some(&self.current) {
            history.update(cx, |history, _| history.push(self.current));
        }
        on_mouse_navigation(move |direction, window, cx| {
            let target = history.update(cx, |history, cx| {
                let current = history.current()?.clone();
                if let Some(available) = &self.available {
                    history.retain(|page| *page == current || available(page, cx));
                }
                loop {
                    let page = match direction {
                        NavigationDirection::Back => history.back(),
                        NavigationDirection::Forward => history.forward(),
                    }?;
                    if page != current {
                        return Some(page);
                    }
                }
            });
            if let Some(target) = target {
                (self.navigate)(&target, window, cx);
            }
        })
    }
}

/// 自行管理历史时，将此监听器放在窗口内容之前，让前景控件先处理侧键。
pub fn on_mouse_navigation(navigate: impl Fn(&NavigationDirection, &mut Window, &mut App)+'static) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |_, _, window, _| {
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                let MouseButton::Navigate(direction) = event.button else {
                    return;
                };
                if phase.capture() {
                    window.prevent_default();
                    if has_mounted_select(window.window_handle().window_id(), cx) {
                        if direction == NavigationDirection::Back {
                            dismiss_select(window, cx);
                        }
                        cx.stop_propagation();
                    }
                    return;
                }
                navigate(&direction, window, cx);
                cx.stop_propagation();
            });
        },
    )
    .absolute()
}

/// 用于向 GPUI 转发鼠标事件的网页，放在 WebView 同尺寸容器的最后。原生子窗口自行处理侧键。
pub fn webview_navigation(navigate: impl Fn(&NavigationDirection, &mut Window, &mut App)+'static) -> impl IntoElement {
    div().absolute().inset_0().on_any_mouse_down(move |event, window, cx| {
        if let MouseButton::Navigate(direction) = event.button {
            window.prevent_default();
            navigate(&direction, window, cx);
            cx.stop_propagation();
        }
    })
}

pub(super) fn modal_navigation(focus: FocusHandle) -> impl IntoElement {
    on_mouse_navigation(move |direction, window, cx| {
        if *direction == NavigationDirection::Back {
            focus.dispatch_action(&Cancel, window, cx);
        }
    })
}
