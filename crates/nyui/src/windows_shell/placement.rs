use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{HMONITOR, MONITOR_DEFAULTTONEAREST, MonitorFromWindow};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClientRect,
    GetWindowPlacement,
    IsWindowVisible,
    SW_SHOWMAXIMIZED,
    SW_SHOWMINIMIZED,
    SW_SHOWNOACTIVATE,
    SetWindowPlacement,
    USER_DEFAULT_SCREEN_DPI,
    WINDOWPLACEMENT,
    WPF_RESTORETOMAXIMIZED,
};

use super::tray::window_hwnd;
use crate::gpui::{App, Bounds, DisplayId, Pixels, Point, Size, Window, WindowBounds, point, px, size};

/// 还原外框的逻辑像素坐标，原点相对目标显示器的工作区。
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SavedPlacement {
    pub display_uuid: Option<String>,
    pub x:            f32,
    pub y:            f32,
    pub width:        f32,
    pub height:       f32,
    pub maximized:    bool,
}

#[derive(Debug)]
pub struct RestoredWindow {
    pub display_id: Option<DisplayId>,
    pub bounds:     WindowBounds,
    work:           Option<Bounds<Pixels>>,
    scale:          f32,
    maximized:      bool,
    client_size:    bool,
}

pub(super) fn monitor_scale(monitor: HMONITOR) -> f32 {
    let (mut x, mut y) = (0, 0);
    if unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y) }.is_ok() && x > 0 {
        x as f32 / USER_DEFAULT_SCREEN_DPI as f32
    } else {
        1.
    }
}

pub fn plan_restore(
    saved: Option<&SavedPlacement>,
    default_size: Size<Pixels>,
    min_size: Size<Pixels>,
    cx: &App,
) -> RestoredWindow {
    let matched = saved.and_then(|s| s.display_uuid.as_deref()).and_then(|uuid| {
        cx.displays()
            .into_iter()
            .find(|display| display.uuid().is_ok_and(|id| id.to_string().eq_ignore_ascii_case(uuid)))
    });
    let offset = saved
        .filter(|s| matched.is_some() && s.x.is_finite() && s.y.is_finite())
        .map(|s| point(px(s.x), px(s.y)));
    let display = matched.or_else(|| cx.primary_display());
    let display_id = display.as_ref().map(|display| display.id());
    let mut target = default_size;
    if let Some(saved) = saved {
        if saved.width.is_finite() && saved.width > 0. {
            target.width = px(saved.width);
        }
        if saved.height.is_finite() && saved.height > 0. {
            target.height = px(saved.height);
        }
    }
    let target = target.max(&min_size);
    // WINDOWPLACEMENT 的普通窗口坐标已扣除左侧或顶部任务栏，只有可用尺寸取自工作区。
    let work = display.map(|display| Bounds::new(display.bounds().origin, display.visible_bounds().size));
    let bounds = work.map_or_else(
        || Bounds::new(Point::default(), target),
        |work| fit(work, target, offset),
    );
    RestoredWindow {
        display_id,
        work,
        bounds: WindowBounds::Windowed(bounds),
        scale: display_id.map_or(1., |id| monitor_scale(HMONITOR(u64::from(id) as _))),
        maximized: saved.is_some_and(|s| s.maximized),
        client_size: false,
    }
}

fn fit(work: Bounds<Pixels>, target: Size<Pixels>, offset: Option<Point<Pixels>>) -> Bounds<Pixels> {
    let target = target.min(&work.size);
    let space = work.size - target;
    let offset = match offset {
        Some(p) => point(p.x.clamp(px(0.), space.width), p.y.clamp(px(0.), space.height)),
        None => point(space.width / 2., space.height / 2.),
    };
    Bounds::new(work.origin + offset, target)
}

fn placement(window: &Window) -> Option<(HWND, WINDOWPLACEMENT)> {
    let hwnd = HWND(window_hwnd(window)? as _);
    let mut state = WINDOWPLACEMENT {
        length: size_of::<WINDOWPLACEMENT>() as u32,
        ..Default::default()
    };
    unsafe { GetWindowPlacement(hwnd, &mut state) }.ok()?;
    Some((hwnd, state))
}

