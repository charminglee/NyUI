use std::cell::Cell;
use std::rc::Rc;

use crate::gpui::base::{
    InteractiveElementExt as _,
    ResizableState,
    ResizeHandleState,
    h_resizable,
    resizable_panel,
    v_resizable,
};
use crate::gpui::prelude::FluentBuilder as _;
use crate::gpui::{
    AnyElement,
    App,
    Axis,
    ElementId,
    InteractiveElement as _,
    IntoElement,
    ParentElement as _,
    Pixels,
    RenderOnce,
    Styled as _,
    Window,
    div,
    px,
};
use crate::theme::ThemeManager;

type OnResize = Rc<dyn Fn(&Pixels, &mut Window, &mut App)>;

#[derive(Default)]
struct PaneSize {
    initial:   Cell<Option<Pixels>>,
    preferred: Cell<Option<Pixels>>,
    applied:   Cell<Option<Pixels>>,
}

#[derive(IntoElement)]
pub struct SplitPane {
    id:        ElementId,
    axis:      Axis,
    first:     AnyElement,
    second:    AnyElement,
    preferred: Option<Pixels>,
    minimums:  [Pixels; 2],
    first_max: Pixels,
    edge:      bool,
    reset:     Option<Pixels>,
    on_resize: Option<OnResize>,
}

impl SplitPane {
    pub fn horizontal(id: impl Into<ElementId>, first: impl IntoElement, second: impl IntoElement) -> Self {
        Self {
            id:        id.into(),
            axis:      Axis::Horizontal,
            first:     first.into_any_element(),
            second:    second.into_any_element(),
            preferred: None,
            minimums:  [px(48.0); 2],
            first_max: Pixels::MAX,
            edge:      false,
            reset:     None,
            on_resize: None,
        }
    }

    pub fn vertical(id: impl Into<ElementId>, first: impl IntoElement, second: impl IntoElement) -> Self {
        Self {
            axis: Axis::Vertical,
            ..Self::horizontal(id, first, second)
        }
    }

    pub fn first_size(mut self, size: Pixels) -> Self {
        self.preferred = Some(size);
        self
    }

    pub fn minimums(mut self, first: Pixels, second: Pixels) -> Self {
        self.minimums = [first, second];
        self
    }

    pub fn first_max(mut self, maximum: Pixels) -> Self {
        self.first_max = maximum;
        self
    }

    pub fn edge_divider(mut self) -> Self {
        self.edge = true;
        self
    }

    pub fn reset_size(mut self, size: Pixels) -> Self {
        self.reset = Some(size);
        self
    }

    pub fn on_resize(mut self, callback: impl Fn(&Pixels, &mut Window, &mut App)+'static) -> Self {
        self.on_resize = Some(Rc::new(callback));
        self
    }
}

impl RenderOnce for SplitPane {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let state = window.use_keyed_state((self.id.clone(), "layout"), cx, |_, _| ResizableState::default());
        let sizes = window.use_keyed_state((self.id.clone(), "sizes"), cx, |_, _| PaneSize::default());
        let horizontal = self.axis == Axis::Horizontal;
        let measured = state.read(cx).container_size();
        let span = if measured > px(0.0) {
            measured
        } else if horizontal {
            window.viewport_size().width
        } else {
            window.viewport_size().height
        };
        let gap = if self.edge {
            px(0.0)
        } else {
            theme.metrics.spacing.md.min(span * 0.25)
        };
        let available = span - gap * 2.0;
        let [a, b] = self.minimums.map(|v| {
            if v.as_f32().is_finite() {
                v.max(px(0.0))
            } else {
                px(0.0)
            }
        });
        // 窄容器等比例压缩两侧下限，单独保留用户希望恢复的尺寸。
        let shrink = (available / (a + b).max(px(1.0))).min(1.0);
        let first_min = a * shrink + gap;
        let second_min = b * shrink + gap;
        let first_max = (span - second_min).min(self.first_max + gap).max(first_min);
        let initial = self.preferred.filter(|n| n.as_f32().is_finite() && *n >= px(0.0));
        let size = sizes.read(cx);
        if size.initial.replace(initial) != initial {
            size.preferred.set(initial);
        }
        let first_size = (size.preferred.get().unwrap_or(available * 0.5) + gap).clamp(first_min, first_max);
        if !state.read(cx).is_resizing()
            && size.applied.replace(Some(first_size)) != Some(first_size)
            && !state.read(cx).sizes().is_empty()
        {
            state.update(cx, |state, _| state.clear());
        }
        let pane = |first: bool, content: AnyElement| {
            div()
                .size_full()
                .min_w_0()
                .min_h_0()
                .overflow_hidden()
                .flex()
                .when(horizontal && first, |el| el.pr(gap))
                .when(horizontal && !first, |el| el.pl(gap))
                .when(!horizontal && first, |el| el.pb(gap))
                .when(!horizontal && !first, |el| el.pt(gap))
                .child(content)
        };
        let group_id = (self.id.clone(), "panels");
        let group = if horizontal {
            h_resizable(group_id)
        } else {
            v_resizable(group_id)
        };
        let divider_id = ElementId::from((self.id.clone(), if self.edge { "edge-divider" } else { "divider" }));
        let reset = self.reset.filter(|n| n.as_f32().is_finite() && *n >= px(0.0));
        let commit = move |size: Pixels, window: &mut Window, cx: &mut App| {
            sizes.update(cx, |sizes, cx| {
                sizes.preferred.set(Some(size));
                cx.notify();
            });
            if let Some(callback) = &self.on_resize {
                callback(&size, window, cx);
            }
        };
        let reset_callback = commit.clone();
        let group = group
            .with_handle_appearance(Rc::new(move |handle, _, _| {
                let active = handle.state() != ResizeHandleState::Idle;
                let thickness = theme.metrics.border * if active { 3.0 } else { 1.0 };
                let line = div()
                    .when(horizontal, |el| el.h_full().w(thickness))
                    .when(!horizontal, |el| el.w_full().h(thickness))
                    .when(active, |el| el.bg(theme.colors.accent))
                    .when(!active && !self.edge, |el| el.bg(theme.colors.rule));
                let divider = div()
                    .debug_selector(|| divider_id.to_string())
                    .id(divider_id.clone())
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(line)
                    .when_some(reset, |el, size| {
                        let callback = reset_callback.clone();
                        el.on_double_click(move |_, window, cx| callback(size, window, cx))
                    });
                Some(divider.into_any_element())
            }))
            .with_state(&state)
            .child(
                resizable_panel()
                    .size(first_size)
                    .fixed()
                    .size_range(first_min..first_max)
                    .child(pane(true, self.first)),
            )
            .child(
                resizable_panel()
                    .size_range(second_min..Pixels::MAX)
                    .child(pane(false, self.second)),
            )
            .on_resize(move |state, window, cx| {
                if let Some(&size) = state.read(cx).sizes().first()
                    && size != first_size
                {
                    commit((size - gap).max(px(0.0)), window, cx);
                }
            });
        div()
            .debug_selector(|| self.id.to_string())
            .id(self.id)
            .size_full()
            .min_w_0()
            .min_h_0()
            .overflow_hidden()
            .child(group)
    }
}
