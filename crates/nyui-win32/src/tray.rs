use std::cell::Cell;
use std::io;
use std::mem::size_of;

use async_channel::{Receiver, Sender};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{
    DefSubclassProc,
    NIF_GUID,
    NIF_ICON,
    NIF_INFO,
    NIF_MESSAGE,
    NIF_TIP,
    NIIF_INFO,
    NIM_ADD,
    NIM_DELETE,
    NIM_MODIFY,
    NOTIFYICONDATAW,
    NOTIFYICONIDENTIFIER,
    RemoveWindowSubclass,
    SetWindowSubclass,
    Shell_NotifyIconGetRect,
    Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    ChangeWindowMessageFilterEx,
    CreateIcon,
    CreateWindowExW,
    DestroyIcon,
    DestroyWindow,
    GetCursorPos,
    HICON,
    IDI_APPLICATION,
    KillTimer,
    LoadIconW,
    MSGFLT_ALLOW,
    RegisterWindowMessageW,
    SetTimer,
    WM_APP,
    WM_CLOSE,
    WM_LBUTTONUP,
    WM_MOUSEMOVE,
    WM_RBUTTONUP,
    WM_TIMER,
    WS_EX_TOOLWINDOW,
    WS_POPUP,
};
use windows::core::{GUID, HSTRING, PCWSTR, w};

use super::dpi::ScreenRect;
use super::instance::WAKE_MESSAGE;

const ICON_MESSAGE: u32 = WM_APP + 1;
const HOVER_TIMER: usize = 1;
const RETRY_TIMER: usize = 2;

#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayEvent {
    PrimaryClick,
    ContextMenu,
    WakeRequested,
    TaskbarCreated,
    PointerEntered,
}

pub struct TrayConfig {
    pub message_window_name: String,
    pub tooltip:             String,
    pub icon_resource_id:    u16,
}

impl TrayConfig {
    pub fn new(message_window_name: impl Into<String>, tooltip: impl Into<String>) -> Self {
        Self {
            message_window_name: message_window_name.into(),
            tooltip:             tooltip.into(),
            icon_resource_id:    1,
        }
    }
}

fn wide_text<const N: usize>(text: &str) -> [u16; N] {
    let mut result = [0; N];
    let mut offset = 0;
    for ch in text.chars() {
        if ch == '\0' || offset + ch.len_utf16() >= N {
            break;
        }
        offset += ch.encode_utf16(&mut result[offset..]).len();
    }
    result
}

struct Callback {
    data:            Cell<NOTIFYICONDATAW>,
    registered:      Cell<bool>,
    hovering:        Cell<bool>,
    taskbar_created: u32,
    sender:          Sender<TrayEvent>,
}

impl Callback {
    fn reset_hover(&self) {
        if self.hovering.replace(false) {
            let _ = unsafe { KillTimer(Some(self.data.get().hWnd), HOVER_TIMER) };
        }
    }

    fn icon_rect(&self) -> io::Result<ScreenRect> {
        let data = self.data.get();
        let id = NOTIFYICONIDENTIFIER {
            cbSize:   size_of::<NOTIFYICONIDENTIFIER>() as u32,
            hWnd:     data.hWnd,
            uID:      data.uID,
            guidItem: data.guidItem,
        };
        Ok(unsafe { Shell_NotifyIconGetRect(&id)? }.into())
    }

    fn ensure_icon(&self) -> bool {
        let data = self.data.get();
        let registered =
            unsafe { Shell_NotifyIconW(NIM_MODIFY, &data).as_bool() || Shell_NotifyIconW(NIM_ADD, &data).as_bool() };
        // 资源管理器刚重建时可能暂未准备好接收图标。无需等待下一次设备更新。
        if !registered {
            unsafe { SetTimer(Some(data.hWnd), RETRY_TIMER, 3000, None) };
        } else if !self.registered.get() {
            let _ = unsafe { KillTimer(Some(data.hWnd), RETRY_TIMER) };
        }
        self.registered.set(registered);
        registered
    }
}

/// 在处理 Win32 消息的线程创建并持有，主窗口释放后仍可接收唤醒请求。
pub struct TrayHandle {
    callback:     Box<Callback>,
    dynamic_icon: Option<HICON>,
}

