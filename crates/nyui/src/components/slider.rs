use super::input::InputFrame;
use super::{InputEvent, InputState};
pub use crate::gpui::base::ValueMapping;
use crate::gpui::base::input::Input;
use crate::gpui::base::slider::{Slider as BaseSlider, SliderIndicator, SliderThumb, SliderTrack};
pub use crate::gpui::base::slider::{SliderEvent, SliderState, SliderValue};
use crate::gpui::base::{LogicalStyledExt as _, TestTextExt as _};
use crate::gpui::prelude::FluentBuilder as _;
use crate::gpui::{
    App,
    AppContext as _,
    Context,
    Entity,
    EventEmitter,
    IntoElement,
    ParentElement as _,
    RenderOnce,
    SharedString,
    Styled as _,
    Window,
    div,
    relative,
};
use crate::theme::ThemeManager;

#[cfg(test)]
#[path = "../tests/components/slider.rs"]
mod tests;

#[derive(IntoElement)]
pub struct Slider {
    state:    Entity<SliderState>,
    label:    SharedString,
    disabled: bool,
}

impl Slider {
    pub fn new(state: &Entity<SliderState>, label: impl Into<SharedString>) -> Self {
        Self {
            state:    state.clone(),
            label:    label.into(),
            disabled: false,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let c = theme.colors;
        let m = &theme.metrics;
        let focus = window
            .use_keyed_state(("slider-focus", self.state.entity_id()), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let focused = focus.is_focused(window);
        let state = self.state.read(cx);
        let range = state.percentage();
        let diameter = m.control_height_sm * 0.5;
        let height = m.border * 4.;
        let thumb = |position, start| {
            SliderThumb::new(&self.state)
                .start(start)
                .disabled(self.disabled)
                .absolute()
                .inset_s(relative(position), cx)
                .ms(-diameter * 0.5, cx)
                .top((height - diameter) * 0.5)
                .size(diameter)
                .rounded_full()
                .bg(c.accent)
                .border(m.border * 2.)
                .border_color(c.canvas)
                .when(!start && focused && !self.disabled, |el| {
                    el.shadow(m.focus_ring(c.focus))
                })
        };
        BaseSlider::new(&self.state)
            .accessibility_label(self.label)
            .disabled(self.disabled)
            .when(!self.disabled || focused, |el| {
                el.track_focus(&focus.tab_stop(!self.disabled))
            })
            .w_full()
            .min_w_0()
            .px(diameter * 0.5)
            .when(self.disabled, |el| el.opacity(theme.elevation.disabled_opacity))
            .when(!self.disabled, |el| el.cursor_pointer())
            .child(
                SliderTrack::new(&self.state)
                    .disabled(self.disabled)
                    .flex()
                    .items_center()
                    .w_full()
                    .h(m.control_height_sm)
                    .child(
                        SliderIndicator::new(&self.state)
                            .relative()
                            .w_full()
                            .h(height)
                            .rounded_full()
                            .bg(c.control_track)
                            .when(state.value().is_range(), |el| {
                                el.child(
                                    div()
                                        .absolute()
                                        .h_full()
                                        .inset_s(relative(range.start), cx)
                                        .inset_e(relative(1. - range.end), cx)
                                        .bg(c.accent)
                                        .rounded_full(),
                                )
                                .child(thumb(range.start, true))
                            })
                            .child(thumb(range.end, false)),
                    ),
            )
    }
}

#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NumberSliderEvent {
    Change(f32),
    /// 松开滑块、键盘步进，或编辑框失焦并提交了新值。
    Release(f32),
    PressEnter(f32),
    Invalid,
}

pub struct NumberSliderState {
    slider:    Entity<SliderState>,
    input:     Entity<InputState>,
    committed: f32,
}

impl EventEmitter<NumberSliderEvent> for NumberSliderState {}

fn accepts(slider: &SliderState, value: f32) -> bool {
    let min = slider.min_value();
    let max = slider.max_value();
    if !value.is_finite() || !(min..=max).contains(&value) {
        return false;
    }
    let step = slider.step_value();
    if step <= 0. || !step.is_finite() {
        return true;
    }
    // 与 gpui-base 相同，从下界起步，最后一步不超过上界。
    let steps = (value - min) / step;
    let nearest = (min + steps.round() * step).min(max);
    if min.fract() == 0. && step.fract() == 0. {
        return value == nearest;
    }
    (nearest - value).abs() <= (steps.abs() * f32::EPSILON).min(0.0001) * step
}

impl NumberSliderState {
    pub fn new(slider: SliderState, window: &mut Window, cx: &mut Context<Self>) -> Self {
        assert!(slider.value().is_single(), "NumberSlider 只支持单值");
        let mut committed = slider.value().start();
        if !accepts(&slider, committed) {
            committed = slider.min_value();
        }
        let slider = cx.new(|_| slider.default_value(committed));
        let input = cx.new(|cx| InputState::new(window, cx).default_value(committed.to_string()));
        cx.subscribe_in(&slider, window, |this, _, event: &SliderEvent, window, cx| {
            match event {
                SliderEvent::Change(value) => {
                    let value = value.start();
                    this.input
                        .update(cx, |input, cx| input.set_value(value.to_string(), window, cx));
                    cx.emit(NumberSliderEvent::Change(value));
                },
                SliderEvent::Release(value) => {
                    this.committed = value.start();
                    cx.emit(NumberSliderEvent::Release(this.committed));
                },
            }
            cx.notify();
        })
        .detach();
        cx.subscribe_in(
            &input,
            window,
            |this, input, event: &InputEvent, window, cx| match event {
                InputEvent::Change => {
                    if let Some(value) = this.value(cx) {
                        this.slider.update(cx, |slider, cx| slider.set_value(value, window, cx));
                        cx.emit(NumberSliderEvent::Change(value));
                    }
                    cx.notify();
                },
                InputEvent::PressEnter { .. } if input.read(cx).is_editable() => {
                    if let Some(value) = this.value(cx) {
                        this.committed = value;
                        cx.emit(NumberSliderEvent::PressEnter(value));
                    } else {
                        cx.emit(NumberSliderEvent::Invalid);
                    }
                },
                InputEvent::Blur => {
                    if let Some(value) = this.value(cx)
                        && input.read(cx).is_editable()
                    {
                        if value != this.committed {
                            this.committed = value;
                            cx.emit(NumberSliderEvent::Release(value));
                        }
                    } else {
                        this.set_value(this.committed, window, cx);
                    }
                },
                _ => {},
            },
        )
        .detach();
        Self {
            slider,
            input,
            committed,
        }
    }

