use std::cell::Cell;
use std::rc::Rc;

use crate::components::{Button, Dialog};
use crate::gpui::base::Root;
use crate::gpui::base::test_support::snapshots;
use crate::gpui::{
    self,
    AppContext as _,
    Context,
    Empty,
    IntoElement,
    MouseButton,
    Render,
    Role,
    TestAppContext,
    Window,
    point,
    px,
};
use crate::overlay::{close_dialog, confirm, has_dialog, open_dialog};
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