impl TrayHandle {
    pub fn create(config: TrayConfig) -> io::Result<(Self, Receiver<TrayEvent>)> {
        Self::register(config, None)
    }

    /// 使用稳定的图标标识，保留资源管理器记住的显示偏好。
    pub fn create_with_guid(config: TrayConfig, guid: u128) -> io::Result<(Self, Receiver<TrayEvent>)> {
        Self::register(config, Some(GUID::from_u128(guid)))
    }

    fn register(config: TrayConfig, guid: Option<GUID>) -> io::Result<(Self, Receiver<TrayEvent>)> {
        if config.message_window_name.is_empty() || config.message_window_name.contains('\0') {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "托盘消息窗口名称无效"));
        }
        let (sender, receiver) = async_channel::unbounded();
        unsafe {
            let module = GetModuleHandleW(None)?;
            let resource = PCWSTR(std::ptr::without_provenance(config.icon_resource_id as usize));
            let icon = LoadIconW(Some(module.into()), resource).or_else(|_| LoadIconW(None, IDI_APPLICATION))?;
            let taskbar_created = RegisterWindowMessageW(w!("TaskbarCreated"));
            if taskbar_created == 0 {
                return Err(io::Error::last_os_error());
            }
            // 使用隐藏顶层窗口，消息专用窗口收不到资源管理器重启广播。
            let hwnd = CreateWindowExW(
                WS_EX_TOOLWINDOW,
                w!("STATIC"),
                &HSTRING::from(config.message_window_name),
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                Some(module.into()),
                None,
            )?;
            // 提权运行的后台也要能接收普通权限资源管理器的重建通知。
            let _ = ChangeWindowMessageFilterEx(hwnd, taskbar_created, MSGFLT_ALLOW, None);
            let mut data = NOTIFYICONDATAW {
                cbSize: size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: hwnd,
                uID: 1,
                uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
                uCallbackMessage: ICON_MESSAGE,
                hIcon: icon,
                szTip: wide_text(&config.tooltip),
                ..Default::default()
            };
            if let Some(id) = guid {
                data.uFlags |= NIF_GUID;
                data.guidItem = id;
            }
            let tray = Self {
                dynamic_icon: None,
                callback:     Box::new(Callback {
                    data: Cell::new(data),
                    registered: Cell::new(false),
                    hovering: Cell::new(false),
                    taskbar_created,
                    sender,
                }),
            };
            let callback = std::ptr::from_ref(tray.callback.as_ref()) as usize;
            SetWindowSubclass(hwnd, Some(handle_message), 1, callback).ok()?;
            tray.ensure_icon();
            Ok((tray, receiver))
        }
    }

    /// 供同线程的原生菜单使用，仅在托盘存活期间有效。
    pub fn message_hwnd(&self) -> isize {
        self.callback.data.get().hWnd.0 as isize
    }

    /// 图标和提示一次更新。资源管理器暂时不可用时仍保留新内容，用于下一次注册。
    pub fn update_rgba(&mut self, mut rgba: Vec<u8>, width: u16, height: u16, tooltip: &str) -> io::Result<()> {
        let w = usize::from(width);
        let h = usize::from(height);
        let (pixels, tail) = rgba.as_chunks_mut::<4>();
        if w == 0 || h == 0 || pixels.len() != w * h || !tail.is_empty() {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "图标尺寸与像素数量不符"));
        }
        // Win32 的单色透明掩码按字对齐，彩色位图按 BGRA 排列。
        let stride = w.div_ceil(16) * 2;
        let mut mask = vec![0u8; stride * h];
        for (i, pixel) in pixels.iter_mut().enumerate() {
            if pixel[3] == 0 {
                mask[i / w * stride + i % w / 8] |= 0x80 >> (i % w % 8);
            }
            pixel.swap(0, 2);
        }
        let icon = unsafe { CreateIcon(None, width.into(), height.into(), 1, 32, mask.as_ptr(), rgba.as_ptr())? };
        let mut data = self.callback.data.get();
        data.hIcon = icon;
        data.szTip = wide_text(tooltip);
        self.callback.data.set(data);
        if let Some(old) = self.dynamic_icon.replace(icon) {
            unsafe { DestroyIcon(old)? };
        }
        if self.ensure_icon() {
            Ok(())
        } else {
            Err(io::Error::other("无法更新托盘图标"))
        }
    }

    pub fn icon_rect(&self) -> io::Result<ScreenRect> {
        self.callback.icon_rect()
    }

    /// 下一次收到图标上的鼠标移动时允许再次发送 PointerEntered。
    pub fn reset_hover(&self) {
        self.callback.reset_hover();
    }

    pub fn set_tooltip(&mut self, tooltip: &str) -> io::Result<()> {
        let mut data = self.callback.data.get();
        data.szTip = wide_text(tooltip);
        self.callback.data.set(data);
        if self.ensure_icon() {
            Ok(())
        } else {
            Err(io::Error::other("无法更新托盘提示"))
        }
    }

    pub fn notify(&self, title: &str, message: &str) -> bool {
        let mut data = self.callback.data.get();
        data.uFlags = (data.uFlags & NIF_GUID) | NIF_INFO;
        data.szInfoTitle = wide_text(title);
        data.szInfo = wide_text(message);
        data.dwInfoFlags = NIIF_INFO;
        unsafe { Shell_NotifyIconW(NIM_MODIFY, &data).as_bool() }
    }

    /// 上一次注册或恢复图标的结果。隐藏主窗口前仍应主动调用 ensure_icon。
    pub fn is_registered(&self) -> bool {
        self.callback.registered.get()
    }

    pub fn ensure_icon(&self) -> bool {
        self.callback.ensure_icon()
    }
}

