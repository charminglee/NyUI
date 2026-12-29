use crate::components::{InlineNotice, StatusTone};
use crate::gpui::assets::IconName;
use crate::gpui::base::test_support::{snapshots, texts};
use crate::gpui::{
    self,
    Context,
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

#[gpui::test]
fn all_tones_render_with_a_spinning_icon_and_one_line_of_text(cx: &mut TestAppContext) {
    struct Notices;
    impl Render for Notices {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let notices = [
                StatusTone::Info,
                StatusTone::Success,
                StatusTone::Warning,
                StatusTone::Error,
            ];
            div()
                .w(px(180.))
                .flex()
                .flex_col()
                .children(notices.into_iter().enumerate().map(|(i, tone)| {
                    InlineNotice::new(("notice", i), "更新中".repeat(if i == 0 { 1 } else { 64 }))
                        .tone(tone)
                        .activity_icon(IconName::LoaderCircle)
                }))
        }
    }
    fixture::init(cx);
    let (_, cx) = cx.add_window_view(|_, _| Notices);
    let short = cx.debug_bounds("notice-0").unwrap();
    let long = cx.debug_bounds("notice-3").unwrap();
    assert_eq!(short.size.height, long.size.height);
    assert_eq!(long.size.width, px(180.));
    assert!(cx.debug_bounds("notice-3-activity").is_some());
    cx.update(|window, _| {
        assert_eq!(
            snapshots(window)
                .iter()
                .filter(|n| n.role() == Some(Role::Status))
                .count(),
            4
        );
        assert!(
            texts(window)
                .iter()
                .all(|t| t.bounds().size.height <= short.size.height)
        );
    });
}