    pub fn value(&self, cx: &App) -> Option<f32> {
        let slider = self.slider.read(cx);
        let text = self.input.read(cx).value();
        let value = if slider.step_value() > 0.
            && slider.step_value().fract() == 0.
            && slider.min_value().fract() == 0.
            && slider.max_value().fract() == 0.
        {
            text.trim().parse::<i64>().ok()? as f32
        } else {
            text.trim().parse().ok()?
        };
        accepts(slider, value).then_some(value)
    }

    /// 外部同步只接受合法值，并更新失焦时的回滚点，不触发用户编辑事件。
    pub fn set_value(&mut self, value: f32, window: &mut Window, cx: &mut Context<Self>) {
        if !accepts(self.slider.read(cx), value) {
            return;
        }
        self.committed = value;
        self.slider.update(cx, |slider, cx| slider.set_value(value, window, cx));
        self.input
            .update(cx, |input, cx| input.set_value(value.to_string(), window, cx));
        cx.notify();
    }
}

#[derive(IntoElement)]
pub struct NumberSlider {
    state:    Entity<NumberSliderState>,
    label:    SharedString,
    suffix:   Option<SharedString>,
    disabled: bool,
}

impl NumberSlider {
    pub fn new(state: &Entity<NumberSliderState>, label: impl Into<SharedString>) -> Self {
        Self {
            state:    state.clone(),
            label:    label.into(),
            suffix:   None,
            disabled: false,
        }
    }

    pub fn suffix(mut self, suffix: impl Into<SharedString>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for NumberSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let m = &theme.metrics;
        let state = self.state.read(cx);
        let slider = Slider::new(&state.slider, self.label.clone()).disabled(self.disabled);
        let input = state.input.clone();
        let frame = InputFrame {
            disabled: self.disabled,
            invalid: state.value(cx).is_none(),
            label: Some(self.label),
            ..Default::default()
        };
        let editor = frame
            .render(&input, window, cx)
            .h(m.control_height)
            .child(Input::new(&input).render(window, cx))
            .when_some(self.suffix, |el, suffix| {
                el.child(
                    div()
                        .flex_shrink_0()
                        .text_color(theme.colors.text_muted)
                        .text_size(theme.typography.caption.size)
                        .child(suffix.clone().test_text(suffix)),
                )
            });
        div()
            .flex()
            .w_full()
            .min_w_0()
            .items_center()
            .gap(m.spacing.lg)
            .child(div().flex_1().min_w_0().child(slider))
            .child(div().w(m.control_height * 3.).flex_shrink_0().child(editor))
    }
}
