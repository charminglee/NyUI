use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use crate::components::{Button, ContextMenu, Dialog, Toast, ToastKind};
use crate::gpui::base::Root;
use crate::gpui::base::test_support::snapshots;
use crate::gpui::test::TestWindowExt as _;
use crate::gpui::{
    self,
    AppContext as _,
    Context,
    Empty,
    InteractiveElement as _,
    IntoElement,
    MouseButton,
    ParentElement as _,
    Render,
    Role,
    Styled as _,
    TestAppContext,
    Window,
    div,
    point,
    px,
};
use crate::overlay::{
    close_dialog,
    confirm,
    dismiss_toast,
    guard_layers,
    has_dialog,
    has_toast,
    open_dialog,
    push_dialog,
    show_toast,
};
use crate::tests::fixture;
use crate::{UiStrings, set_strings};

fn root(window: &mut Window, cx: &mut Context<Root>) -> Root {
    Root::new(cx.new(|_| Empty), window, cx)
}

#[gpui::test]
fn confirm_uses_live_labels_and_closes_before_calling_the_listener(cx: &mut TestAppContext) {
    fixture::init(cx);
    let (_, w) = cx.add_window_view(root);
    let calls = Rc::new(Cell::new(0));
    let focus = w.update(|window, cx| {
        let original = cx.focus_handle();
        original.focus(window, cx);
        let calls = calls.clone();
        confirm(
            "save",
            "写入",
            "确认写入配置？",
            window,
            cx,
            move |_, window, cx| {
                assert!(!has_dialog(window, cx));
                calls.set(calls.get() + 1);
                open_dialog(window, cx, |_, _| Dialog::new("result", "已写入"));
            },
        );
        original
    });
    w.run_until_parked();
    w.update(|window, cx| {
        assert!(!focus.is_focused(window));
        set_strings(
            UiStrings {
                confirm: "继续".into(),
                cancel: "返回".into(),
                ..Default::default()
            },
            cx,
        );
    });
    w.run_until_parked();
    w.update(|window, _| {
        let nodes = snapshots(window);
        let labels = nodes
            .iter()
            .filter(|n| n.role() == Some(Role::Button))
            .filter_map(|n| n.label())
            .collect::<Vec<_>>();
        assert_eq!(labels.len(), 2);
        assert!(labels.contains(&"返回") && labels.contains(&"继续"));
    });
    w.simulate_keystrokes("enter");
    assert_eq!(calls.get(), 0);
    let confirm = w.debug_bounds("save-confirm").unwrap().center();
    w.simulate_click(confirm, Default::default());
    assert_eq!(calls.get(), 1);
    assert!(w.debug_bounds("result").is_some());
    w.simulate_keystrokes("escape");
    w.update(|window, cx| {
        assert!(!has_dialog(window, cx));
        assert!(focus.is_focused(window));
    });
}

#[gpui::test]
fn cancellation_and_replacement_are_window_local_and_restore_focus(cx: &mut TestAppContext) {
    fixture::init(cx);
    let mut other = cx.clone();
    let (_, first) = cx.add_window_view(root);
    let (_, second) = other.add_window_view(root);
    let dismissals = Rc::new(Cell::new(0));
    second.update(|window, cx| {
        let dismissals = dismissals.clone();
        open_dialog(window, cx, move |_, _| {
            let dismissals = dismissals.clone();
            Dialog::new("other", "其他窗口").on_dismiss(move |_, _| dismissals.set(dismissals.get() + 1))
        });
    });
    second.run_until_parked();
    let focus = first.update(|window, cx| {
        let original = cx.focus_handle();
        original.focus(window, cx);
        open_dialog(window, cx, |_, _| {
            Dialog::new("first", "替换前").on_dismiss(|_, _| panic!())
        });
        original
    });
    first.run_until_parked();
    for action in ["cancel", "escape", "backdrop", "programmatic"] {
        first.update(|window, cx| {
            confirm("delete", "删除", "确认删除？", window, cx, |_, _, _| panic!());
        });
        first.run_until_parked();
        assert!(first.debug_bounds("first").is_none());
        assert!(first.debug_bounds("delete").is_some());
        match action {
            "cancel" => {
                let cancel = first.debug_bounds("delete-cancel").unwrap().center();
                first.simulate_click(cancel, Default::default());
            },
            "escape" => first.simulate_keystrokes("escape"),
            "backdrop" => first.simulate_click(point(px(4.), px(4.)), Default::default()),
            _ => first.update(close_dialog),
        }
        first.run_until_parked();
        first.update(|window, cx| {
            assert!(!has_dialog(window, cx), "{action}");
            assert!(focus.is_focused(window), "{action}");
        });
        second.update(|window, cx| assert!(has_dialog(window, cx)));
    }
    assert_eq!(dismissals.get(), 0);
    second.simulate_keystrokes("escape");
    assert_eq!(dismissals.get(), 1);
    second.update(|window, cx| assert!(!has_dialog(window, cx)));
}

