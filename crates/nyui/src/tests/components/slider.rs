use super::*;
use crate::gpui::base::test_support::texts;
use crate::gpui::test::TestWindowExt as _;
use crate::gpui::{self, MouseButton, Render, Role, TestAppContext, point, px};
use crate::tests::fixture;

struct Preview {
    field:    Entity<NumberSliderState>,
    disabled: bool,
    events:   Vec<NumberSliderEvent>,
}

impl Preview {
    fn new(slider: SliderState, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let field = cx.new(|cx| NumberSliderState::new(slider, window, cx));
        cx.subscribe(&field, |this, _, event: &NumberSliderEvent, _| this.events.push(*event))
            .detach();
        Self {
            field,
            disabled: false,
            events: vec![],
        }
    }
}

impl Render for Preview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(500.)).child(
            NumberSlider::new(&self.field, "灵敏度")
                .suffix("DPI")
                .disabled(self.disabled),
        )
    }
}

#[gpui::test]
fn logarithmic_pointer_and_keyboard_update_the_editor_and_release_once(cx: &mut TestAppContext) {
    fixture::init(cx);
    let (view, cx) = cx.add_window_view(|window, cx| {
        Preview::new(
            SliderState::new()
                .min(100.)
                .max(35000.)
                .mapping(ValueMapping::Logarithmic)
                .default_value(800.),
            window,
            cx,
        )
    });
    let center = cx.update(|window, cx| {
        window.render_frame(cx);
        let state = view.read(cx).field.read(cx);
        let slider = window.find(("slider", state.slider.entity_id()));
        assert!(texts(window).iter().any(|text| text.visible() && text.text() == "DPI"));
        assert_eq!(slider.role(), Some(Role::Slider));
        assert_eq!(slider.label(), Some("灵敏度"));
        state.slider.read(cx).bounds().center()
    });
    cx.simulate_click(center, Default::default());
    cx.update(|window, cx| {
        let preview = view.read(cx);
        let state = preview.field.read(cx);
        assert_eq!(state.value(cx), Some(1871.));
        assert_eq!(state.input.read(cx).value().as_ref(), "1871");
        assert_eq!(
            preview.events,
            [NumberSliderEvent::Change(1871.), NumberSliderEvent::Release(1871.)]
        );
        window.blur(cx);
        window.render_frame(cx);
        window.focus_next(cx);
        window.render_frame(cx);
        window.press("right", cx);
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        assert_eq!(view.read(cx).field.read(cx).value(cx), Some(1872.));
        assert_eq!(
            &view.read(cx).events[2..],
            &[NumberSliderEvent::Change(1872.), NumberSliderEvent::Release(1872.)]
        );
        view.update(cx, |preview, cx| {
            preview.disabled = true;
            cx.notify();
        });
        window.render_frame(cx);
        assert!(!view.read(cx).field.read(cx).input.read(cx).is_editable());
        window.press("end", cx);
    });
    cx.simulate_click(center, Default::default());
    cx.update(|_, cx| {
        assert_eq!(view.read(cx).events.len(), 4);
        assert_eq!(view.read(cx).field.read(cx).value(cx), Some(1872.));
    });
}

