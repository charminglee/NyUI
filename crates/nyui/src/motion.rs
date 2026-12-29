pub use gpui_kit::base::motion::*;
pub use gpui_kit::base::{ReduceMotionPreference, set_reduce_motion_preference};

use crate::gpui::{App, Bounds, Hsla, Pixels, Rgba, Window};
use crate::tokens::PresenceSpec;

pub type NavHighlightState = TransitionState<Bounds<Pixels>>;

pub fn mix_color(a: Hsla, b: Hsla, t: f32) -> Hsla {
    if t <= 0.0 || t.is_nan() || a == b {
        return a;
    }
    if t >= 1.0 {
        return b;
    }
    let (a, b) = (Rgba::from(a), Rgba::from(b));
    Rgba {
        r: a.r.interpolate(&b.r, t),
        g: a.g.interpolate(&b.g, t),
        b: a.b.interpolate(&b.b, t),
        a: a.a.interpolate(&b.a, t),
    }
    .into()
}

pub fn presence_pair(
    id: impl Into<TransitionId>,
    present: bool,
    spec: PresenceSpec,
    window: &mut Window,
    cx: &mut App,
) -> PresenceSample {
    let curve = if present { spec.enter } else { spec.exit };
    Presence::new(id, present)
        .transition(curve.transition())
        .sample(window, cx)
}
