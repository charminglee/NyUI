use std::io;
use std::os::windows::io::{FromRawHandle, OwnedHandle};

use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError, LPARAM, WPARAM};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow,
    FindWindowW,
    GetWindowThreadProcessId,
    IsIconic,
    IsWindowVisible,
    PostMessageW,
    SW_RESTORE,
    SetForegroundWindow,
    ShowWindow,
    WM_APP,
};
use windows::core::{HSTRING, w};

pub(crate) const WAKE_MESSAGE: u32 = WM_APP + 2;

#[derive(Debug)]
pub struct InstanceGuard {
    _mutex: OwnedHandle,
}

#[non_exhaustive]
#[derive(Debug)]
pub enum InstanceAcquire {
    Primary(InstanceGuard),
    AlreadyRunning,
}

pub fn acquire_single_instance(mutex_name: &str) -> io::Result<InstanceAcquire> {
    if mutex_name.is_empty() || mutex_name.contains('\0') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "单实例锁名称不能为空或包含空字符",
        ));
    }
    let name = HSTRING::from(mutex_name);
    // 成功也要立即读取错误码。已有实例时，同样需要释放这次打开的句柄。
    let (mutex, existing) = unsafe {
        let handle = CreateMutexW(None, false, &name)?;
        let existing = GetLastError() == ERROR_ALREADY_EXISTS;
        (OwnedHandle::from_raw_handle(handle.0), existing)
    };
    if existing {
        Ok(InstanceAcquire::AlreadyRunning)
    } else {
        Ok(InstanceAcquire::Primary(InstanceGuard { _mutex: mutex }))
    }
}

pub fn wake_existing(message_window_name: &str, fallback_window_title: Option<&str>) -> bool {
    unsafe {
        if !message_window_name.is_empty()
            && !message_window_name.contains('\0')
            && let Ok(hwnd) = FindWindowW(w!("STATIC"), &HSTRING::from(message_window_name))
        {
            let mut pid = 0;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            if pid != 0 {
                let _ = AllowSetForegroundWindow(pid);
                if PostMessageW(Some(hwnd), WAKE_MESSAGE, WPARAM(0), LPARAM(0)).is_ok() {
                    return true;
                }
            }
        }
        let Some(title) = fallback_window_title.filter(|s| !s.is_empty() && !s.contains('\0')) else {
            return false;
        };
        let Ok(hwnd) = FindWindowW(None, &HSTRING::from(title)) else {
            return false;
        };
        if !IsWindowVisible(hwnd).as_bool() {
            return false;
        }
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        SetForegroundWindow(hwnd).as_bool()
    }
}

#[cfg(test)]
#[path = "tests/instance.rs"]
mod tests;