#[gpui::test]
fn replacing_a_confirmation_mid_click_does_not_accept_the_new_prompt(cx: &mut TestAppContext) {
    fixture::init(cx);
    let (_, w) = cx.add_window_view(root);
    w.update(|window, cx| confirm("write", "写入", "配置一", window, cx, |_, _, _| panic!()));
    w.run_until_parked();
    let pos = w.debug_bounds("write-confirm").unwrap().center();
    w.simulate_mouse_down(pos, MouseButton::Left, Default::default());
    let accepted = Rc::new(Cell::new(false));
    w.update(|window, cx| {
        let accepted = accepted.clone();
        confirm("write", "写入", "配置二", window, cx, move |_, _, _| {
            accepted.set(true)
        });
    });
    w.run_until_parked();
    w.simulate_mouse_up(pos, MouseButton::Left, Default::default());
    assert!(!accepted.get());
    w.simulate_keystrokes("tab");
    w.simulate_keystrokes("tab");
    let keystroke = w.update(|window, cx| {
        let nodes = snapshots(window);
        assert!(
            nodes
                .iter()
                .any(|n| n.label() == Some("确定") && n.focused() == Some(true)),
            "{nodes:#?}"
        );
        gpui::Keystroke::parse_with_os("enter", cx.platform_info().os).unwrap()
    });
    w.simulate_event(gpui::KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    w.simulate_event(gpui::KeyUpEvent { keystroke });
    assert!(accepted.get());
    w.update(|window, cx| assert!(!has_dialog(window, cx)));
}

#[gpui::test]
fn modal_traps_tab_and_shields_the_trigger_from_backdrop_clicks(cx: &mut TestAppContext) {
    struct Page;
    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            Button::new("trigger").label("打开").on_click(|_, window, cx| {
                confirm("modal", "确认", "删除？", window, cx, |_, _, _| panic!());
            })
        }
    }
    fixture::init(cx);
    let (_, w) = cx.add_window_view(|window, cx| Root::new(cx.new(|_| Page), window, cx));
    let trigger = w.debug_bounds("trigger").unwrap().center();
    w.simulate_click(trigger, Default::default());
    for key in ["tab", "tab", "tab", "shift-tab"] {
        w.simulate_keystrokes(key);
        w.update(|window, cx| {
            assert!(has_dialog(window, cx));
            assert!(
                snapshots(window)
                    .iter()
                    .any(|node| { matches!(node.label(), Some("取消" | "确定")) && node.focused() == Some(true) })
            );
        });
    }
    w.simulate_click(trigger, Default::default());
    w.update(|window, cx| {
        assert!(!has_dialog(window, cx));
        assert!(
            snapshots(window)
                .iter()
                .any(|node| node.label() == Some("打开") && node.focused() == Some(true))
        );
    });
}

#[gpui::test]
fn stack_pauses_all_deadlines_and_resumes_each_remaining_timeout(cx: &mut TestAppContext) {
    fixture::init(cx);
    let (_, w) = cx.add_window_view(root);
    let clock = w.update(|window, cx| {
        for (id, ms) in [("fast", 100), ("slow", 160)] {
            show_toast(window, cx, move || {
                Toast::new(id, ToastKind::Success, "已保存").duration(Some(Duration::from_millis(ms)))
            });
        }
        cx.background_executor().clone()
    });
    w.run_until_parked();
    let newest = w.debug_bounds("slow").unwrap();
    clock.advance_clock(Duration::from_millis(40));
    w.simulate_mouse_move(newest.center(), None, Default::default());
    w.run_until_parked();
    assert!(w.debug_bounds("fast").unwrap().bottom() < newest.top());
    clock.advance_clock(Duration::from_secs(2));
    w.run_until_parked();
    assert!(w.debug_bounds("fast").is_some());
    w.simulate_mouse_move(point(px(0.), px(0.)), None, Default::default());
    w.run_until_parked();
    clock.advance_clock(Duration::from_millis(60));
    w.run_until_parked();
    assert!(w.debug_bounds("fast").is_none());
    assert!(w.debug_bounds("slow").is_some());
    w.update(|window, cx| open_dialog(window, cx, |_, _| Dialog::new("modal", "提示")));
    w.run_until_parked();
    clock.advance_clock(Duration::from_secs(2));
    w.run_until_parked();
    assert!(w.debug_bounds("slow").is_some());
    w.update(close_dialog);
    w.run_until_parked();
    clock.advance_clock(Duration::from_millis(60));
    w.run_until_parked();
    assert!(w.debug_bounds("slow").is_none());
}

