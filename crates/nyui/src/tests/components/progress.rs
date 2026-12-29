use std::time::Duration;

use crate::components::{ProgressBar, ProgressTone};
use crate::gpui::prelude::FluentBuilder as _;
use crate::gpui::test::TestWindowExt as _;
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
use crate::i18n::UiStrings;
use crate::tests::fixture;
use crate::theme::ThemeManager;

struct Preview {
    value:   Option<f32>,
    animate: bool,
}

impl Render for Preview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(200.0)).child(
            ProgressBar::new("progress", "下载")
                .height(px(8.0))
                .tone(ProgressTone::Success)
                .animated(self.animate)
                .when_some(self.value, |bar, value| bar.value(value)),
        )
    }
}

#[gpui::test]
fn animates_the_fill_while_exposing_the_target_value(cx: &mut TestAppContext) {
    fixture::init(cx);
    cx.update(|cx| {
        cx.set_reduce_motion(false);
        crate::set_strings(
            UiStrings {
                progress_aria: |name, value| format!("{name}完成 {:.0}%", value.unwrap() * 100.0).into(),
                ..Default::default()
            },
            cx,
        );
    });
    let (view, cx) = cx.add_window_view(|_, _| Preview {
        value:   Some(0.2),
        animate: true,
    });
    let clock = cx.update(|_, cx| cx.background_executor().clone());
    let mut width = |value, animate| {
        cx.update(|window, cx| {
            view.update(cx, |view, _| {
                *view = Preview {
                    value: Some(value),
                    animate,
                }
            });
            window.render_frame(cx);
            let snapshot = window.find("progress");
            assert_eq!(snapshot.role(), Some(Role::ProgressIndicator));
            assert_eq!(snapshot.bounds().size.height, px(8.0));
            if value == 0.8 {
                assert_eq!(snapshot.label(), Some("下载完成 80%"));
            }
            let color = ThemeManager::current(cx).colors.success;
            window
                .painted_quads()
                .into_iter()
                .find(|quad| quad.background == color.into())
                .map_or(0.0, |quad| quad.bounds.size.width.as_f32() / window.scale_factor())
        })
    };
    assert_eq!(width(0.2, true), 40.0);
    assert_eq!(width(0.8, true), 40.0);
    clock.advance_clock(Duration::from_millis(70));
    assert!((width(0.8, true) - 100.0).abs() < 0.5);
    clock.advance_clock(Duration::from_millis(70));
    assert_eq!(width(0.8, true), 160.0);
    assert_eq!(width(0.4, false), 80.0);
    assert_eq!(width(1.5, false), 200.0);
    assert_eq!(width(f32::NAN, false), 0.0);
}

#[gpui::test]
fn sweep_requests_frames_unless_motion_is_reduced(cx: &mut TestAppContext) {
    fixture::init(cx);
    let (_, cx) = cx.add_window_view(|_, _| Preview {
        value:   None,
        animate: true,
    });
    let mut frames = |reduced| {
        cx.update(|window, cx| {
            window.simulate_next_frame(cx);
            cx.set_reduce_motion(reduced);
            window.render_frame(cx);
            assert_eq!(window.find("progress").role(), Some(Role::ProgressIndicator));
            window.simulate_next_frame(cx)
        })
    };
    assert!(frames(false) > 0);
    assert_eq!(frames(true), 0);
}
