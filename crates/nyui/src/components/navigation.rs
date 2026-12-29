use crate::components::{IconSource, Surface};
use crate::gpui::base::Button;
use crate::gpui::prelude::FluentBuilder as _;
use crate::gpui::{
    AnyElement,
    App,
    Bounds,
    ClickEvent,
    ElementId,
    FontWeight,
    InteractiveElement as _,
    IntoElement,
    ParentElement as _,
    Pixels,
    RenderOnce,
    SharedString,
    StatefulInteractiveElement as _,
    Styled as _,
    Window,
    canvas,
    div,
    fill,
    point,
    px,
    size,
};
use crate::motion::NavHighlightState;
use crate::theme::ThemeManager;

type OnSelect = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct NavigationItem {
    id:          SharedString,
    label:       SharedString,
    label_style: Option<(Pixels, FontWeight)>,
    surface:     Surface,
    icon:        Option<IconSource>,
    icon_size:   Option<Pixels>,
    number:      Option<usize>,
    count:       Option<usize>,
    selected:    bool,
    disabled:    bool,
    background:  Option<AnyElement>,
    sliding:     bool,
    on_select:   Option<OnSelect>,
}

impl NavigationItem {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id:          id.into(),
            label:       label.into(),
            label_style: None,
            surface:     Surface::Panel,
            icon:        None,
            icon_size:   None,
            number:      None,
            count:       None,
            selected:    false,
            disabled:    false,
            background:  None,
            sliding:     false,
            on_select:   None,
        }
    }

    pub fn surface(mut self, surface: Surface) -> Self {
        self.surface = surface;
        self
    }

    /// 固定名称的字号与字重，使选中状态不再改变名称和计数的字重。
    pub fn label_style(mut self, size: Pixels, weight: FontWeight) -> Self {
        self.label_style = Some((size, weight));
        self
    }

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn icon_size(mut self, size: Pixels) -> Self {
        self.icon_size = Some(size);
        self
    }

    pub fn number(mut self, number: usize) -> Self {
        self.number = Some(number);
        self
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn background_layer(mut self, layer: impl IntoElement) -> Self {
        self.background = Some(layer.into_any_element());
        self
    }

    pub fn on_select(mut self, callback: impl Fn(&ClickEvent, &mut Window, &mut App)+'static) -> Self {
        self.on_select = Some(Box::new(callback));
        self
    }
}

impl RenderOnce for NavigationItem {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let (c, m, ty, e) = (&theme.colors, &theme.metrics, &theme.typography, &theme.elevation);
        let (text, hover, pressed, focus, opacity, highlight) = match self.surface {
            Surface::Panel => (
                if self.selected { c.on_highlight } else { c.text },
                c.surface_hover,
                c.surface_pressed,
                c.focus,
                e.disabled_opacity,
                c.highlight,
            ),
            Surface::Inverse => (
                if self.selected && self.background.is_none() {
                    c.on_accent
                } else {
                    c.on_inverse
                },
                c.inverse_hover,
                c.inverse_pressed,
                c.on_inverse,
                e.inverse_disabled_opacity,
                c.accent,
            ),
        };
        let row = div()
            .relative()
            .flex()
            .size_full()
            .items_center()
            .gap(m.spacing.md)
            .px(m.padding)
            .when_some(self.number, |el, number| {
                el.child(
                    div()
                        .font_family(ty.mono_family.clone())
                        .text_size(ty.caption.size)
                        .child(format!("{number:02}")),
                )
            })
            .when_some(self.icon, |el, icon| {
                el.child(icon.render(self.icon_size.unwrap_or(m.icon_size), text))
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .when_some(self.label_style, |el, (size, weight)| {
                        el.text_size(size).font_weight(weight)
                    })
                    .child(self.label.clone()),
            )
            .when_some(self.count, |el, count| {
                el.child(div().text_size(ty.label.size).child(count.to_string()))
            });
        Button::new(self.id.clone())
            .debug_selector(|| self.id.to_string())
            .accessibility_label(self.label)
            .aria_selected(self.selected)
            .selected(self.selected)
            .disabled(self.disabled)
            .relative()
            .h(m.nav_item_height)
            .w_full()
            .flex_shrink_0()
            .rounded(m.radius.md)
            .text_size(ty.body.size)
            .line_height(ty.body.line_height)
            .font_weight(
                if self.selected && self.label_style.is_none() {
                    ty.subtitle.weight
                } else {
                    ty.body.weight
                },
            )
            .text_color(text)
            .focus_visible(|s| s.shadow(m.focus_ring(focus)))
            .when(self.disabled, |el| el.opacity(opacity))
            .when(!self.disabled, |el| el.cursor_pointer().active(|s| s.bg(pressed)))
            .when(!self.selected, |el| el.hover(|s| s.bg(hover)))
            .when(self.selected && !self.sliding && self.background.is_none(), |el| {
                el.bg(highlight)
            })
            .when_some(self.on_select, |el, callback| el.on_click(callback))
            .when_some(self.background, |el, layer| {
                el.child(div().absolute().inset_0().child(layer))
            })
            .child(row)
    }
}

#[derive(IntoElement)]
pub struct NavList {
    id:     ElementId,
    active: Option<SharedString>,
    items:  Vec<NavigationItem>,
}

impl NavList {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id:     id.into(),
            active: None,
            items:  Vec::new(),
        }
    }

    pub fn active_key(mut self, key: Option<SharedString>) -> Self {
        self.active = key;
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item=NavigationItem>) -> Self {
        self.items.extend(items);
        self
    }
}

impl RenderOnce for NavList {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let m = &theme.metrics;
        let height = m.nav_item_height;
        let gap = m.spacing.xs;
        let radius = m.radius.md;
        let mut list = div()
            .debug_selector(|| self.id.to_string())
            .id(self.id.clone())
            .relative()
            .w_full()
            .flex()
            .flex_col()
            .gap(gap);
        if let Some(active) = self.active {
            for item in &mut self.items {
                item.selected = item.id == active;
            }
        }
        if let Some((index, item)) = self.items.iter_mut().enumerate().find(|(_, item)| item.selected)
            && item.background.is_none()
        {
            item.sliding = true;
            let color = match item.surface {
                Surface::Panel => theme.colors.highlight,
                Surface::Inverse => theme.colors.accent,
            };
            let state = window.use_keyed_state((self.id, "highlight"), cx, |_, _| NavHighlightState::default());
            let slide = theme.motion.slide.transition();
            list = list.child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, cx| {
                        // 始终在列表局部坐标内补间，滚动和窗口移动不参与滑块动画。
                        let target = Bounds::new(
                            point(px(0.0), (height + gap) * index as f32),
                            size(bounds.size.width, height),
                        );
                        let mut rect = state.read(cx).clone().sample(target, slide, window, cx).value;
                        rect.origin += bounds.origin;
                        window.paint_quad(fill(rect, color).corner_radii(radius));
                    },
                )
                .absolute()
                .inset_0(),
            );
        }
        list.children(self.items)
    }
}
