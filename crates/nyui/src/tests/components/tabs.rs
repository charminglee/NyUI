use crate::components::Tabs;
use crate::gpui::test::TestWindowExt as _;
use crate::gpui::{self, Axis, Context, ElementId, IntoElement, Render, Role, TestAppContext, Window};
use crate::tests::fixture;

struct Pages {
    axis:     Axis,
    selected: usize,
    changes:  usize,
}

impl Render for Pages {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Tabs::new(("tabs", 7usize), self.selected)
            .label("工作区")
            .axis(self.axis)
            .option("概览", 0)
            .option_disabled("下载", 1, true)
            .option("设置", 2)
            .on_change(cx.listener(|this, &value, _, cx| {
                this.selected = value;
                this.changes += 1;
                cx.notify();
            }))
    }
}

#[gpui::test]
fn arrow_keys_only_move_focus_and_skip_disabled_tabs(cx: &mut TestAppContext) {
    fixture::init(cx);
    for (axis, key) in [(Axis::Horizontal, "right"), (Axis::Vertical, "down")] {
        let (view, w) = cx.add_window_view(|_, _| Pages {
            axis,
            selected: 0,
            changes: 0,
        });
        let tab = |index| (ElementId::from(("tabs", 7usize)), format!("tab-{index}"));
        w.update(|window, cx| {
            window.render_frame(cx);
            let first = window.find(tab(0));
            assert_eq!(first.role(), Some(Role::Tab));
            assert_eq!(first.selected(), Some(true));
            assert_eq!(window.find(tab(1)).disabled(), Some(true));
            assert_eq!(window.find(tab(2)).label(), Some("设置"));
            window.click(tab(1), cx);
            window.click(tab(0), cx);
            window.press(key, cx);
            assert_eq!(window.find(tab(2)).focused(), Some(true));
            assert_eq!(view.read(cx).changes, 0);
            window.press("enter", cx);
            assert_eq!(view.read(cx).selected, 2);
            assert_eq!(window.find(tab(2)).selected(), Some(true));
            window.press(key, cx);
            assert_eq!(window.find(tab(0)).focused(), Some(true));
            window.press("end", cx);
            assert_eq!(window.find(tab(2)).focused(), Some(true));
            window.press("home", cx);
            window.press("space", cx);
            assert_eq!(view.read(cx).changes, 2);
            assert_eq!(view.read(cx).selected, 0);
        });
    }
}
