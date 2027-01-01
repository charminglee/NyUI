use crate::gpui::test::TestWindowExt as _;
use crate::gpui::{TestAppContext, anchored, canvas, deferred, point};
use crate::prelude::*;
use crate::tests::fixture;

#[gpui::test]
fn layout_outlines_follow_clipping_text_and_deferred_positions(cx: &mut TestAppContext) {
    struct Example;
    impl Render for Example {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .child(
                    div()
                        .w(px(60.))
                        .h(px(40.))
                        .overflow_hidden()
                        .child(div().flex().items_start().w(px(80.)).h(px(24.)).child("NyUI")),
                )
                .children([deferred(
                    anchored()
                        .position(point(px(140.), px(72.)))
                        .child(canvas(|_, _, _| {}, |_, _, _, _| {}).w(px(24.)).h(px(12.))),
                )])
        }
    }

    fixture::init(cx);
    let (_, window) = cx.add_window_view(|_, _| Example);
    window.update(|window, cx| {
        window.render_frame(cx);
        let quads = window.painted_quads();
        if std::env::var("NYUI_DEBUG_LAYOUT").as_deref() != Ok("1") {
            assert!(quads.is_empty());
            return;
        }
        let mut text = false;
        let mut container = false;
        let mut clipped = false;
        let mut popup = false;
        for quad in quads {
            let bounds = quad.bounds.map(|v| v.as_f32() / window.scale_factor());
            let mask = quad.content_mask.bounds.map(|v| v.as_f32() / window.scale_factor());
            match (bounds.size.width, bounds.size.height) {
                (60., 40.) => container = true,
                (80., 24.) => {
                    assert!(mask.right() <= 60.);
                    clipped = true;
                },
                (24., 12.) => {
                    assert_eq!(bounds.origin, point(140., 72.));
                    popup = true;
                },
                (w, h) if w > 0. && w < 60. && h > 0. => text = true,
                _ => {},
            }
        }
        assert!(text, "缺少文本线框");
        assert!(container, "缺少容器线框");
        assert!(clipped, "缺少被裁剪的子元素线框");
        assert!(popup, "缺少定位后的浮层线框");
    });
}

#[gpui::test]
fn context_menu_does_not_outline_its_placeholder(cx: &mut TestAppContext) {
    struct Popup;
    impl Render for Popup {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let menu = ContextMenu::new("context", point(px(160.), px(120.)), px(96.), div().size(px(32.)));
            div().size_full().child(menu.shadow(false))
        }
    }
    fixture::init(cx);
    let (_, window) = cx.add_window_view(|_, _| Popup);
    window.update(|window, cx| {
        window.render_frame(cx);
        let quads = window.painted_quads();
        assert!(!quads.is_empty());
        assert!(quads.iter().all(|quad| quad.bounds.left().as_f32() > 0.));
    });
}
