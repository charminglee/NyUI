use std::time::Duration;

use crate::components::{Button, Sheet};
use crate::gpui::test::TestWindowExt as _;
use crate::gpui::{
    self,
    Context,
    IntoElement,
    ParentElement as _,
    Render,
    Styled as _,
    TestAppContext,
    Window,
    div,
    px,
    size,
};
use crate::tests::fixture;

#[derive(Default)]
struct Drawer {
    open:             bool,
    overlay_closable: bool,
    opened:           usize,
    closed:           usize,
    inside:           usize,
}

impl Render for Drawer {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .child(
                Button::new("launch")
                    .label("打开")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.open = true;
                        this.opened += 1;
                        cx.notify();
                    })),
            )
            .child(
                Sheet::new(("sheet", 0usize), self.open)
                    .title("下载")
                    .width(px(320.))
                    .overlay_closable(self.overlay_closable)
                    .body(
                        Button::new("inside")
                            .label("刷新")
                            .on_click(cx.listener(|this, _, _, _| this.inside += 1)),
                    )
                    .on_close(cx.listener(|this, _, _, cx| {
                        this.open = false;
                        this.closed += 1;
                        cx.notify();
                    })),
            )
    }
}

#[gpui::test]
fn sheet_handles_escape_overlay_and_close_button_and_restores_focus(cx: &mut TestAppContext) {
    fixture::init(cx);
    let (view, w) = cx.add_window_view(|_, _| Drawer::default());
    w.simulate_resize(size(px(700.), px(400.)));
    w.run_until_parked();
    let launch = w.debug_bounds("launch").unwrap().center();
    for (i, method) in ["escape", "overlay", "button"].into_iter().enumerate() {
        w.update(|_, cx| view.update(cx, |this, _| this.overlay_closable = method == "overlay"));
        w.simulate_click(launch, Default::default());
        let panel = w.debug_bounds("sheet-0").unwrap();
        assert_eq!(panel.size, size(px(320.), px(400.)));
        assert_eq!(panel.right(), px(700.));
        let inside = w.debug_bounds("inside").unwrap().center();
        w.simulate_click(inside, Default::default());
        w.update(|_, cx| assert_eq!(view.read(cx).inside, i + 1));
        match method {
            "escape" => {
                w.simulate_click(launch, Default::default());
                assert!(w.debug_bounds("sheet-0").is_some());
                w.simulate_keystrokes("escape");
            },
            "overlay" => w.simulate_click(launch, Default::default()),
            _ => {
                w.update(|window, cx| {
                    crate::set_strings(
                        crate::UiStrings {
                            close: "收起".into(),
                            ..Default::default()
                        },
                        cx,
                    );
                    window.render_frame(cx);
                    let button = window.find((gpui::ElementId::from(("sheet", 0usize)), "close"));
                    assert_eq!(button.label(), Some("收起"));
                });
                let close = w.debug_bounds("sheet-0-close").unwrap().center();
                w.simulate_click(close, Default::default());
            },
        }
        w.run_until_parked();
        assert!(w.debug_bounds("sheet-0").is_none(), "{method}");
        w.update(|window, cx| {
            assert_eq!(view.read(cx).closed, i + 1);
            assert_eq!(view.read(cx).opened, i + 1);
            window.render_frame(cx);
            assert_eq!(window.find("launch").focused(), Some(true), "{method}");
        });
    }
}

#[gpui::test]
fn host_can_reject_dismissal_and_choose_a_new_focus_when_closing(cx: &mut TestAppContext) {
    struct Host {
        open:     bool,
        attempts: usize,
        next:     gpui::FocusHandle,
    }
    impl Render for Host {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .child(Button::new("next").label("下一项").focus_handle(&self.next))
                .child(
                    Sheet::new("controlled", self.open)
                        .title("详情")
                        .on_close(cx.listener(|this, _, _, _| this.attempts += 1)),
                )
        }
    }
    fixture::init(cx);
    let (view, w) = cx.add_window_view(|_, cx| Host {
        open:     true,
        attempts: 0,
        next:     cx.focus_handle(),
    });
    w.simulate_keystrokes("escape");
    assert!(w.debug_bounds("controlled").is_some());
    w.update(|window, cx| {
        view.update(cx, |this, cx| {
            assert_eq!(this.attempts, 1);
            this.open = false;
            this.next.focus(window, cx);
            cx.notify();
        });
    });
    w.run_until_parked();
    assert!(w.debug_bounds("controlled").is_none());
    w.update(|window, cx| {
        assert_eq!(view.read(cx).attempts, 1);
        assert!(view.read(cx).next.is_focused(window));
    });
}

#[gpui::test]
fn sheet_clamps_to_viewport_and_blocks_input_through_exit(cx: &mut TestAppContext) {
    fixture::init(cx);
    let (view, w) = cx.add_window_view(|_, _| Drawer::default());
    w.simulate_resize(size(px(260.), px(360.)));
    let clock = w.update(|window, cx| {
        window.render_frame(cx);
        cx.set_reduce_motion(false);
        cx.background_executor().clone()
    });
    let launch = w.debug_bounds("launch").unwrap().center();
    w.simulate_click(launch, Default::default());
    clock.advance_clock(Duration::from_millis(400));
    w.update(|window, cx| window.render_frame(cx));
    assert_eq!(w.debug_bounds("sheet-0").unwrap().size.width, px(260.));
    let inside = w.debug_bounds("inside").unwrap().center();
    w.simulate_keystrokes("escape");
    assert!(w.debug_bounds("sheet-0").is_some());
    w.simulate_click(inside, Default::default());
    w.simulate_keystrokes("escape");
    clock.advance_clock(Duration::from_millis(300));
    w.update(|window, cx| {
        window.render_frame(cx);
        assert_eq!(view.read(cx).inside, 0);
        assert_eq!(view.read(cx).closed, 1);
    });
    assert!(w.debug_bounds("sheet-0").is_none());
}
