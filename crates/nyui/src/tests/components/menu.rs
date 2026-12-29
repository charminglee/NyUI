use crate::components::{Button, ContextMenu};
use crate::gpui::{
    self,
    Context,
    IntoElement,
    ParentElement as _,
    Render,
    ScrollDelta,
    ScrollEvent,
    Styled as _,
    TestAppContext,
    Window,
    div,
    point,
    px,
    size,
};
use crate::tests::fixture;

#[gpui::test]
fn anchored_dynamic_menu_stays_in_bounds_and_scrolls_without_shadow(cx: &mut TestAppContext) {
    struct Popup;
    impl Render for Popup {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let items = div()
                .flex()
                .flex_col()
                .children((0..20).map(|i| Button::new(("action", i as usize)).label(format!("第 {i} 项"))));
            div().size_full().child(
                ContextMenu::new(("context", 5usize), point(px(255.), px(185.)), px(180.), items)
                    .shadow(false)
                    .progress(1., false),
            )
        }
    }
    fixture::init(cx);
    let (_, cx) = cx.add_window_view(|_, _| Popup);
    cx.simulate_resize(size(px(260.), px(190.)));
    cx.run_until_parked();
    let menu = cx.debug_bounds("context-5").unwrap();
    assert!(menu.left() >= px(0.) && menu.right() <= px(260.));
    assert!(menu.top() >= px(0.) && menu.bottom() <= px(190.));
    assert!(menu.size.width >= px(170.));
    let first = cx.debug_bounds("action-0").unwrap();
    cx.simulate_event(ScrollEvent {
        position: menu.center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(-96.))),
        ..Default::default()
    });
    assert!(
        cx.debug_bounds("action-0")
            .is_none_or(|bounds| bounds.top() < first.top())
    );
}
