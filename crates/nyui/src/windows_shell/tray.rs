use std::io;

pub use nyui_win32::tray::{TrayConfig, TrayEvent, TrayHandle};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::{ERROR_SUCCESS, GetLastError, HWND, POINT, SetLastError};
use windows::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONEAREST, MonitorFromPoint};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_STYLE,
    GetCursorPos,
    GetWindowLongW,
    IsIconic,
    IsWindowVisible,
    SW_HIDE,
    SW_RESTORE,
    SW_SHOW,
    SWP_FRAMECHANGED,
    SWP_NOACTIVATE,
    SWP_NOZORDER,
    SetForegroundWindow,
    SetWindowLongW,
    SetWindowPos,
    ShowWindow,
    ShowWindowAsync,
    WS_CAPTION,
    WS_POPUP,
};

use super::placement::monitor_scale;
use crate::gpui::{
    App,
    Bounds,
    DevicePixels,
    DisplayId,
    Pixels,
    Size,
    Window,
    WindowBackgroundAppearance,
    WindowBounds,
    WindowKind,
    WindowOptions,
    point,
    size,
};

pub fn window_hwnd(window: &Window) -> Option<isize> {
    match HasWindowHandle::window_handle(window).ok()?.as_raw() {
        RawWindowHandle::Win32(handle) => Some(handle.hwnd.get()),
        _ => None,
    }
}

pub fn hide_window(window: &Window) -> bool {
    window_hwnd(window).is_some_and(|hwnd| unsafe { ShowWindowAsync(HWND(hwnd as _), SW_HIDE).as_bool() })
}

pub fn show_window(window: &Window) -> bool {
    TrayWindow::capture(window).is_ok_and(TrayWindow::show)
}

pub fn show_popup_menu(window: &Window, bounds: Bounds<DevicePixels>) -> io::Result<()> {
    TrayWindow::capture(window)?.show_popup_menu(bounds)
}

/// 显示、调整尺寸会同步触发 GPUI 回调。在窗口更新中取得句柄后，可在更新返回时立即调用显示方法。
pub struct TrayWindow(HWND);

impl TrayWindow {
    pub fn capture(window: &Window) -> io::Result<Self> {
        let hwnd = window_hwnd(window).ok_or_else(|| io::Error::other("无法获取原生窗口句柄"))?;
        Ok(Self(HWND(hwnd as _)))
    }

    pub fn show(self) -> bool {
        unsafe {
            let command = if IsIconic(self.0).as_bool() {
                SW_RESTORE
            } else {
                SW_SHOW
            };
            let _ = ShowWindow(self.0, command);
            let _ = SetForegroundWindow(self.0);
            IsWindowVisible(self.0).as_bool()
        }
    }

    pub fn show_popup_menu(self, bounds: Bounds<DevicePixels>) -> io::Result<()> {
        unsafe {
            let style = GetWindowLongW(self.0, GWL_STYLE) as u32;
            let popup = (style & !WS_CAPTION.0) | WS_POPUP.0;
            if style != popup {
                SetLastError(ERROR_SUCCESS);
                if SetWindowLongW(self.0, GWL_STYLE, popup as i32) == 0 && GetLastError() != ERROR_SUCCESS {
                    return Err(io::Error::last_os_error());
                }
            }
            // 隐藏弹窗的初始位置在 GPUI 内延迟生效，首帧显示前同步去掉外框并写入物理尺寸。
            let position = || {
                SetWindowPos(
                    self.0,
                    None,
                    bounds.origin.x.0,
                    bounds.origin.y.0,
                    bounds.size.width.0,
                    bounds.size.height.0,
                    SWP_FRAMECHANGED | SWP_NOACTIVATE | SWP_NOZORDER,
                )
            };
            let dpi = GetDpiForWindow(self.0);
            position()?;
            // 跨屏移动会同步触发 WM_DPICHANGED，GPUI 会把已换算的尺寸再缩放一次。
            if GetDpiForWindow(self.0) != dpi {
                position()?;
            }
        }
        if !self.show() {
            return Err(io::Error::other("无法显示托盘菜单"));
        }
        Ok(())
    }
}

pub fn popup_menu_options(width: Pixels, height: Pixels, cx: &App) -> Option<(WindowOptions, Bounds<DevicePixels>)> {
    let mut cursor = POINT::default();
    let monitor = unsafe {
        GetCursorPos(&mut cursor).ok()?;
        MonitorFromPoint(cursor, MONITOR_DEFAULTTONEAREST)
    };
    let display_id = DisplayId::new(monitor.0 as u64);
    let scale = monitor_scale(monitor);
    let work = cx.find_display(display_id)?.visible_bounds().to_device_pixels(scale);
    let bounds = menu_bounds(cursor, work, size(width, height).to_device_pixels(scale))?;
    let options = WindowOptions {
        show: false,
        focus: false,
        display_id: Some(display_id),
        window_bounds: Some(WindowBounds::Windowed(bounds.to_pixels(scale))),
        titlebar: None,
        kind: WindowKind::PopUp,
        window_background: WindowBackgroundAppearance::Transparent,
        is_resizable: false,
        is_minimizable: false,
        is_movable: false,
        ..Default::default()
    };
    Some((options, bounds))
}

fn menu_bounds(
    cursor: POINT,
    work: Bounds<DevicePixels>,
    requested: Size<DevicePixels>,
) -> Option<Bounds<DevicePixels>> {
    let size = requested.min(&work.size);
    let (w, h) = (size.width.0, size.height.0);
    if w <= 0 || h <= 0 {
        return None;
    }
    let left = (cursor.x - w / 2).clamp(work.left().0, work.right().0 - w);
    let above = cursor.y - h;
    let top = if above >= work.top().0 { above } else { cursor.y };
    let top = top.clamp(work.top().0, work.bottom().0 - h);
    Some(Bounds::new(point(DevicePixels(left), DevicePixels(top)), size))
}

#[cfg(test)]
#[path = "../tests/windows_shell/tray.rs"]
mod tests;
