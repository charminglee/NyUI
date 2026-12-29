use crate::components::{Badge, StatusDot, StatusTone};
use crate::gpui::base::test_support::texts;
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
};
use crate::tests::fixture;

#[gpui::test]
fn status_markers_fit_custom_metrics_and_preserve_labels(cx: &mut TestAppContext) {
    struct Row;
    impl Render for Row {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .child(
                    StatusDot::new(("changed", 1usize), "已修改")
                        .size(px(7.))
                        .tone(StatusTone::Warning),
                )
                .child(Badge::new("新版本").id("version").tone(StatusTone::Success))
                .child(Badge::new("作者"))
        }
    }
    fixture::init(cx);
    let (_, cx) = cx.add_window_view(|_, _| Row);
    assert_eq!(cx.debug_bounds("changed-1").unwrap().size.width, px(7.));
    assert!(cx.debug_bounds("version").unwrap().size.width > px(7.));
    cx.update(|window, _| {
        let items = texts(window);
        for label in ["作者", "新版本"] {
            assert!(items.iter().any(|text| text.text() == label));
        }
    });
}
