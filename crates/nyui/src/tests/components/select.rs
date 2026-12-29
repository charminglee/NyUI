use std::time::Duration;

use crate::components::select::{dismiss_select, has_mounted_select};
use crate::components::{Button, Select, SelectMenu};
use crate::gpui::assets::IconName;
use crate::gpui::base::test_support::snapshots;
use crate::gpui::test::TestWindowExt as _;
use crate::gpui::{
    self,
    Context,
    FocusHandle,
    IntoElement,
    ParentElement as _,
    Render,
    Role,
    Styled as _,
    TestAppContext,
    VisualTestContext,
    Window,
    div,
    px,
};
use crate::tests::fixture;

struct Choices {
    focus:  FocusHandle,
    single: usize,
    many:   Vec<usize>,
}

impl Choices {
    fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            focus:  cx.focus_handle(),
            single: 0,
            many:   Vec::new(),
        }
    }
}

impl Render for Choices {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let single = SelectMenu::single(
            "single",
            self.single,
            cx.listener(|this, &value, _, cx| {
                this.single = value;
                cx.notify();
            }),
        )
        .option("red", "红", 0)
        .option("green", "绿", 1);
        let many = SelectMenu::multiple(
            "multi",
            self.many.clone(),
            cx.listener(|this, values: &[usize], _, cx| {
                this.many = values.to_vec();
                cx.notify();
            }),
        )
        .title("保留项")
        .clearable()
        .option("a", "甲", 1)
        .option_with_icon("b", "乙", 2, IconName::Check);
        div()
            .flex()
            .items_start()
            .gap(px(24.))
            .child(
                Select::new(Button::new("one").label("颜色"), "颜色")
                    .focus_handle(&self.focus)
                    .menu(single),
            )
            .child(Select::new(Button::new("many").label("多选"), "多选").menu(many))
            .child(
                Select::new(Button::new("blocked").label("禁用").disabled(true), "禁用")
                    .menu(SelectMenu::single("disabled", 1, |_, _, _| {}).option("disabled-item", "禁止", 1)),
            )
    }
}

fn click(cx: &mut VisualTestContext, id: &'static str) {
    let bounds = cx.debug_bounds(id).unwrap_or_else(|| panic!("没有找到控件「{id}」"));
    cx.simulate_click(bounds.center(), Default::default());
    cx.run_until_parked();
}

#[gpui::test]
fn single_closes_and_restores_keyboard_focus(cx: &mut TestAppContext) {
    fixture::init(cx);
    let (view, cx) = cx.add_window_view(Choices::new);
    click(cx, "blocked");
    assert!(cx.debug_bounds("disabled-item").is_none());
    click(cx, "one");
    click(cx, "green");
    assert!(cx.debug_bounds("single-options").is_none());
    cx.update(|window, cx| {
        assert_eq!(view.read(cx).single, 1);
        assert!(view.read(cx).focus.is_focused(window));
    });
    cx.simulate_keystrokes("space");
    assert!(cx.debug_bounds("single-options").is_some());
    cx.simulate_keystrokes("up enter");
    cx.update(|window, cx| {
        assert_eq!(view.read(cx).single, 0);
        assert!(view.read(cx).focus.is_focused(window));
    });
}

#[gpui::test]
fn multiple_uses_current_values_and_live_clear_label(cx: &mut TestAppContext) {
    fixture::init(cx);
    let (view, cx) = cx.add_window_view(Choices::new);
    click(cx, "many");
    click(cx, "a");
    click(cx, "b");
    cx.update(|_, cx| {
        assert_eq!(view.read(cx).many, vec![1, 2]);
        crate::set_strings(
            crate::UiStrings {
                clear: "清空选项".into(),
                ..Default::default()
            },
            cx,
        );
    });
    cx.run_until_parked();
    cx.update(|window, _| {
        let nodes = snapshots(window);
        assert!(nodes.iter().any(|n| n.label() == Some("清空选项")));
        assert_eq!(
            nodes
                .iter()
                .filter(|n| n.role() == Some(Role::ListBoxOption) && n.selected() == Some(true))
                .count(),
            2
        );
    });
    click(cx, "multi-clear");
    cx.update(|_, cx| assert!(view.read(cx).many.is_empty()));
    assert!(cx.debug_bounds("multi-options").is_some());
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("multi-options").is_none());
}

#[gpui::test]
fn same_ids_have_independent_popovers_in_two_windows(cx: &mut TestAppContext) {
    fixture::init(cx);
    let mut second = cx.clone();
    let (left, a) = cx.add_window_view(Choices::new);
    let (right, b) = second.add_window_view(Choices::new);
    click(a, "one");
    click(b, "one");
    let left_id = a.update(|window, _| window.window_handle().window_id());
    let right_id = b.update(|window, _| window.window_handle().window_id());
    a.update(|_, cx| {
        assert!(has_mounted_select(left_id, cx));
        assert!(has_mounted_select(right_id, cx));
    });
    assert!(a.debug_bounds("single-options").is_some());
    assert!(b.debug_bounds("single-options").is_some());
    a.simulate_click(gpui::point(px(560.), px(300.)), Default::default());
    a.run_until_parked();
    assert!(a.debug_bounds("single-options").is_none());
    assert!(b.debug_bounds("single-options").is_some());
    a.update(|window, cx| {
        assert!(!has_mounted_select(left_id, cx));
        assert!(has_mounted_select(right_id, cx));
        assert!(!dismiss_select(window, cx));
    });
    click(a, "one");
    click(a, "green");
    assert!(a.debug_bounds("single-options").is_none());
    assert!(b.debug_bounds("single-options").is_some());
    click(b, "red");
    b.update(|_, cx| {
        assert_eq!(left.read(cx).single, 1);
        assert_eq!(right.read(cx).single, 0);
    });
}

