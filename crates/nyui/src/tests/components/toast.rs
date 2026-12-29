use std::time::Duration;

use crate::components::{Button, Toast, ToastKind};
use crate::gpui::base::Root;
use crate::gpui::base::test_support::snapshots;
use crate::gpui::{
    self,
    AppContext as _,
    Context,
    Empty,
    IntoElement,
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
use crate::overlay::{dismiss_toast, has_toast, show_toast};
use crate::tests::fixture;

#[gpui::test]
fn all_tones_and_persistent_actions_render(cx: &mut TestAppContext) {
    struct Demo {
        actions: usize,
    }
    impl Render for Demo {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let tones = [
                ToastKind::Info,
                ToastKind::Success,
                ToastKind::Warning,
                ToastKind::Error,
            ];
            div()
                .flex()
                .flex_col()
                .children(tones.into_iter().enumerate().map(|(i, tone)| {
                    Toast::new(("toast", i), tone, format!("通知 {i}"))
                        .duration(None)
                        .action(
                            Button::new(("retry", i)).label("重试"),
                            cx.listener(|this, _, _, _| this.actions += 1),
                        )
                }))
        }
    }
    fixture::init(cx);
    let (view, cx) = cx.add_window_view(|_, _| Demo { actions: 0 });
    cx.update(|_, cx| cx.background_executor().clone())
        .advance_clock(Duration::from_secs(20));
    cx.run_until_parked();
    cx.update(|window, _| {
        assert_eq!(
            snapshots(window)
                .iter()
                .filter(|n| n.role() == Some(Role::Alert))
                .count(),
            4
        )
    });
    let button = cx.debug_bounds("retry-3").unwrap();
    cx.simulate_click(button.center(), Default::default());
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(view.read(cx).actions, 1));
    assert!(cx.debug_bounds("toast-3").is_none());
    assert!(cx.debug_bounds("toast-0").is_some());
}

#[gpui::test]
fn hover_pauses_the_timeout_and_dismisses_once(cx: &mut TestAppContext) {
    struct Countdown {
        dismissed: usize,
    }
    impl Render for Countdown {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let view = cx.weak_entity();
            div().size_full().p(px(24.)).child(
                Toast::new("timer", ToastKind::Info, "即将关闭")
                    .duration(Some(Duration::from_millis(100)))
                    .on_dismiss(move |_, cx| {
                        view.update(cx, |this, _| this.dismissed += 1).unwrap();
                    }),
            )
        }
    }
    fixture::init(cx);
    let (view, cx) = cx.add_window_view(|_, _| Countdown { dismissed: 0 });
    let clock = cx.update(|_, cx| cx.background_executor().clone());
    clock.advance_clock(Duration::from_millis(40));
    let center = cx.debug_bounds("timer").unwrap().center();
    cx.simulate_mouse_move(center, None, Default::default());
    cx.run_until_parked();
    clock.advance_clock(Duration::from_secs(2));
    cx.run_until_parked();
    assert!(cx.debug_bounds("timer").is_some());
    cx.simulate_mouse_move(point(px(0.), px(0.)), None, Default::default());
    cx.run_until_parked();
    clock.advance_clock(Duration::from_millis(59));
    cx.run_until_parked();
    assert!(cx.debug_bounds("timer").is_some());
    clock.advance_clock(Duration::from_millis(1));
    cx.run_until_parked();
    assert!(cx.debug_bounds("timer").is_none());
    clock.advance_clock(Duration::from_secs(1));
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(view.read(cx).dismissed, 1));
}

#[gpui::test]
fn root_plugins_have_independent_managers(cx: &mut TestAppContext) {
    fixture::init(cx);
    let mut other = cx.clone();
    let (_, left) = cx.add_window_view(|window, cx| Root::new(cx.new(|_| Empty), window, cx));
    let (_, right) = other.add_window_view(|window, cx| Root::new(cx.new(|_| Empty), window, cx));
    left.update(|window, cx| {
        show_toast(window, cx, || Toast::new("info", ToastKind::Info, "提示"));
        show_toast(window, cx, || Toast::new("done", ToastKind::Success, "完成"));
        assert!(has_toast("info", window, cx));
    });
    left.run_until_parked();
    right.run_until_parked();
    let first = left.debug_bounds("info").unwrap();
    let second = left.debug_bounds("done").unwrap();
    assert!(first.top() < second.top());
    assert!(right.debug_bounds("info").is_none());
    right.update(|window, cx| {
        assert!(!has_toast("info", window, cx));
        assert!(!dismiss_toast("info", window, cx));
    });
    left.update(|window, cx| {
        assert!(dismiss_toast("done", window, cx));
        assert!(!dismiss_toast("done", window, cx));
    });
    left.run_until_parked();
    assert!(left.debug_bounds("info").is_some());
    assert!(left.debug_bounds("done").is_none());
}
