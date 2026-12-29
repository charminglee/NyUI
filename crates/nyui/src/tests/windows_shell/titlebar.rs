use std::cell::Cell;
use std::rc::Rc;

use super::*;
use crate::gpui::assets::IconName;
use crate::gpui::test::TestWindowExt as _;
use crate::gpui::{self, Role, TestAppContext, size};
use crate::tests::fixture;

#[gpui::test]
fn caption_slots_and_controls_keep_separate_hit_areas(cx: &mut TestAppContext) {
    struct Caption(usize);
    impl Render for Caption {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            TitleBar::new("window")
                .height(px(32.))
                .surface(Surface::Inverse)
                .left(div().debug_selector(|| "brand".into()).w(px(72.)).h_full())
                .center(div().debug_selector(|| "title".into()).size(px(20.)))
                .extra_control(TitleBarButton {
                    id:           "pin".into(),
                    icon:         IconName::Check.into(),
                    tooltip:      "置顶".into(),
                    danger_hover: false,
                    on_click:     Box::new(cx.listener(|view, _, _, _| view.0 += 1)),
                })
                .standard_controls(|_, _| false)
        }
    }
    fixture::init(cx);
    let (view, w) = cx.add_window_view(|_, _| Caption(0));
    for width in [800., 450.] {
        w.simulate_resize(size(px(width), px(320.)));
        w.run_until_parked();
        let drag = w.debug_bounds("window-drag").unwrap();
        let brand = w.debug_bounds("brand").unwrap();
        let title = w.debug_bounds("title").unwrap();
        assert!(brand.right() <= title.left() && title.right() <= drag.right());
        let mut edge = drag.right();
        for selector in ["window-pin", "window-min", "window-max", "window-close"] {
            let bounds = w.debug_bounds(selector).unwrap();
            assert_eq!(bounds.left(), edge);
            assert_eq!(bounds.size, size(px(46.), px(32.)));
            edge = bounds.right();
        }
        assert_eq!(edge, px(width));
    }
    w.update(|window, cx| {
        let bar = ElementId::from("window");
        for (id, label) in [
            (ElementId::from("pin"), "置顶"),
            ((bar.clone(), "min").into(), "最小化"),
            ((bar.clone(), "max").into(), "最大化"),
            ((bar.clone(), "close").into(), "关闭"),
        ] {
            let control = window.find(id);
            assert_eq!(control.role(), Some(Role::Button));
            assert_eq!(control.label(), Some(label));
        }
        crate::set_strings(
            crate::UiStrings {
                minimize: "缩至任务栏".into(),
                maximize: "放大窗口".into(),
                close: "关闭窗口".into(),
                ..Default::default()
            },
            cx,
        );
        window.render_frame(cx);
        for (id, label) in [("min", "缩至任务栏"), ("max", "放大窗口"), ("close", "关闭窗口")] {
            assert_eq!(window.find((bar.clone(), id)).label(), Some(label));
        }
        assert_eq!(window.find("pin").label(), Some("置顶"));
        window.click("pin", cx);
        window.press("enter", cx);
        assert_eq!(view.read(cx).0, 2);
    });
}

#[gpui::test]
fn close_can_be_vetoed_before_removing_the_window(cx: &mut TestAppContext) {
    struct Caption(Rc<Cell<bool>>);
    impl Render for Caption {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let attempted = self.0.clone();
            TitleBar::new(("caption", 2usize)).standard_controls(move |_, _| attempted.replace(true))
        }
    }
    fixture::init(cx);
    let attempted = Rc::new(Cell::new(false));
    let (_, w) = cx.add_window_view(|_, _| Caption(attempted.clone()));
    let close = w.debug_bounds("caption-2-close").unwrap();
    assert_eq!(close.size.height, px(36.));
    w.simulate_click(close.center(), Default::default());
    assert!(attempted.get());
    assert_eq!(w.windows().len(), 1);
    w.simulate_click(close.center(), Default::default());
    assert!(w.windows().is_empty());
}

#[gpui::test]
fn titlebars_in_one_window_keep_control_ids_and_focus_separate(cx: &mut TestAppContext) {
    struct Captions;
    impl Render for Captions {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().flex().flex_col().children((0..2usize).map(|i| {
                TitleBar::new(("caption", i))
                    .extra_control(TitleBarButton {
                        id:           "pin".into(),
                        icon:         IconName::Check.into(),
                        tooltip:      "置顶".into(),
                        danger_hover: false,
                        on_click:     Box::new(|_, _, _| {}),
                    })
                    .standard_controls(|_, _| false)
            }))
        }
    }
    fixture::init(cx);
    let (_, w) = cx.add_window_view(|_, _| Captions);
    w.update(|window, cx| {
        window.render_frame(cx);
        let first = ElementId::from(("caption", 0usize));
        let second = ElementId::from(("caption", 1usize));
        for name in ["min", "max", "close"] {
            let top = window.find((first.clone(), name));
            let bottom = window.find((second.clone(), name));
            assert_eq!(top.bounds().bottom(), bottom.bounds().top());
        }
        window.within(first.clone()).click("pin", cx);
        assert_eq!(window.within(first.clone()).find("pin").focused(), Some(true));
        assert_eq!(window.within(second.clone()).find("pin").focused(), Some(false));
        window.click((second.clone(), "close"), cx);
        assert_eq!(window.find((first, "close")).focused(), Some(false));
        assert_eq!(window.find((second, "close")).focused(), Some(true));
    });
}
