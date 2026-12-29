use crate::components::{KeyRecorder, RecorderEvent};
use crate::gpui::test::TestWindowExt as _;
use crate::gpui::{
    self,
    Context,
    FocusHandle,
    IntoElement,
    KeyDownEvent,
    KeyUpEvent,
    Keystroke,
    Render,
    Styled as _,
    TestAppContext,
    Window,
    px,
};
use crate::tests::fixture;

#[gpui::test]
fn recorder_only_forwards_focused_edges_and_esc_stops(cx: &mut TestAppContext) {
    struct Demo {
        focus:  FocusHandle,
        inputs: Vec<&'static str>,
    }
    impl Render for Demo {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            KeyRecorder::new(
                ("rec", 1usize),
                &self.focus,
                cx.listener(|this, event, _, _| {
                    this.inputs.push(match event {
                        RecorderEvent::KeyDown(_) => "down",
                        RecorderEvent::KeyUp(_) => "up",
                        RecorderEvent::Stop => "stop",
                        RecorderEvent::MouseDown(_) => "press",
                        RecorderEvent::MouseUp(_) => "release",
                        _ => "other",
                    })
                }),
            )
            .h(px(120.))
        }
    }
    fixture::init(cx);
    let (demo, w) = cx.add_window_view(|_, cx| Demo {
        focus:  cx.focus_handle(),
        inputs: Vec::new(),
    });
    let key = w.update(|_, cx| Keystroke::parse_with_os("a", cx.platform_info().os).unwrap());
    w.simulate_keystrokes("a");
    w.update(|window, cx| {
        assert!(demo.read(cx).inputs.is_empty());
        window.render_frame(cx);
        assert_eq!(window.find(("rec", 1usize)).label(), Some("录制输入"));
        crate::set_strings(
            crate::UiStrings {
                record_input: "捕获按键".into(),
                ..Default::default()
            },
            cx,
        );
        window.render_frame(cx);
        assert_eq!(window.find(("rec", 1usize)).label(), Some("捕获按键"));
        window.focus(&demo.read(cx).focus.clone(), cx);
    });
    for is_held in [false, true] {
        w.simulate_event(KeyDownEvent {
            keystroke: key.clone(),
            is_held,
            prefer_character_input: false,
        });
    }
    w.simulate_event(KeyUpEvent { keystroke: key });
    let center = w.debug_bounds("rec-1").unwrap().center();
    w.simulate_click(center, Default::default());
    w.simulate_keystrokes("escape");
    w.update(|_, cx| assert_eq!(demo.read(cx).inputs, ["down", "up", "press", "release", "stop"]));
}