#[gpui::test]
fn replacement_cancels_old_presses_and_action_can_notify_again(cx: &mut TestAppContext) {
    fixture::init(cx);
    let (_, w) = cx.add_window_view(root);
    let clicks = Rc::new(Cell::new(0));
    let dismissed = Rc::new(Cell::new(0));
    w.update(|window, cx| {
        show_toast(window, cx, || {
            Toast::new("operation", ToastKind::Error, "旧操作")
                .action(Button::new("retry").label("重试"), |_, _, _| panic!())
                .on_dismiss(|_, _| panic!())
        });
    });
    w.run_until_parked();
    let pos = w.debug_bounds("retry").unwrap().center();
    w.simulate_mouse_down(pos, MouseButton::Left, Default::default());
    w.update(|window, cx| {
        let clicks = clicks.clone();
        let dismissed = dismissed.clone();
        show_toast(window, cx, move || {
            let clicks = clicks.clone();
            let dismissed = dismissed.clone();
            Toast::new("operation", ToastKind::Error, "新操作")
                .duration(None)
                .action(Button::new("retry").label("重试"), move |_, window, cx| {
                    clicks.set(clicks.get() + 1);
                    show_toast(window, cx, || Toast::new("result", ToastKind::Success, "完成"));
                })
                .on_dismiss(move |window, cx| {
                    assert!(!has_toast("operation", window, cx));
                    dismissed.set(dismissed.get() + 1);
                })
        });
    });
    w.run_until_parked();
    w.simulate_mouse_up(pos, MouseButton::Left, Default::default());
    assert_eq!(clicks.get(), 0);
    w.simulate_click(pos, Default::default());
    w.run_until_parked();
    assert_eq!(clicks.get(), 1);
    assert_eq!(dismissed.get(), 1);
    assert!(w.debug_bounds("operation").is_none());
    assert!(w.debug_bounds("result").is_some());
}

#[gpui::test]
fn stacked_dialogs_restore_each_focus_and_block_input_until_exit_ends(cx: &mut TestAppContext) {
    fixture::init(cx);
    let (_, w) = cx.add_window_view(root);
    let (page, parent, clock) = w.update(|window, cx| {
        let page = cx.focus_handle();
        page.focus(window, cx);
        open_dialog(window, cx, |_, _| {
            Dialog::new("parent", "父层")
                .action(Button::new("parent-action").label("删除").on_click(|_, _, _| panic!()))
        });
        window.render_frame(cx);
        let parent = window.focused(cx).unwrap();
        cx.set_reduce_motion(false);
        push_dialog(window, cx, |_, _| {
            Dialog::new("child", "子层").action(Button::new("child-action").label("确认").on_click(|_, _, _| panic!()))
        });
        window.render_frame(cx);
        (page, parent, cx.background_executor().clone())
    });
    clock.advance_clock(Duration::from_millis(300));
    w.update(|window, cx| {
        window.render_frame(cx);
        assert!(!parent.is_focused(window));
        close_dialog(window, cx);
        window.render_frame(cx);
    });
    let pos = w.debug_bounds("child-action").unwrap().center();
    w.simulate_click(pos, Default::default());
    w.simulate_keystrokes("escape");
    w.simulate_keystrokes("tab");
    assert!(w.debug_bounds("child").is_some());
    assert!(w.debug_bounds("parent").is_some());
    clock.advance_clock(Duration::from_millis(160));
    w.update(|window, cx| {
        window.render_frame(cx);
        assert!(parent.is_focused(window));
        cx.set_reduce_motion(true);
        close_dialog(window, cx);
        assert!(page.is_focused(window));
        assert!(!has_dialog(window, cx));
    });
    w.run_until_parked();
    assert!(w.debug_bounds("child").is_none());
    assert!(w.debug_bounds("parent").is_none());
}

