use std::time::Duration;

use crate::gpui::NavigationDirection::{Back, Forward};
use crate::gpui::base::Root;
use crate::gpui::test::TestWindowExt as _;
use crate::gpui::{FocusHandle, MouseButton, NavigationDirection, TestAppContext, VisualTestContext, point};
use crate::prelude::*;
use crate::tests::fixture;

#[test]
fn explicit_history_keeps_intermediate_pages_and_skips_invalid_targets_in_both_directions() {
    let mut history = NavigationHistory::default();
    for page in ["library", "logs", "library", "settings", "workbench"] {
        history.record(page);
    }
    assert_eq!(history.navigate(Back, |_| true), Some("settings"));
    history.record("settings");
    assert_eq!(history.navigate(Forward, |_| true), Some("workbench"));
    assert_eq!(history.navigate(Back, |page| *page != "settings"), Some("library"));
    assert_eq!(history.navigate(Back, |_| true), Some("logs"));
    assert_eq!(history.navigate(Back, |_| false), None);
    assert_eq!(history.navigate(Forward, |page| *page != "library"), Some("workbench"));
    assert_eq!(history.navigate(Back, |_| true), Some("logs"));
    history.record("settings");
    assert_eq!(history.navigate(Forward, |_| true), None);
}

struct Pages {
    page:     usize,
    removed:  Option<usize>,
    web:      Vec<NavigationDirection>,
    clicks:   usize,
    recorder: FocusHandle,
    recorded: Vec<MouseButton>,
}

impl Pages {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            page:     0,
            removed:  None,
            web:      Vec::new(),
            clicks:   0,
            recorder: cx.focus_handle(),
            recorded: Vec::new(),
        }
    }

    fn show(&mut self, page: usize, cx: &mut Context<Self>) {
        self.page = page;
        cx.notify();
    }
}

impl Render for Pages {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let removed = self.removed;
        div()
            .size_full()
            .child(
                MouseNavigation::new(
                    "pages",
                    self.page,
                    cx.listener(|this, &page, _, cx| this.show(page, cx)),
                )
                .available(move |page, _| Some(*page) != removed),
            )
            .child(
                div()
                    .relative()
                    .size(px(160.))
                    .child(
                        div()
                            .size_full()
                            .occlude()
                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, _| this.clicks += 1)),
                    )
                    .child(webview_navigation(
                        cx.listener(|this, &direction, _, _| this.web.push(direction)),
                    ))
                    .child(div().absolute().top_0().left_0().size(px(40.)).occlude()),
            )
            .child(
                KeyRecorder::new(
                    "record",
                    &self.recorder,
                    cx.listener(|this, event, _, _| {
                        if let RecorderEvent::MouseDown(button) | RecorderEvent::MouseUp(button) = event {
                            this.recorded.push(*button);
                        }
                    }),
                )
                .h(px(80.)),
            )
    }
}

fn navigate(w: &mut VisualTestContext, direction: NavigationDirection, x: f32, y: f32) {
    let position = point(px(x), px(y));
    let button = MouseButton::Navigate(direction);
    w.simulate_mouse_down(position, button, Default::default());
    w.simulate_mouse_up(position, button, Default::default());
    w.run_until_parked();
}

#[gpui::test]
fn pointer_routes_to_the_visible_webview_or_page_without_stealing_recorded_input(cx: &mut TestAppContext) {
    fixture::init(cx);
    let (view, w) = cx.add_window_view(|_, cx| Pages::new(cx));
    w.run_until_parked();
    w.update(|_, cx| view.update(cx, |v, cx| v.show(1, cx)));
    w.run_until_parked();
    w.simulate_click(point(px(100.), px(100.)), Default::default());
    navigate(w, Back, 100., 100.);
    navigate(w, Forward, 100., 100.);
    w.update(|_, cx| {
        let v = view.read(cx);
        assert_eq!(v.page, 1);
        assert_eq!(v.web, [Back, Forward]);
        assert_eq!(v.clicks, 1);
    });
    navigate(w, Back, 20., 20.);
    w.update(|window, cx| {
        let v = view.read(cx);
        assert_eq!(v.page, 0);
        assert_eq!(v.web, [Back, Forward]);
        v.recorder.clone().focus(window, cx);
    });
    navigate(w, Forward, 50., 190.);
    w.update(|_, cx| {
        let v = view.read(cx);
        assert_eq!(v.page, 0);
        assert_eq!(v.recorded, [MouseButton::Navigate(Forward); 2]);
    });
    navigate(w, Forward, 240., 80.);
    w.update(|_, cx| assert_eq!(view.read(cx).page, 1));
}

#[gpui::test]
fn navigation_skips_removed_and_duplicate_entries_and_is_window_local(cx: &mut TestAppContext) {
    fixture::init(cx);
    let mut other = cx.clone();
    let (view, w) = cx.add_window_view(|_, cx| Pages::new(cx));
    let (second, w2) = other.add_window_view(|_, cx| Pages::new(cx));
    w.run_until_parked();
    w2.run_until_parked();
    for page in [1, 2, 1, 3] {
        w.update(|_, cx| view.update(cx, |v, cx| v.show(page, cx)));
        w.run_until_parked();
    }
    w.update(|_, cx| {
        view.update(cx, |v, cx| {
            v.removed = Some(2);
            cx.notify();
        })
    });
    w.run_until_parked();
    navigate(w2, Back, 240., 80.);
    w2.update(|_, cx| assert_eq!(second.read(cx).page, 0));
    for (direction, expected) in [
        (Back, 1),
        (Back, 0),
        (Back, 0),
        (Forward, 1),
        (Forward, 3),
        (Forward, 3),
    ] {
        navigate(w, direction, 240., 80.);
        w.update(|_, cx| assert_eq!(view.read(cx).page, expected));
    }
}

#[gpui::test]
fn stacked_dialogs_cancel_once_and_block_navigation_through_exit(cx: &mut TestAppContext) {
    fixture::init(cx);
    let mut view = None;
    let (_, w) = cx.add_window_view(|window, cx| {
        let pages = cx.new(Pages::new);
        view = Some(pages.clone());
        Root::new(pages, window, cx)
    });
    let view = view.unwrap();
    w.run_until_parked();
    let clock = w.update(|window, cx| {
        cx.set_reduce_motion(false);
        view.update(cx, |v, cx| v.show(1, cx));
        open_dialog(window, cx, |_, _| Dialog::new("lower", "下层"));
        let pages = view.clone();
        push_dialog(window, cx, move |_, _| {
            let pages = pages.clone();
            Dialog::new("upper", "上层").on_dismiss(move |_, cx| pages.update(cx, |v, _| v.clicks += 1))
        });
        cx.background_executor().clone()
    });
    w.run_until_parked();
    let settle = |w: &mut VisualTestContext| {
        clock.advance_clock(Duration::from_millis(500));
        w.update(|window, cx| window.render_frame(cx));
        w.run_until_parked();
    };
    settle(w);
    navigate(w, Back, 80., 80.);
    navigate(w, Back, 80., 80.);
    settle(w);
    assert!(w.debug_bounds("upper").is_none());
    assert!(w.debug_bounds("lower").is_some());
    navigate(w, Back, 80., 80.);
    navigate(w, Back, 80., 80.);
    settle(w);
    w.update(|window, cx| {
        assert!(!has_dialog(window, cx));
        let v = view.read(cx);
        assert_eq!(v.clicks, 1);
        assert!(v.web.is_empty());
        assert_eq!(v.page, 1);
    });
    navigate(w, Back, 240., 80.);
    w.update(|_, cx| assert_eq!(view.read(cx).page, 0));
}