impl Drop for TrayHandle {
    fn drop(&mut self) {
        let data = self.callback.data.get();
        unsafe {
            let _ = Shell_NotifyIconW(NIM_DELETE, &data);
            let _ = RemoveWindowSubclass(data.hWnd, Some(handle_message), 1);
            let _ = DestroyWindow(data.hWnd);
            if let Some(icon) = self.dynamic_icon.take() {
                let _ = DestroyIcon(icon);
            }
        }
    }
}

unsafe extern "system" fn handle_message(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _: usize,
    data: usize,
) -> LRESULT {
    // 子类回调与窗口同属创建线程，TrayHandle 先移除子类、销毁窗口，再释放固定地址的回调。
    let callback = unsafe { &*(data as *const Callback) };
    let event = match message {
        ICON_MESSAGE => match lparam.0 as u32 {
            WM_LBUTTONUP => TrayEvent::PrimaryClick,
            WM_RBUTTONUP => TrayEvent::ContextMenu,
            WM_MOUSEMOVE if !callback.hovering.get() => {
                callback
                    .hovering
                    .set(unsafe { SetTimer(Some(hwnd), HOVER_TIMER, 150, None) } != 0);
                TrayEvent::PointerEntered
            },
            _ => return LRESULT(0),
        },
        WM_TIMER if wparam.0 == RETRY_TIMER && !callback.registered.get() => {
            callback.ensure_icon();
            return LRESULT(0);
        },
        WM_TIMER if wparam.0 == HOVER_TIMER && callback.hovering.get() => {
            let mut p = POINT::default();
            let inside = unsafe { GetCursorPos(&mut p) }.is_ok()
                && callback.icon_rect().is_ok_and(|rect| rect.contains((p.x, p.y)));
            if !inside {
                callback.reset_hover();
            }
            return LRESULT(0);
        },
        WAKE_MESSAGE => TrayEvent::WakeRequested,
        WM_CLOSE => return LRESULT(0),
        id if id == callback.taskbar_created => {
            callback.ensure_icon();
            TrayEvent::TaskbarCreated
        },
        _ => return unsafe { DefSubclassProc(hwnd, message, wparam, lparam) },
    };
    if matches!(
        event,
        TrayEvent::PrimaryClick | TrayEvent::ContextMenu | TrayEvent::TaskbarCreated
    ) {
        callback.reset_hover();
    }
    let _ = callback.sender.try_send(event);
    LRESULT(0)
}

#[cfg(test)]
#[path = "tests/tray.rs"]
mod tests;
