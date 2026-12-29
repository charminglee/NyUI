use std::time::Duration;

use gpui_kit::base::motion::{Easing, Transition};

#[derive(Clone, Debug)]
pub struct MotionSpec {
    pub duration: Duration,
    pub easing:   Easing,
}

impl MotionSpec {
    pub fn new(ms: u64, easing: Easing) -> Self {
        Self {
            duration: Duration::from_millis(ms),
            easing,
        }
    }

    pub fn transition(&self) -> Transition {
        Transition::new(self.duration).easing(self.easing.clone())
    }
}

#[derive(Clone, Debug)]
pub struct PresenceSpec {
    pub enter: MotionSpec,
    pub exit:  MotionSpec,
}

impl PresenceSpec {
    pub fn new(enter_ms: u64, exit_ms: u64) -> Self {
        Self {
            enter: MotionSpec::new(enter_ms, Easing::EaseOut),
            exit:  MotionSpec::new(exit_ms, Easing::EaseOut),
        }
    }
}

#[derive(Clone, Debug)]
pub struct MotionTokens {
    pub fast:     MotionSpec,
    pub normal:   MotionSpec,
    pub slow:     MotionSpec,
    pub hover:    MotionSpec,
    pub press:    MotionSpec,
    pub slide:    MotionSpec,
    pub popover:  PresenceSpec,
    pub dialog:   PresenceSpec,
    pub toast:    PresenceSpec,
    pub theme:    MotionSpec,
    pub progress: MotionSpec,
    pub ripple:   MotionSpec,
    pub sweep:    Duration,
    pub cycle:    Duration,
    pub spin:     Duration,
}

impl Default for MotionTokens {
    fn default() -> Self {
        let feedback = Easing::CubicBezier {
            x1: 0.,
            y1: 0.,
            x2: 0.58,
            y2: 1.,
        };
        let slide = Easing::CubicBezier {
            x1: 0.25,
            y1: 0.7,
            x2: 0.35,
            y2: 1.,
        };
        Self {
            fast:     MotionSpec::new(140, Easing::EaseOut),
            normal:   MotionSpec::new(240, Easing::EaseOut),
            slow:     MotionSpec::new(360, Easing::EaseOut),
            hover:    MotionSpec::new(140, feedback.clone()),
            press:    MotionSpec::new(70, feedback),
            slide:    MotionSpec::new(240, slide),
            popover:  PresenceSpec::new(200, 120),
            dialog:   PresenceSpec::new(280, 160),
            toast:    PresenceSpec::new(300, 200),
            theme:    MotionSpec::new(480, Easing::EaseInOut),
            progress: MotionSpec::new(140, Easing::Linear),
            ripple:   MotionSpec::new(620, Easing::EaseOut),
            sweep:    Duration::from_millis(1400),
            cycle:    Duration::from_secs(6),
            spin:     Duration::from_secs(1),
        }
    }
}
