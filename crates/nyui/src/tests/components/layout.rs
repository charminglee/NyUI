use crate::components::{Card, Divider, EmptyState, Section, SettingRow};
use crate::gpui::{
    self,
    Context,
    InteractiveElement as _,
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
fn sections_keep_their_actions_and_respect_the_parent_width(cx: &mut TestAppContext) {
    struct Settings;
    impl Render for Settings {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            Card::new().w(px(300.)).child(
                Section::new("设置")
                    .action(div().debug_selector(|| "action".into()).child("重置"))
                    .child(
                        SettingRow::new("自动更新", div().debug_selector(|| "control".into()).child("关闭"))
                            .description("只在联网时检查"),
                    )
                    .child(Divider::new())
                    .child(
                        EmptyState::new("暂无更新")
                            .image(div().debug_selector(|| "image".into()).size(px(24.)))
                            .action(div().debug_selector(|| "retry".into()).child("重试")),
                    ),
            )
        }
    }

    fixture::init(cx);
    let (_, cx) = cx.add_window_view(|_, _| Settings);
    let action = cx.debug_bounds("action").unwrap();
    let control = cx.debug_bounds("control").unwrap();
    let image = cx.debug_bounds("image").unwrap();
    let retry = cx.debug_bounds("retry").unwrap();
    assert!(action.bottom() <= control.top());
    assert!(control.bottom() < image.top());
    assert!(image.bottom() < retry.top());
    assert_eq!(action.right(), control.right());
    assert!(control.right() < px(300.));
    assert_eq!(image.center().x, px(150.));
}