#[gpui::test]
fn escape_in_a_nested_select_closes_only_the_popover(cx: &mut TestAppContext) {
    struct Editor {
        dismissed: bool,
    }
    impl Render for Editor {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let view = cx.weak_entity();
            div().size_full().child(
                crate::components::Dialog::new("editor", "编辑")
                    .body(
                        Select::new(Button::new("language").label("语言"), "语言")
                            .menu(SelectMenu::single("locale", 1, |_, _, _| {}).option("zh", "中文", 1)),
                    )
                    .on_dismiss(move |_, cx| {
                        view.update(cx, |this, _| this.dismissed = true).unwrap();
                    }),
            )
        }
    }
    fixture::init(cx);
    let (view, cx) = cx.add_window_view(|_, _| Editor { dismissed: false });
    click(cx, "language");
    assert!(cx.debug_bounds("zh").is_some());
    cx.simulate_keystrokes("escape");
    assert!(cx.debug_bounds("zh").is_none());
    cx.update(|_, cx| assert!(!view.read(cx).dismissed));
    cx.simulate_keystrokes("escape");
    cx.update(|_, cx| assert!(view.read(cx).dismissed));
}

#[gpui::test]
fn clicking_the_trigger_again_dismisses_its_menu(cx: &mut TestAppContext) {
    fixture::init(cx);
    let (_, cx) = cx.add_window_view(Choices::new);
    click(cx, "one");
    assert!(cx.debug_bounds("single-options").is_some());
    click(cx, "one");
    assert!(cx.debug_bounds("single-options").is_none());
}

#[gpui::test]
fn home_and_end_move_the_active_option_before_confirmation(cx: &mut TestAppContext) {
    fixture::init(cx);
    let (view, cx) = cx.add_window_view(Choices::new);
    click(cx, "one");
    cx.simulate_keystrokes("end enter");
    cx.update(|_, cx| assert_eq!(view.read(cx).single, 1));
    click(cx, "one");
    cx.simulate_keystrokes("home enter");
    cx.update(|_, cx| assert_eq!(view.read(cx).single, 0));
}

#[gpui::test]
fn exiting_select_blocks_input_until_focus_is_restored(cx: &mut TestAppContext) {
    fixture::init(cx);
    let (view, cx) = cx.add_window_view(Choices::new);
    let (id, clock) = cx.update(|window, cx| {
        cx.set_reduce_motion(false);
        (window.window_handle().window_id(), cx.background_executor().clone())
    });
    click(cx, "one");
    clock.advance_clock(Duration::from_millis(240));
    cx.update(|window, cx| {
        window.render_frame(cx);
        assert!(dismiss_select(window, cx));
        window.render_frame(cx);
        assert!(has_mounted_select(id, cx));
        assert!(!dismiss_select(window, cx));
    });
    click(cx, "green");
    click(cx, "many");
    cx.simulate_keystrokes("down enter");
    assert!(cx.debug_bounds("multi-options").is_none());
    clock.advance_clock(Duration::from_millis(160));
    cx.update(|window, cx| window.render_frame(cx));
    cx.run_until_parked();
    cx.update(|window, cx| {
        assert_eq!(view.read(cx).single, 0);
        assert!(view.read(cx).focus.is_focused(window));
        assert!(!has_mounted_select(id, cx));
    });
}

#[gpui::test]
fn open_menu_tracks_layout_but_exit_keeps_its_last_location(cx: &mut TestAppContext) {
    struct MovingSelect(f32);
    impl Render for MovingSelect {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().flex().pl(px(self.0)).items_start().child(
                Select::new(Button::new("choose").label("选择"), "选择").menu(
                    SelectMenu::single("moving", 1, |_, _, _| {})
                        .radio()
                        .option("first", "第一项", 1),
                ),
            )
        }
    }
    fixture::init(cx);
    let (view, cx) = cx.add_window_view(|_, _| MovingSelect(100.));
    let clock = cx.update(|_, cx| {
        cx.set_reduce_motion(false);
        cx.background_executor().clone()
    });
    click(cx, "choose");
    let start = cx.debug_bounds("moving-options").unwrap().left();
    clock.advance_clock(Duration::from_millis(250));
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.0 = 200.;
            cx.notify();
        });
        window.render_frame(cx);
    });
    cx.run_until_parked();
    let settled = cx.debug_bounds("moving-options").unwrap().left();
    assert_eq!(settled - start, px(100.));
    assert!(cx.debug_bounds("first-dot").is_some());
    cx.update(|window, cx| {
        assert!(dismiss_select(window, cx));
        view.update(cx, |this, cx| {
            this.0 = 20.;
            cx.notify();
        });
        window.render_frame(cx);
    });
    assert_eq!(cx.debug_bounds("moving-options").unwrap().left(), settled);
}
