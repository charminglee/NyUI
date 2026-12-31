use std::time::Duration;

use super::Window;
use crate::dpi::{ScreenRect, window_rect};
use crate::surface::{DismissPolicy, Placement, Side, SurfaceEvent, SurfaceFrame, SurfaceRole, WindowSurface};

#[test]
fn dock_follows_an_owned_host_after_move_and_resize() {
    use windows::Win32::UI::WindowsAndMessaging::{SWP_NOACTIVATE, SWP_NOZORDER, SWP_SHOWWINDOW, SetWindowPos};
    let host = Window::new(SurfaceRole::Popover).unwrap();
    for embed_child in [false, true] {
        let result = WindowSurface::new(SurfaceRole::Docked {
            host_hwnd: host.hwnd.0 as isize,
            embed_child,
        });
        if embed_child
            && result
                .as_ref()
                .is_err_and(|e| e.kind() == std::io::ErrorKind::Unsupported)
        {
            assert!(std::env::var_os("NYUI_TEST_REQUIRE_CHILD").is_none());
            continue;
        }
        let mut surface = result.unwrap();
        let move_host = |x, w| unsafe {
            SetWindowPos(
                host.hwnd,
                None,
                x,
                -8000,
                w,
                40,
                SWP_NOACTIVATE | SWP_NOZORDER | SWP_SHOWWINDOW,
            )
            .unwrap();
        };
        move_host(-8000, 400);
        let frame = SurfaceFrame {
            bgra:          &[0; 4 * 60 * 20],
            width_px:      60,
            height_px:     20,
            shadow_pad_px: 0,
            dpi:           96,
            drag_handles:  &[],
        };
        let placement = Placement::DockedEdge {
            host_rect:  ScreenRect::default(),
            edge:       Side::Right,
            offset_dip: (0., 0.),
        };
        surface.present(frame, placement, DismissPolicy::Manual).unwrap();
        assert_eq!(
            surface.content_rect(),
            ScreenRect::from_origin((-7660, -7990), (60, 20))
        );
        move_host(-7700, 500);
        surface.last_check -= Duration::from_secs(1);
        assert!(
            surface
                .poll()
                .unwrap()
                .iter()
                .any(|e| matches!(e, SurfaceEvent::HostResized(_)))
        );
        assert_eq!(
            window_rect(surface.window.hwnd.0 as isize).unwrap(),
            ScreenRect::from_origin((-7260, -7990), (60, 20))
        );
    }
}

#[test]
fn capture_is_released_on_hide_and_regular_release_does_not_emit_cancel() {
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::Input::KeyboardAndMouse::GetCapture;
    use windows::Win32::UI::WindowsAndMessaging::{SendMessageW, WM_LBUTTONDOWN, WM_LBUTTONUP};
    let w = Window::new(SurfaceRole::Popover).unwrap();
    let send = |msg| unsafe { SendMessageW(w.hwnd, msg, Some(WPARAM(0)), Some(LPARAM(0))) };
    send(WM_LBUTTONDOWN);
    send(WM_LBUTTONUP);
    assert!(matches!(
        w.inputs().as_slice(),
        [super::Input::Down(_), super::Input::Up(_)]
    ));
    send(WM_LBUTTONDOWN);
    assert_eq!(unsafe { GetCapture() }, w.hwnd);
    w.hide();
    assert_ne!(unsafe { GetCapture() }, w.hwnd);
    assert!(w.inputs().is_empty());
}

#[test]
fn dpi_only_change_keeps_the_same_dib() {
    let mut surface = WindowSurface::new(SurfaceRole::Popover).unwrap();
    let frame = |dpi| SurfaceFrame {
        bgra: &[0; 256],
        width_px: 8,
        height_px: 8,
        shadow_pad_px: 0,
        dpi,
        drag_handles: &[],
    };
    surface.update(frame(96)).unwrap();
    let bitmap = surface.dib.as_ref().unwrap().bitmap;
    surface.update(frame(120)).unwrap();
    assert_eq!(surface.dib.as_ref().unwrap().bitmap, bitmap);
    assert_eq!(surface.dpi, 120);
}
