use crate::components::Toast;
use crate::components::toast::toast_motion;
use crate::gpui::base::{RootPlugin, ToastManager};
use crate::gpui::{App, Context, ElementId, Empty, IntoElement, Render, Window};

pub struct NyOverlayPlugin {
    pub toasts: ToastManager<ElementId, Toast>,
}

impl NyOverlayPlugin {
    pub(crate) fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            toasts: ToastManager::new(toast_motion(cx)),
        }
    }
}

impl RootPlugin for NyOverlayPlugin {
    fn has_open_layers(&self, _: &App) -> bool {
        !self.toasts.is_empty()
    }
}

impl Render for NyOverlayPlugin {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}