#[gpui::test]
fn exiting_top_layer_blocks_a_deferred_popup_and_releases_it_afterwards(cx: &mut TestAppContext) {
    struct Stack {
        exiting: bool,
        clicks:  usize,
        keys:    usize,
        focus:   gpui::FocusHandle,
    }
    impl Render for Stack {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let popup = ContextMenu::new(
                "menu",
                point(px(50.), px(50.)),
                px(160.),
                Button::new("popup-btn")
                    .label("按钮")
                    .on_click(cx.listener(|this, _, _, _| this.clicks += 1)),
            );
            let surface = div()
                .size_full()
                .track_focus(&self.focus)
                .on_key_down(cx.listener(|this, _, _, _| this.keys += 1))
                .child(
                    div()
                        .w(px(520.))
                        .child(Dialog::new("panel", "内容").subtitle("副标题").into_panel()),
                )
                .child(popup);
            guard_layers(surface, self.exiting)
        }
    }
    fixture::init(cx);
    let (view, w) = cx.add_window_view(|window, cx| {
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        Stack {
            exiting: true,
            clicks: 0,
            keys: 0,
            focus,
        }
    });
    assert_eq!(w.debug_bounds("panel").unwrap().size.width, px(520.));
    assert!(
        w.debug_bounds("panel-header")
            .unwrap()
            .contains(&w.debug_bounds("panel-subtitle").unwrap().center())
    );
    w.update(|window, _| assert!(!snapshots(window).iter().any(|n| n.role() == Some(Role::Dialog))));
    let pos = w.debug_bounds("popup-btn").unwrap().center();
    w.simulate_click(pos, Default::default());
    w.simulate_keystrokes("a");
    w.update(|_, cx| {
        view.update(cx, |stack, cx| {
            assert_eq!((stack.clicks, stack.keys), (0, 0));
            stack.exiting = false;
            cx.notify();
        })
    });
    w.run_until_parked();
    w.simulate_keystrokes("a");
    w.simulate_click(pos, Default::default());
    w.update(|_, cx| assert_eq!((view.read(cx).clicks, view.read(cx).keys), (1, 1)));
}

#[gpui::test]
fn dismissing_a_toast_keeps_its_body_inert_until_it_unmounts(cx: &mut TestAppContext) {
    fixture::init(cx);
    cx.update(|cx| cx.set_reduce_motion(false));
    let (_, w) = cx.add_window_view(root);
    let calls = Rc::new(Cell::new(0));
    let clock = w.update(|window, cx| {
        let calls = calls.clone();
        show_toast(window, cx, move || {
            let calls = calls.clone();
            Toast::new("timed", ToastKind::Error, "失败")
                .duration(None)
                .action(Button::new("retry").label("重试"), |_, _, _| panic!())
                .on_dismiss(move |_, _| calls.set(calls.get() + 1))
        });
        window.render_frame(cx);
        cx.background_executor().clone()
    });
    clock.advance_clock(Duration::from_millis(500));
    w.update(|window, cx| {
        window.render_frame(cx);
        assert!(dismiss_toast("timed", window, cx));
        window.render_frame(cx);
        assert!(has_toast("timed", window, cx));
        assert!(!dismiss_toast("timed", window, cx));
    });
    let pos = w.debug_bounds("retry").unwrap().center();
    w.simulate_click(pos, Default::default());
    assert_eq!(calls.get(), 0);
    clock.advance_clock(Duration::from_millis(200));
    w.update(|window, cx| window.render_frame(cx));
    w.run_until_parked();
    assert_eq!(calls.get(), 1);
    assert!(w.debug_bounds("timed").is_none());
}

#[gpui::test]
fn focused_toast_action_pauses_until_focus_moves_away(cx: &mut TestAppContext) {
    fixture::init(cx);
    let (_, w) = cx.add_window_view(root);
    let (focus, clock) = w.update(|window, cx| {
        let focus = cx.focus_handle();
        let button = focus.clone();
        show_toast(window, cx, move || {
            Toast::new("focus-toast", ToastKind::Error, "失败")
                .duration(Some(Duration::from_millis(80)))
                .action(
                    Button::new("focus-btn").label("重试").focus_handle(&button),
                    |_, _, _| panic!(),
                )
        });
        (focus, cx.background_executor().clone())
    });
    w.run_until_parked();
    clock.advance_clock(Duration::from_millis(10));
    w.update(|window, cx| focus.focus(window, cx));
    w.run_until_parked();
    clock.advance_clock(Duration::from_secs(1));
    w.run_until_parked();
    assert!(w.debug_bounds("focus-toast").is_some());
    w.update(|window, cx| window.blur(cx));
    w.run_until_parked();
    clock.advance_clock(Duration::from_millis(70));
    w.run_until_parked();
    assert!(w.debug_bounds("focus-toast").is_none());
}
