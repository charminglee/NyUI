use std::time::Duration;

use super::{Bounds, HighlightEffect, HighlightPaint, Ripple, ThemeManager, point, px, ripple_paths};
use crate::components::{NavList, NavigationItem, Surface};
use crate::gpui::test::TestWindowExt as _;
use crate::gpui::{
    self,
    Context,
    IntoElement,
    ParentElement as _,
    Render,
    SharedString,
    Styled as _,
    TestAppContext,
    Window,
    div,
    size,
};
use crate::tests::fixture;

struct Preview {
    active: SharedString,
    ripple: Option<Ripple>,
}

impl Render for Preview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = ThemeManager::current(cx).colors;
        let nav = NavList::new("list").active_key(Some(self.active.clone())).items([
            NavigationItem::new("one", "第一项").number(1),
            NavigationItem::new("two", "第二项")
                .count(2)
                .on_select(cx.listener(|this, _, _, cx| {
                    this.active = "two".into();
                    cx.notify();
                })),
            NavigationItem::new("blocked", "已禁用")
                .disabled(true)
                .on_select(|_, _, _| panic!("禁用项触发了点击")),
        ]);
        let inverse = NavigationItem::new("inverse", "反色项")
            .surface(Surface::Inverse)
            .background_layer(
                HighlightEffect::new(HighlightPaint::Gradient(colors.warning, colors.success))
                    .radius(px(8.0))
                    .border_width(px(2.0))
                    .ripple(self.ripple),
            )
            .on_select(cx.listener(|this, event, _, cx| {
                this.ripple = Some(Ripple::from_click(event, cx));
                cx.notify();
            }));
        div()
            .w(px(240.0))
            .child(nav)
            .child(div().bg(colors.inverse_surface).child(inverse))
    }
}

#[gpui::test]
fn panel_highlight_moves_and_inverse_activation_starts_a_ripple(cx: &mut TestAppContext) {
    fixture::init(cx);
    cx.update(|cx| cx.set_reduce_motion(false));
    let (view, cx) = cx.add_window_view(|_, _| Preview {
        active: "one".into(),
        ripple: None,
    });
    cx.run_until_parked();
    let clock = cx.update(|_, cx| cx.background_executor().clone());
    let highlight = |window: &Window, cx: &gpui::App| {
        let color = ThemeManager::current(cx).colors.highlight;
        window
            .painted_quads()
            .into_iter()
            .find(|q| q.background == color.into())
            .unwrap()
            .bounds
            .origin
            .y
            .as_f32()
            / window.scale_factor()
    };
    let (top, bottom) = cx.update(|window, cx| {
        window.render_frame(cx);
        let top = window.find("one").bounds().top().as_f32();
        let bottom = window.find("two").bounds().top().as_f32();
        assert_eq!(highlight(window, cx), top);
        window.click("two", cx);
        assert_eq!(window.find("two").selected(), Some(true));
        assert_eq!(highlight(window, cx), top);
        (top, bottom)
    });
    clock.advance_clock(Duration::from_millis(120));
    cx.update(|window, cx| {
        window.render_frame(cx);
        let y = highlight(window, cx);
        assert!(top < y && y < bottom);
    });
    clock.advance_clock(Duration::from_millis(120));
    cx.update(|window, cx| {
        window.render_frame(cx);
        assert_eq!(highlight(window, cx), bottom);
        window.click("blocked", cx);
        window.click("inverse", cx);
        assert_eq!(
            view.read(cx).ripple.unwrap().origin,
            window.find("inverse").bounds().center()
        );
    });
}

#[gpui::test]
fn cycle_requests_frames_only_while_visible_and_active(cx: &mut TestAppContext) {
    struct Cycle;

    impl Render for Cycle {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let c = ThemeManager::current(cx).colors;
            div().size_full().child(HighlightEffect::new(HighlightPaint::Cycle([
                c.accent, c.warning, c.success, c.danger,
            ])))
        }
    }

    fixture::init(cx);
    cx.update(|cx| cx.set_reduce_motion(false));
    let (_, cx) = cx.add_window_view(|_, _| Cycle);
    let frames = |window: &mut Window, cx: &mut gpui::App| {
        window.simulate_next_frame(cx);
        window.render_frame(cx);
        window.simulate_next_frame(cx)
    };
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    assert!(cx.update(frames) > 0);
    cx.deactivate_window();
    assert_eq!(cx.update(frames), 0);
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    assert!(cx.update(frames) > 0);
    cx.simulate_visibility_change(gpui::WindowVisibility::Hidden);
    assert_eq!(cx.update(frames), 0);
    cx.simulate_visibility_change(gpui::WindowVisibility::Visible);
    assert!(cx.update(frames) > 0);
    cx.update(|_, cx| cx.set_reduce_motion(true));
    assert_eq!(cx.update(frames), 0);
}

#[gpui::test]
fn ripple_clips_to_rounded_corners_and_omits_fully_hidden_wavefronts() {
    let bounds = Bounds::new(point(px(0.0), px(0.0)), size(px(180.0), px(44.0)));
    let paths = |x, y, r| ripple_paths(bounds, px(8.0), point(px(x), px(y)), px(r));
    assert!(paths(90.0, 22.0, 8.0).unwrap().1.is_some());
    assert!(paths(165.0, 22.0, 80.0).unwrap().1.is_some());
    assert!(paths(90.0, 22.0, 240.0).unwrap().1.is_none());
    assert!(paths(0.5, 0.5, 1.0).is_none());
    assert!(paths(-20.0, 20.0, 5.0).is_none());
}
