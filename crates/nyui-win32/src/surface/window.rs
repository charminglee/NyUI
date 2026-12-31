use std::cell::{Cell, RefCell};
use std::{io, ptr};

use windows::Win32::Foundation::{COLORREF, E_INVALIDARG, HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA,
    AC_SRC_OVER,
    BI_RGB,
    BITMAPINFO,
    BITMAPINFOHEADER,
    BLENDFUNCTION,
    CreateCompatibleDC,
    CreateDIBSection,
    DIB_RGB_COLORS,
    DeleteDC,
    DeleteObject,
    HBITMAP,
    HDC,
    HGDIOBJ,
    ScreenToClient,
    SelectObject,
};
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::{
    AreDpiAwarenessContextsEqual,
    GetThreadDpiAwarenessContext,
    GetWindowDpiAwarenessContext,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetCapture,
    ReleaseCapture,
    SetCapture,
    TME_LEAVE,
    TRACKMOUSEEVENT,
    TrackMouseEvent,
};
use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW,
    DestroyWindow,
    GWL_EXSTYLE,
    GetWindowLongW,
    HTCLIENT,
    HTTRANSPARENT,
    HWND_NOTOPMOST,
    HWND_TOP,
    HWND_TOPMOST,
    KillTimer,
    MA_NOACTIVATE,
    SW_HIDE,
    SWP_NOACTIVATE,
    SWP_NOMOVE,
    SWP_NOSIZE,
    SWP_SHOWWINDOW,
    SetTimer,
    SetWindowPos,
    ShowWindow,
    ULW_ALPHA,
    UpdateLayeredWindow,
    WM_CAPTURECHANGED,
    WM_CLOSE,
    WM_DISPLAYCHANGE,
    WM_DPICHANGED,
    WM_LBUTTONDOWN,
    WM_LBUTTONUP,
    WM_MOUSEACTIVATE,
    WM_MOUSEMOVE,
    WM_NCDESTROY,
    WM_NCHITTEST,
    WM_RBUTTONUP,
    WS_CHILD,
    WS_EX_LAYERED,
    WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST,
    WS_EX_TRANSPARENT,
    WS_POPUP,
};
use windows::core::w;

use super::{SurfaceFrame, SurfaceRole};
use crate::dpi::ScreenRect;

pub(super) struct Dib {
    pub size: (i32, i32),
    dc:       HDC,
    bitmap:   HBITMAP,
    previous: HGDIOBJ,
    bits:     *mut u8,
}

impl Dib {
    pub fn new(size: (i32, i32)) -> io::Result<Self> {
        let (width, height) = size;
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        unsafe {
            let mut bits = ptr::null_mut();
            let bitmap = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0)?;
            let dc = CreateCompatibleDC(None);
            if dc.is_invalid() {
                let error = io::Error::last_os_error();
                let _ = DeleteObject(bitmap.into());
                return Err(error);
            }
            let previous = SelectObject(dc, bitmap.into());
            if previous.is_invalid() {
                let error = io::Error::last_os_error();
                let _ = DeleteDC(dc);
                let _ = DeleteObject(bitmap.into());
                return Err(error);
            }
            Ok(Self {
                size,
                dc,
                bitmap,
                previous,
                bits: bits.cast(),
            })
        }
    }

    pub fn write(&mut self, frame: &SurfaceFrame<'_>) {
        let len = self.size.0 as usize * self.size.1 as usize * 4;
        assert_eq!(len, frame.bgra.len());
        // 32 位自顶向下的 DIB 行宽天然按 DWORD 对齐。
        unsafe {
            ptr::copy_nonoverlapping(frame.bgra.as_ptr(), self.bits, len);
        }
    }
}

impl Drop for Dib {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.previous);
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Input {
    Move((i32, i32)),
    Leave,
    Down((i32, i32)),
    Up((i32, i32)),
    Right((i32, i32)),
    Cancel,
    DisplayChanged,
    Close,
}

#[derive(Default)]
struct Callback {
    destroyed: Cell<bool>,
    pressing:  Cell<bool>,
    content:   Cell<ScreenRect>,
    events:    RefCell<Vec<Input>>,
}

pub(super) struct Window {
    hwnd:     HWND,
    parent:   Option<HWND>,
    child:    bool,
    topmost:  bool,
    callback: Box<Callback>,
}

