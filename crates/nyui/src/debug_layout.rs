use nyui_tokens::{Color, debug_layout_color};

use crate::components::ContextMenu;
use crate::gpui::{
    Anchored,
    AnyElement,
    App,
    BorderStyle,
    Bounds,
    Deferred,
    Element,
    ElementId,
    GlobalElementId,
    InspectorElementId,
    IntoElement,
    LayoutId,
    Pixels,
    Rgba,
    ViewElement,
    Window,
    outline,
    px,
    raw,
};

/// 保留 GPUI 的子元素构建方式，在线框模式下为每个子元素附加绘制步骤。
pub trait ParentElement {
    fn extend(&mut self, elements: impl IntoIterator<Item=AnyElement>);

    fn child(mut self, child: impl IntoElement) -> Self
    where
        Self: Sized,
    {
        self.extend(std::iter::once(child.into_any_element()));
        self
    }

    fn children(mut self, children: impl IntoIterator<Item=impl IntoElement>) -> Self
    where
        Self: Sized,
    {
        self.extend(children.into_iter().map(IntoElement::into_any_element));
        self
    }
}

impl<T: raw::ParentElement> ParentElement for T {
    fn extend(&mut self, elements: impl IntoIterator<Item=AnyElement>) {
        if let Some(color) = debug_layout_color() {
            raw::ParentElement::extend(self, elements.into_iter().map(|el| Wireframe::wrap(el, color)));
        } else {
            raw::ParentElement::extend(self, elements);
        }
    }
}

pub fn deferred(child: impl IntoElement) -> Deferred {
    raw::deferred(outline_element(child))
}

pub(crate) fn outline_element(element: impl IntoElement) -> AnyElement {
    let element = element.into_any_element();
    match debug_layout_color() {
        Some(color) => Wireframe::wrap(element, color),
        None => element,
    }
}

struct Wireframe {
    child: AnyElement,
    color: Color,
}

impl Wireframe {
    fn wrap(mut element: AnyElement, color: Color) -> AnyElement {
        // 锚点和延迟绘制占位符的布局位置与最终显示位置不同，只标出实际内容。
        if element.downcast_mut::<Self>().is_some()
            || element.downcast_mut::<Anchored>().is_some()
            || element.downcast_mut::<Deferred>().is_some()
            || element.downcast_mut::<ViewElement<ContextMenu>>().is_some()
        {
            return element;
        }
        Self { child: element, color }.into_any()
    }
}

impl Element for Wireframe {
    type PrepaintState = ();
    type RequestLayoutState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
        if !bounds.is_empty() {
            let [r, g, b, a] = self.color.to_rgba_f32();
            let mut frame = outline(bounds, Rgba { r, g, b, a }, BorderStyle::Solid);
            frame.border_widths = (px(1.) / window.scale_factor()).into();
            window.paint_quad(frame);
        }
    }
}