#[gpui::test]
fn dragging_the_thumb_outside_the_track_snaps_and_commits_once(cx: &mut TestAppContext) {
    fixture::init(cx);
    let (view, cx) =
        cx.add_window_view(|window, cx| Preview::new(SliderState::new().step(5.).default_value(50.), window, cx));
    let track = cx.update(|window, cx| {
        window.render_frame(cx);
        view.read(cx).field.read(cx).slider.read(cx).bounds()
    });
    let start = track.center();
    let middle = point(track.left() + track.size.width * 0.73, start.y);
    let end = point(track.right() + px(20.), start.y);
    cx.simulate_mouse_down(start, MouseButton::Left, Default::default());
    cx.simulate_mouse_move(start + point(px(6.), px(0.)), MouseButton::Left, Default::default());
    cx.simulate_mouse_move(middle, MouseButton::Left, Default::default());
    cx.update(|_, cx| {
        let preview = view.read(cx);
        assert_eq!(preview.field.read(cx).value(cx), Some(75.));
        assert_eq!(preview.events.last(), Some(&NumberSliderEvent::Change(75.)));
    });
    cx.simulate_mouse_move(end, MouseButton::Left, Default::default());
    cx.simulate_mouse_up(end, MouseButton::Left, Default::default());
    cx.update(|_, cx| {
        let preview = view.read(cx);
        assert_eq!(preview.field.read(cx).value(cx), Some(100.));
        assert_eq!(preview.events.last(), Some(&NumberSliderEvent::Release(100.)));
        assert_eq!(
            preview
                .events
                .iter()
                .filter(|event| matches!(event, NumberSliderEvent::Release(_)))
                .count(),
            1
        );
    });
}

#[gpui::test]
fn entered_values_validate_steps_roll_back_on_blur_and_sync_silently(cx: &mut TestAppContext) {
    fixture::init(cx);
    let (view, cx) = cx
        .add_window_view(|window, cx| Preview::new(SliderState::new().min(5.).step(5.).default_value(15.), window, cx));
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    let field = cx.update(|window, cx| {
        window.render_frame(cx);
        view.read(cx).field.clone()
    });
    let input = cx.update(|_, cx| ("text-input", field.read(cx).input.entity_id()));
    for text in ["35", "34", "0", "105", "NaN", "inf", "3.5e1", "35.00000001"] {
        cx.update(|window, cx| {
            window.click(input, cx);
            window.render_frame(cx);
            window.press("ctrl-a", cx);
            window.input(text, cx);
        });
        cx.run_until_parked();
        cx.update(|window, cx| {
            assert_eq!(field.read(cx).value(cx), (text == "35").then_some(35.));
            assert_eq!(field.read(cx).slider.read(cx).value(), SliderValue::Single(35.));
            window.press("enter", cx);
        });
        cx.run_until_parked();
        cx.update(|window, cx| {
            let expected = if text == "35" {
                NumberSliderEvent::PressEnter(35.)
            } else {
                NumberSliderEvent::Invalid
            };
            assert_eq!(view.read(cx).events.last(), Some(&expected));
            window.blur(cx);
            window.render_frame(cx);
        });
        cx.run_until_parked();
        cx.update(|_, cx| {
            assert_eq!(field.read(cx).value(cx), Some(35.));
            assert_eq!(field.read(cx).slider.read(cx).value(), SliderValue::Single(35.));
        });
    }
    cx.update(|window, cx| {
        assert!(
            !view
                .read(cx)
                .events
                .iter()
                .any(|event| matches!(event, NumberSliderEvent::Release(_)))
        );
        window.click(input, cx);
        window.press("ctrl-a", cx);
        window.input("80", cx);
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.blur(cx);
        window.render_frame(cx);
    });
    cx.run_until_parked();
    let count = cx.update(|window, cx| {
        assert_eq!(view.read(cx).events.last(), Some(&NumberSliderEvent::Release(80.)));
        field.update(cx, |state, cx| state.set_value(50., window, cx));
        view.read(cx).events.len()
    });
    cx.run_until_parked();
    cx.update(|_, cx| {
        assert_eq!(field.read(cx).value(cx), Some(50.));
        assert_eq!(field.read(cx).slider.read(cx).value(), SliderValue::Single(50.));
        assert_eq!(view.read(cx).events.len(), count);
    });
}

#[test]
fn steps_are_relative_to_the_minimum_and_tolerate_fractional_rounding() {
    let slider = SliderState::new().min(3.).max(100.).step(5.);
    assert!(accepts(&slider, 8.));
    assert!(!accepts(&slider, 10.));
    let slider = SliderState::new().min(0.1).max(1.).step(0.1);
    assert!(accepts(&slider, 0.7));
    assert!(!accepts(&slider, 0.75));
}
