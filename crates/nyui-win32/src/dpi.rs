use std::io;

use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint};
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
    GetDpiForMonitor,
    MDT_EFFECTIVE_DPI,
    SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, GetCursorPos, GetWindowRect};
use windows::core::w;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct ScreenRect {
    pub left:   i32,
    pub top:    i32,
    pub right:  i32,
    pub bottom: i32,
}

impl From<RECT> for ScreenRect {
    fn from(r: RECT) -> Self {
        Self {
            left:   r.left,
            top:    r.top,
            right:  r.right,
            bottom: r.bottom,
        }
    }
}

impl ScreenRect {
    pub fn from_origin((x, y): (i32, i32), (width, height): (i32, i32)) -> Self {
        Self {
            left:   x,
            top:    y,
            right:  x.saturating_add(width),
            bottom: y.saturating_add(height),
        }
    }

    pub fn size(self) -> (i32, i32) {
        (
            self.right.saturating_sub(self.left).max(0),
            self.bottom.saturating_sub(self.top).max(0),
        )
    }

    pub fn center(self) -> (i32, i32) {
        (self.left.midpoint(self.right), self.top.midpoint(self.bottom))
    }

    pub fn contains(self, (x, y): (i32, i32)) -> bool {
        (self.left..self.right).contains(&x) && (self.top..self.bottom).contains(&y)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MonitorMetrics {
    pub work_area:    ScreenRect,
    pub monitor_area: ScreenRect,
    pub dpi:          u32,
}

impl MonitorMetrics {
    pub fn px(self, dip: f32) -> i32 {
        (dip * self.dpi as f32 / 96.).round() as i32
    }
}

/// 在进程创建首个窗口前调用。清单已设置 DPI 感知时保留现有配置。
pub fn enable_per_monitor_v2() {
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
}

pub fn monitor_at_point(x: i32, y: i32) -> MonitorMetrics {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let (mut dpi, mut dpi_y) = (96, 96);
    unsafe {
        let monitor = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
        let _ = GetMonitorInfoW(monitor, &mut info);
        if GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut dpi_y).is_err() || dpi == 0 {
            dpi = 96;
        }
    }
    MonitorMetrics {
        work_area: info.rcWork.into(),
        monitor_area: info.rcMonitor.into(),
        dpi,
    }
}

pub fn primary_monitor() -> MonitorMetrics {
    monitor_at_point(0, 0)
}

pub fn taskbar_hwnd() -> Option<isize> {
    unsafe { FindWindowW(w!("Shell_TrayWnd"), None) }
        .ok()
        .map(|hwnd| hwnd.0 as isize)
}

pub fn window_rect(hwnd: isize) -> io::Result<ScreenRect> {
    let mut r = RECT::default();
    unsafe {
        GetWindowRect(HWND(hwnd as _), &mut r)?;
    }
    Ok(r.into())
}

pub fn cursor_position() -> io::Result<(i32, i32)> {
    let mut p = POINT::default();
    unsafe {
        GetCursorPos(&mut p)?;
    }
    Ok((p.x, p.y))
}
