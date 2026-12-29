use crate::components::Segmented;
use crate::gpui::test::TestWindowExt as _;
use crate::gpui::{
    self,
    Context,
    ElementId,
    IntoElement,
    ParentElement as _,
    Render,
    Role,
    Styled as _,
    TestAppContext,
    Window,
    div,
    px,
};
use crate::tests::fixture;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mode {
    Free,
    Locked,
    Tactile,
}

struct Modes {
    selected: Mode,
    changes:  usize,
}

impl Render for Modes {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .w(px(300.))
            .child(
                Segmented::new(("wheel", 0usize), self.selected)
                    .label("滚轮模式")
                    .full_width(true)
                    .option("自由", Mode::Free)
                    .option_disabled("停用", Mode::Locked, true)
                    .option("触觉", Mode::Tactile)
                    .on_change(cx.listener(|this, &value, _, cx| {
                        this.selected = value;
                        this.changes += 1;
                        cx.notify();
                    })),
            )
            .child(
                Segmented::new(("wheel", 1usize), Mode::Free)
                    .options([("自由", Mode::Free), ("触觉", Mode::Tactile)])
                    .chips(true)
                    .wrap(true)
                    .disabled(true)
                    .on_change(|_, _, _| panic!("禁用组不应触发回调")),
            )
    }
}

#[gpui::test]
fn selection_is_controlled_and_keyboard_skips_disabled_segments(cx: &mut TestAppContext) {
    fixture::init(cx);
    let (view, cx) = cx.add_window_view(|_, _| Modes {
        selected: Mode::Free,
        changes:  0,
    });
    cx.update(|window, cx| {
        window.render_frame(cx);
        let segment = |group: usize, index: usize| (ElementId::from(("wheel", group)), format!("segment-{index}"));
        assert_eq!(window.find(segment(0, 0)).role(), Some(Role::Button));
        assert_eq!(window.find(segment(0, 0)).checked(), Some(true));
        assert_eq!(window.find(segment(0, 1)).disabled(), Some(true));
        assert_eq!(window.find(segment(0, 2)).label(), Some("触觉"));
        window.click(segment(0, 1), cx);
        window.click(segment(0, 0), cx);
        window.press("right", cx);
        assert_eq!(window.find(segment(0, 2)).focused(), Some(true));
        assert_eq!(view.read(cx).changes, 0);
        window.press("space", cx);
        assert_eq!(view.read(cx).selected, Mode::Tactile);
        assert_eq!(window.find(segment(0, 0)).checked(), Some(false));
        assert_eq!(window.find(segment(0, 2)).checked(), Some(true));
        window.press("right", cx);
        window.press("enter", cx);
        assert_eq!(view.read(cx).selected, Mode::Free);
        window.click(segment(0, 2), cx);
        assert_eq!(view.read(cx).changes, 3);
        assert_eq!(view.read(cx).selected, Mode::Tactile);
        window.click(segment(1, 1), cx);
        assert_eq!(window.find(segment(1, 0)).checked(), Some(true));
        assert_eq!(window.find(segment(1, 1)).disabled(), Some(true));
    });
}
