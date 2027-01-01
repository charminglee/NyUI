use crate::gpui::base::{Scrollbar, ScrollbarAxis};
use crate::gpui::{
    AnyElement,
    App,
    Div,
    ElementId,
    InteractiveElement as _,
    IntoElement,
    ParentElement,
    RenderOnce,
    ScrollHandle,
    StatefulInteractiveElement as _,
    StyleRefinement,
    Styled,
    Window,
    div,
    px,
};

#[derive(IntoElement)]
pub struct ScrollArea {
    id:       ElementId,
    axis:     ScrollbarAxis,
    handle:   Option<ScrollHandle>,
    frame:    Div,
    viewport: Div,
}

impl ScrollArea {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id:       id.into(),
            axis:     ScrollbarAxis::Vertical,
            handle:   None,
            frame:    div().relative().size_full().min_h_0().min_w_0(),
            viewport: div().size_full().overflow_hidden(),
        }
    }

    pub fn axis(mut self, axis: ScrollbarAxis) -> Self {
        self.axis = axis;
        self
    }

    pub fn track_scroll(mut self, handle: &ScrollHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }
}

impl Styled for ScrollArea {
    fn style(&mut self) -> &mut StyleRefinement {
        self.frame.style()
    }
}

impl crate::gpui::raw::ParentElement for ScrollArea {
    fn extend(&mut self, elements: impl IntoIterator<Item=AnyElement>) {
        crate::gpui::raw::ParentElement::extend(&mut self.viewport, elements);
    }
}

impl RenderOnce for ScrollArea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let handle = self.handle.unwrap_or_else(|| {
            window
                .use_keyed_state((self.id.clone(), "scroll"), cx, |_, _| ScrollHandle::new())
                .read(cx)
                .clone()
        });
        let viewport = self
            .viewport
            .debug_selector(|| self.id.to_string())
            .id((self.id.clone(), "viewport"))
            .track_scroll(&handle);
        let viewport = match self.axis {
            ScrollbarAxis::Horizontal => viewport.overflow_x_scroll(),
            ScrollbarAxis::Vertical => viewport.overflow_y_scroll(),
            ScrollbarAxis::Both => viewport.overflow_scroll(),
        };
        let bar = Scrollbar::new(&handle).id((self.id.clone(), "bar")).axis(self.axis);
        let viewport = viewport.on_scroll(move |event, window, cx| {
            let max = handle.max_offset();
            let range = match self.axis {
                ScrollbarAxis::Horizontal => max.x,
                ScrollbarAxis::Vertical => max.y,
                ScrollbarAxis::Both => {
                    let delta = event.delta.pixel_delta(window.line_height());
                    if delta.x.abs() > delta.y.abs() { max.x } else { max.y }
                },
            };
            if range > px(0.) {
                cx.stop_propagation();
            }
        });
        self.frame.id(self.id).child(viewport).child(bar)
    }
}