impl Window {
    pub fn new(role: SurfaceRole) -> io::Result<Self> {
        let mut ex = WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW;
        let mut parent = None;
        let mut child = false;
        let topmost = match role {
            SurfaceRole::ClickThroughHud => {
                ex |= WS_EX_TRANSPARENT;
                true
            },
            SurfaceRole::Popover => true,
            SurfaceRole::FloatingWidget { topmost, .. } => topmost,
            SurfaceRole::Docked { host_hwnd, embed_child } => {
                let host = HWND(host_hwnd as _);
                if embed_child
                    && !unsafe {
                        AreDpiAwarenessContextsEqual(GetWindowDpiAwarenessContext(host), GetThreadDpiAwarenessContext())
                    }
                    .as_bool()
                {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        "嵌入窗口与宿主的 DPI 感知模式不一致",
                    ));
                }
                parent = Some(host);
                child = embed_child;
                false
            },
        };
        if topmost {
            ex |= WS_EX_TOPMOST;
        }
        let hwnd = unsafe {
            CreateWindowExW(
                ex,
                w!("STATIC"),
                None,
                if child { WS_CHILD } else { WS_POPUP },
                0,
                0,
                0,
                0,
                parent,
                None,
                None,
                None,
            )
        }
        .map_err(|error| {
            if child && error.code() == E_INVALIDARG {
                io::Error::new(
                    io::ErrorKind::Unsupported,
                    "无法创建分层子窗口，请检查宿主句柄和应用清单中的 Windows 8 或以上兼容性声明",
                )
            } else {
                io::Error::from(error)
            }
        })?;
        let window = Self {
            hwnd,
            parent,
            child,
            topmost,
            callback: Box::default(),
        };
        if child && unsafe { GetWindowLongW(hwnd, GWL_EXSTYLE) } as u32 & WS_EX_LAYERED.0 == 0 {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "分层子窗口需在应用清单中声明 Windows 8 或以上兼容性",
            ));
        }
        let data = ptr::from_ref(window.callback.as_ref()) as usize;
        unsafe {
            SetWindowSubclass(hwnd, Some(handle), 1, data).ok()?;
        }
        Ok(window)
    }

    pub fn alive(&self) -> bool {
        !self.callback.destroyed.get()
    }

    pub fn inputs(&self) -> Vec<Input> {
        self.callback.events.take()
    }

    pub fn upload(&self, dib: &Dib, (x, y): (i32, i32), pad: i32, alpha: u8) -> io::Result<()> {
        let (cx, cy) = dib.size;
        let mut dest = POINT {
            x: x.saturating_sub(pad),
            y: y.saturating_sub(pad),
        };
        let blend = BLENDFUNCTION {
            BlendOp:             AC_SRC_OVER as u8,
            BlendFlags:          0,
            SourceConstantAlpha: alpha,
            AlphaFormat:         AC_SRC_ALPHA as u8,
        };
        unsafe {
            if self.child
                && let Some(parent) = self.parent
            {
                ScreenToClient(parent, &mut dest).ok()?;
            }
            UpdateLayeredWindow(
                self.hwnd,
                None,
                Some(&dest),
                Some(&SIZE { cx, cy }),
                Some(dib.dc),
                Some(&POINT::default()),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )?;
        }
        self.callback
            .content
            .set(ScreenRect::from_origin((pad, pad), (cx - 2 * pad, cy - 2 * pad)));
        Ok(())
    }

    pub fn show(&self, tick_ms: u32) -> io::Result<()> {
        let order = if self.child {
            HWND_TOP
        } else if self.topmost
            || self
                .parent
                .is_some_and(|host| unsafe { GetWindowLongW(host, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 != 0 })
        {
            HWND_TOPMOST
        } else if self.parent.is_some() {
            HWND_NOTOPMOST
        } else {
            HWND_TOP
        };
        unsafe {
            SetWindowPos(
                self.hwnd,
                Some(order),
                0,
                0,
                0,
                0,
                SWP_NOACTIVATE | SWP_NOSIZE | SWP_NOMOVE | SWP_SHOWWINDOW,
            )?;
            if tick_ms == 0 {
                let _ = KillTimer(Some(self.hwnd), 1);
            } else {
                SetTimer(Some(self.hwnd), 1, tick_ms, None);
            }
        }
        Ok(())
    }

    pub fn hide(&self) {
        if self.alive() {
            unsafe {
                let _ = KillTimer(Some(self.hwnd), 1);
                self.callback.pressing.set(false);
                if GetCapture() == self.hwnd {
                    let _ = ReleaseCapture();
                }
                let _ = ShowWindow(self.hwnd, SW_HIDE);
            }
        }
        self.callback.events.borrow_mut().clear();
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        if self.alive() {
            unsafe {
                let _ = RemoveWindowSubclass(self.hwnd, Some(handle), 1);
                let _ = DestroyWindow(self.hwnd);
            }
        }
    }
}

unsafe extern "system" fn handle(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM, _: usize, data: usize) -> LRESULT {
    // 窗口线程持有回调，系统调用可能重入，借用队列时不调用 Win32。
    let cb = unsafe { &*(data as *const Callback) };
    let mut p = POINT {
        x: l.0 as i16 as i32,
        y: (l.0 >> 16) as i16 as i32,
    };
    let r = cb.content.get();
    let local = (p.x - r.left, p.y - r.top);
    let input = match msg {
        WM_NCHITTEST => {
            let _ = unsafe { ScreenToClient(hwnd, &mut p) };
            return LRESULT(
                if r.contains((p.x, p.y)) {
                    HTCLIENT as isize
                } else {
                    HTTRANSPARENT as isize
                },
            );
        },
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_MOUSEMOVE => {
            let mut track = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: hwnd,
                ..Default::default()
            };
            let _ = unsafe { TrackMouseEvent(&mut track) };
            Input::Move(local)
        },
        WM_MOUSELEAVE => Input::Leave,
        WM_LBUTTONDOWN => {
            cb.pressing.set(true);
            unsafe { SetCapture(hwnd) };
            Input::Down(local)
        },
        WM_LBUTTONUP => {
            cb.events.borrow_mut().push(Input::Up(local));
            cb.pressing.set(false);
            if unsafe { GetCapture() } == hwnd {
                let _ = unsafe { ReleaseCapture() };
            }
            return LRESULT(0);
        },
        WM_CAPTURECHANGED if cb.pressing.replace(false) => Input::Cancel,
        WM_DPICHANGED | WM_DISPLAYCHANGE => Input::DisplayChanged,
        WM_RBUTTONUP => Input::Right(local),
        WM_CLOSE => Input::Close,
        _ => {
            if msg == WM_NCDESTROY {
                cb.destroyed.set(true);
            }
            return unsafe { DefSubclassProc(hwnd, msg, w, l) };
        },
    };
    cb.events.borrow_mut().push(input);
    LRESULT(0)
}

#[cfg(test)]
#[path = "../tests/surface/window.rs"]
mod tests;
