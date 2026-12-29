use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui_kit::base::motion::Timing;
use gpui_kit::{App, Global, Subscription, Window, WindowId};

use super::{ResolvedTheme, ThemeError, ThemeId, ThemeRegistry};
use crate::adapter;

struct ThemeTransition {
    from:   Rc<ResolvedTheme>,
    to:     Rc<ResolvedTheme>,
    start:  Instant,
    timing: Timing,
}

struct Driver {
    id:          WindowId,
    _visibility: Subscription,
}

pub struct ThemeManager {
    registry:   ThemeRegistry,
    epoch:      Instant,
    visible:    Rc<ResolvedTheme>,
    transition: Option<ThemeTransition>,
    driver:     Option<Rc<Driver>>,
    _closed:    Subscription,
}

impl Global for ThemeManager {}

impl ThemeManager {
    pub fn install(registry: ThemeRegistry, initial: ThemeId, cx: &mut App) -> Result<(), ThemeError> {
        let visible = registry.get(&initial)?;
        let closed = cx.on_window_closed(|cx, id| Self::handoff(id, cx));
        cx.set_global(Self {
            registry,
            epoch: cx.background_executor().now(),
            visible,
            transition: None,
            driver: None,
            _closed: closed,
        });
        Self::sync(true, cx);
        Ok(())
    }

    pub fn current(cx: &App) -> Rc<ResolvedTheme> {
        cx.global::<Self>().visible.clone()
    }

    pub fn registry(cx: &App) -> &ThemeRegistry {
        &cx.global::<Self>().registry
    }

    pub fn target(cx: &App) -> ThemeId {
        let manager = cx.global::<Self>();
        manager
            .transition
            .as_ref()
            .map_or(&manager.visible, |t| &t.to)
            .id
            .clone()
    }

    pub fn cycle_phase(now: Instant, period: Duration, cx: &App) -> f32 {
        if period.is_zero() || cx.reduce_motion() {
            return 0.;
        }
        let elapsed = now.saturating_duration_since(cx.global::<Self>().epoch);
        (elapsed.as_secs_f64() / period.as_secs_f64()).fract() as f32
    }

    pub fn switch_to(id: &ThemeId, cx: &mut App) -> Result<(), ThemeError> {
        let to = Self::registry(cx).get(id)?;
        let spec = &to.motion.theme;
        if cx.reduce_motion() || spec.duration.is_zero() || cx.windows().is_empty() {
            let manager = cx.global_mut::<Self>();
            manager.transition = None;
            manager.driver = None;
            manager.visible = to;
            Self::sync(true, cx);
        } else if *id != Self::target(cx) {
            let start = cx.background_executor().now();
            let manager = cx.global_mut::<Self>();
            manager.transition = Some(ThemeTransition {
                from: manager.visible.clone(),
                timing: Timing::new(spec.duration).ease(spec.easing.clone()),
                to,
                start,
            });
            if manager.driver.is_none() {
                // 事件回调期间 GPUI 暂时取走当前窗口，等它归还后再选驱动窗口。
                cx.defer(Self::attach);
            }
            Self::sync(true, cx);
        }
        Ok(())
    }

    fn attach(cx: &mut App) {
        let manager = cx.global::<Self>();
        if manager.transition.is_none() || manager.driver.is_some() {
            return;
        }
        for handle in cx.windows() {
            if handle
                .update(cx, |_, window, cx| {
                    if !window.is_visible() {
                        return false;
                    }
                    let id = handle.window_id();
                    let visibility = window.observe_window_visibility(move |visibility, _, cx| {
                        if !visibility.is_visible() {
                            Self::handoff(id, cx);
                        }
                    });
                    let driver = Rc::new(Driver {
                        id,
                        _visibility: visibility,
                    });
                    cx.global_mut::<Self>().driver = Some(driver.clone());
                    Self::schedule(&driver, window);
                    true
                })
                .unwrap_or(false)
            {
                return;
            }
        }
        Self::finish(cx);
    }

    fn handoff(id: WindowId, cx: &mut App) {
        let manager = cx.global_mut::<Self>();
        if manager.driver.as_ref().is_some_and(|d| d.id == id) {
            manager.driver = None;
            cx.defer(Self::attach);
        }
    }

    fn schedule(driver: &Rc<Driver>, window: &Window) {
        // 隐藏窗口重新显示时，旧的帧回调可能仍在队列中。
        let driver = Rc::downgrade(driver);
        window.on_next_frame(move |window, cx| {
            let Some(driver) = driver.upgrade() else { return };
            if !window.is_visible() {
                Self::handoff(driver.id, cx);
                return;
            }
            let now = cx.background_executor().now();
            let manager = cx.global::<Self>();
            let Some(t) = &manager.transition else { return };
            let sample = t.timing.sample(now.saturating_duration_since(t.start));
            if sample.finished || cx.reduce_motion() {
                Self::finish(cx);
                return;
            }
            let p = sample.directed_progress.clamp(0., 1.);
            let frame = ResolvedTheme {
                colors: t.from.colors.blend(t.to.colors, p),
                syntax: t.from.syntax.blend(t.to.syntax, p),
                elevation: t.from.elevation.blend(&t.to.elevation, p),
                extensions: t.from.extensions.blend(&t.to.extensions, p),
                ..(*t.from).clone()
            };
            cx.global_mut::<Self>().visible = Rc::new(frame);
            Self::sync(false, cx);
            Self::schedule(&driver, window);
        });
    }

    fn finish(cx: &mut App) {
        let manager = cx.global_mut::<Self>();
        manager.driver = None;
        if let Some(t) = manager.transition.take() {
            manager.visible = t.to;
            Self::sync(true, cx);
        }
    }

    fn sync(layout: bool, cx: &mut App) {
        adapter::sync(&Self::current(cx), layout, cx);
        cx.refresh_windows();
    }
}