impl RestoredWindow {
    /// 兼容记录客户区尺寸的配置。位置仍采用普通窗口外框的工作区坐标。
    pub fn with_client_size(mut self) -> Self {
        self.client_size = true;
        self
    }

    fn normal_rect(&self, frame: Size<i32>) -> RECT {
        let mut bounds = self.bounds.get_bounds();
        if let Some(work) = self.work
            && self.client_size
        {
            let target = bounds.size + frame.map(|pixels| px(pixels as f32 / self.scale));
            bounds = fit(work, target, Some(bounds.origin - work.origin));
        }
        let physical = |value: Pixels| (value.as_f32() * self.scale).round() as i32;
        let left = physical(bounds.left());
        let top = physical(bounds.top());
        RECT {
            left,
            top,
            right: left + physical(bounds.size.width),
            bottom: top + physical(bounds.size.height),
        }
    }
}

/// 在窗口创建回调中调用。先校准跨屏创建时被系统二次缩放的普通外框，再恢复最大化。
pub fn apply_after_open(restored: RestoredWindow, window: &mut Window, cx: &App) {
    let handle = window.window_handle();
    // SetWindowPlacement 会同步派发 WM_MOVE 和 WM_SIZE，必须在 GPUI 释放窗口借用后执行。
    cx.spawn(async move |cx| {
        let Ok(Some((hwnd, mut state))) = handle.update(cx, |_, window, _| placement(window)) else {
            return;
        };
        if !unsafe { IsWindowVisible(hwnd) }.as_bool() {
            return;
        }
        let mut frame = Size::default();
        if restored.client_size {
            // 跨 DPI 后 GPUI 缓存的边框可能仍属于旧屏幕，用落稳后的实际非客户区补差。
            let outer = state.rcNormalPosition;
            let mut client = RECT::default();
            if unsafe { GetClientRect(hwnd, &mut client) }.is_ok() {
                frame = size(
                    outer.right - outer.left - (client.right - client.left),
                    outer.bottom - outer.top - (client.bottom - client.top),
                );
            }
        }
        let rect = restored.normal_rect(frame);
        if state.rcNormalPosition != rect {
            state.rcNormalPosition = rect;
            state.showCmd = SW_SHOWNOACTIVATE.0 as u32;
            let _ = unsafe { SetWindowPlacement(hwnd, &state) };
        }
        if restored.maximized {
            let _ = handle.update(cx, |_, window, _| {
                window.on_next_frame(|window, _| window.zoom_window());
            });
        }
    })
    .detach();
}

fn restore_maximized(state: &WINDOWPLACEMENT) -> bool {
    // 从最大化最小化再还原后，普通窗口仍可能保留 WPF_RESTORETOMAXIMIZED。
    state.showCmd == SW_SHOWMAXIMIZED.0 as u32
        || state.showCmd == SW_SHOWMINIMIZED.0 as u32 && state.flags.contains(WPF_RESTORETOMAXIMIZED)
}

pub fn capture(window: &Window, cx: &App) -> Option<SavedPlacement> {
    if window.is_fullscreen() {
        return None;
    }
    let (hwnd, state) = placement(window)?;
    let monitor = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
    let display = cx.find_display(DisplayId::new(monitor.0 as u64))?;
    let scale = monitor_scale(monitor);
    let origin = display.bounds().origin;
    let rect = state.rcNormalPosition;
    Some(SavedPlacement {
        display_uuid: display.uuid().ok().map(|id| id.to_string()),
        x:            rect.left as f32 / scale - origin.x.as_f32(),
        y:            rect.top as f32 / scale - origin.y.as_f32(),
        width:        (rect.right - rect.left) as f32 / scale,
        height:       (rect.bottom - rect.top) as f32 / scale,
        maximized:    restore_maximized(&state),
    })
}

#[cfg(test)]
#[path = "../tests/windows_shell/placement.rs"]
mod tests;
