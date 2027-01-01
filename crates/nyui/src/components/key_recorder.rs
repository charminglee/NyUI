use std::rc::Rc;

use crate::gpui::base::StyledExt as _;
use crate::gpui::{
    AnyElement,
    App,
    ElementId,
    FocusHandle,
    InteractiveElement as _,
    IntoElement,
    Keystroke,
    Modifiers,
    MouseButton,
    ParentElement,
    Pixels,
    RenderOnce,
    SharedString,
    StatefulInteractiveElement as _,
    StyleRefinement,
    Styled,
    TestSupportExt as _,
    Window,
    div,
    px,
};
use crate::i18n::strings;
use crate::theme::ThemeManager;

/// 只报告获得焦点的录制区内的输入。按键映射、时间间隔和录制上限由宿主决定。
#[non_exhaustive]
pub enum RecorderEvent {
    KeyDown(Keystroke),
    KeyUp(Keystroke),
    Modifiers(Modifiers),
    MouseDown(MouseButton),
    MouseUp(MouseButton),
    Scroll(Pixels),
    Stop,
}

type OnInput = Rc<dyn Fn(&RecorderEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct KeyRecorder {
    id:       ElementId,
    focus:    FocusHandle,
    label:    Option<SharedString>,
    input:    OnInput,
    style:    StyleRefinement,
    children: Vec<AnyElement>,
}

impl KeyRecorder {
    pub fn new(
        id: impl Into<ElementId>,
        focus: &FocusHandle,
        input: impl Fn(&RecorderEvent, &mut Window, &mut App)+'static,
    ) -> Self {
        Self {
            id:       id.into(),
            focus:    focus.clone(),
            label:    None,
            input:    Rc::new(input),
            style:    StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl Styled for KeyRecorder {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl crate::gpui::raw::ParentElement for KeyRecorder {
    fn extend(&mut self, elements: impl IntoIterator<Item=AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for KeyRecorder {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let focus = self.focus.clone();
        let send = move |event, window: &mut Window, cx: &mut App| {
            if focus.is_focused(window) {
                cx.stop_propagation();
                (self.input)(&event, window, cx);
            }
        };
        div()
            .debug_selector(|| self.id.to_string())
            .id(self.id)
            .test_support()
            .track_focus(&self.focus)
            .role(crate::gpui::Role::Group)
            .aria_label(self.label.unwrap_or_else(|| strings(cx).record_input.clone()))
            .w_full()
            .bg(theme.colors.surface_muted)
            .rounded(theme.metrics.radius.md)
            .flex()
            .items_center()
            .justify_center()
            .refine_style(&self.style)
            .children(self.children)
            .on_key_down({
                let send = send.clone();
                move |e, window, cx| {
                    if e.keystroke.key == "escape" {
                        window.prevent_default();
                        send(RecorderEvent::Stop, window, cx);
                    } else if !e.is_held {
                        send(RecorderEvent::KeyDown(e.keystroke.clone()), window, cx);
                    } else {
                        cx.stop_propagation();
                    }
                }
            })
            .on_key_up({
                let send = send.clone();
                move |e, window, cx| send(RecorderEvent::KeyUp(e.keystroke.clone()), window, cx)
            })
            .on_modifiers_changed({
                let send = send.clone();
                move |e, window, cx| send(RecorderEvent::Modifiers(e.modifiers), window, cx)
            })
            .on_any_mouse_down({
                let send = send.clone();
                move |e, window, cx| {
                    if self.focus.is_focused(window) {
                        window.prevent_default();
                        send(RecorderEvent::MouseDown(e.button), window, cx);
                    }
                }
            })
            .capture_any_mouse_up({
                let send = send.clone();
                move |e, window, cx| send(RecorderEvent::MouseUp(e.button), window, cx)
            })
            .on_scroll(move |e, window, cx| {
                let y = e.delta.pixel_delta(px(1.)).y;
                if y != px(0.) {
                    send(RecorderEvent::Scroll(y), window, cx);
                }
            })
    }
}
