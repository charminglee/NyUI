use crate::UiConfig;
use crate::gpui::TestAppContext;
use crate::motion::ReduceMotionPreference;

pub(crate) fn init(cx: &mut TestAppContext) {
    cx.update(|cx| {
        let mut config = UiConfig::default();
        config.reduce_motion = ReduceMotionPreference::Reduce;
        crate::init(config, cx).unwrap();
    });
}
