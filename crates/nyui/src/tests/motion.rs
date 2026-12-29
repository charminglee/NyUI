use std::time::Duration;

use crate::gpui::test::TestWindowExt as _;
use crate::gpui::{self, Context, Empty, IntoElement, Render, TestAppContext, Window};
use crate::motion::{PresencePhase, PresenceSample, presence_pair};
use crate::tests::fixture;
use crate::theme::ThemeManager;

#[derive(Default)]
struct Preview {
    present: bool,
    sample:  Option<PresenceSample>,
}

impl Render for Preview {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let spec = ThemeManager::current(cx).motion.dialog.clone();
        self.sample = Some(presence_pair("dialog", self.present, spec, window, cx));
        Empty
    }
}

#[gpui::test]
fn dialog_reverses_without_jumping_and_reduced_motion_finishes_immediately(cx: &mut TestAppContext) {
    fixture::init(cx);
    cx.update(|cx| cx.set_reduce_motion(false));
    let (view, cx) = cx.add_window_view(|_, _| Preview::default());
    let clock = cx.update(|_, cx| cx.background_executor().clone());
    let mut sample = |present, reduced| {
        cx.update(|window, cx| {
            cx.set_reduce_motion(reduced);
            view.update(cx, |view, _| view.present = present);
            window.render_frame(cx);
            view.read(cx).sample.unwrap()
        })
    };

    assert_eq!(sample(true, false).phase, PresencePhase::Entering);
    clock.advance_clock(Duration::from_millis(140));
    let entering = sample(true, false);
    assert!(entering.progress > 0.0 && entering.progress < 1.0);
    let reversed = sample(false, false);
    assert_eq!(reversed.phase, PresencePhase::Exiting);
    assert!((reversed.progress - entering.progress).abs() < 1e-5);

    clock.advance_clock(Duration::from_millis(30));
    let exiting = sample(false, false);
    assert!(exiting.progress > 0.0 && exiting.progress < reversed.progress);
    let resumed = sample(true, false);
    assert_eq!(resumed.phase, PresencePhase::Entering);
    assert!((resumed.progress - exiting.progress).abs() < 1e-5);

    let visible = sample(true, true);
    assert_eq!((visible.phase, visible.progress), (PresencePhase::Present, 1.0));
    let hidden = sample(false, true);
    assert_eq!((hidden.phase, hidden.progress), (PresencePhase::Absent, 0.0));
    assert!(!hidden.should_render());
}
