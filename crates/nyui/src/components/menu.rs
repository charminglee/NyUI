use crate::gpui::prelude::FluentBuilder as _;
use crate::gpui::{
    AnyElement,
    App,
    BoxShadow,
    ElementId,
    InteractiveElement as _,
    IntoElement,
    ParentElement as _,
    Pixels,
    Point,
    RenderOnce,
    StatefulInteractiveElement as _,
    Styled as _,
    Window,
    anchored,
    base,
    deferred,
    div,
    px,
};
use crate::theme::{ResolvedTheme, ThemeManager};
use crate::tokens::Colors;

#[derive(IntoElement)]
pub struct ContextMenu {
    id:        ElementId,
    position:  Point<Pixels>,
    min_width: Pixels,
    content:   AnyElement,
    shadow:    bool,
    progress:  f32,
    exiting:   bool,
}

impl ContextMenu {
    pub fn new(
        id: impl Into<ElementId>,
        position: Point<Pixels>,
        min_width: impl Into<Pixels>,
        content: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            position,
            min_width: min_width.into(),
            content: content.into_any_element(),
            shadow: true,
            progress: 1.,
            exiting: false,
        }
    }

    pub fn shadow(mut self, enabled: bool) -> Self {
        self.shadow = enabled;
        self
    }

    pub fn progress(mut self, progress: f32, exiting: bool) -> Self {
        self.progress = progress;
        self.exiting = exiting;
        self
    }
}

impl RenderOnce for ContextMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let m = &theme.metrics;
        let viewport = window.viewport_size();
        let margin = m.spacing.md;
        let height = (viewport.height - (margin + m.spacing.xs + m.border) * 2.).max(px(0.));
        let width = (viewport.width - margin * 2.).max(px(0.));
        let content = div()
            .debug_selector(|| self.id.to_string())
            .id(self.id)
            .max_h(height)
            .overflow_y_scroll()
            .child(self.content);
        let surface = menu_surface(
            &theme,
            self.min_width.min(width),
            self.progress,
            self.exiting,
            self.shadow,
            content,
        )
        .max_w(width);
        deferred(
            anchored()
                .position(self.position)
                .snap_to_window_with_margin(margin)
                .child(surface),
        )
        .with_priority(base::POPUP_PRIORITY)
    }
}

pub fn popup_menu_surface(
    theme: &ResolvedTheme,
    min_width: impl Into<Pixels>,
    progress: f32,
    exiting: bool,
    content: impl IntoElement,
) -> crate::gpui::Div {
    menu_surface(theme, min_width.into(), progress, exiting, true, content)
}

fn menu_surface(
    theme: &ResolvedTheme,
    min_width: Pixels,
    progress: f32,
    exiting: bool,
    shadow: bool,
    content: impl IntoElement,
) -> crate::gpui::Div {
    let m = &theme.metrics;
    let c = &theme.colors;
    let alpha = progress.clamp(0., 1.);
    let lift = if exiting { m.spacing.xxs } else { m.spacing.xs };
    div()
        .occlude()
        .relative()
        .top(lift * (alpha - 1.))
        .opacity(alpha)
        .min_w(min_width)
        .py(m.spacing.xs)
        .bg(c.surface)
        .text_color(c.text)
        .border(m.border)
        .border_color(c.border)
        .rounded(m.radius.lg)
        .when(shadow, |menu| {
            menu.shadow(vec![
                BoxShadow::new(px(0.), m.spacing.xs, theme.elevation.menu_shadow).blur_radius(m.spacing.xl),
            ])
        })
        .child(content)
}

pub fn popup_menu_separator(colors: &Colors) -> crate::gpui::Div {
    div().my(px(4.)).h(px(1.)).w_full().bg(colors.rule)
}
