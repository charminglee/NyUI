use super::*;

#[test]
fn tray_text_terminates_at_a_complete_utf16_character() {
    let full = wide_text::<128>(&format!("{}🚀末", "测".repeat(125)));
    assert_eq!(
        String::from_utf16(&full[..127]).unwrap(),
        format!("{}🚀", "测".repeat(125))
    );
    assert_eq!(full[127], 0);
    let cut = wide_text::<128>(&format!("{}🚀末", "测".repeat(126)));
    assert_eq!(&cut[126..], &[0, 0]);
    assert_eq!(wide_text::<4>("中\0文"), ['中' as u16, 0, 0, 0]);
}

#[test]
fn tray_callback_dispatches_only_releases_and_wake_without_blocking() {
    use windows::Win32::UI::WindowsAndMessaging::{WM_LBUTTONDOWN, WM_RBUTTONDOWN};
    let (sender, receiver) = async_channel::unbounded();
    let callback = Callback {
        data: Cell::new(NOTIFYICONDATAW::default()),
        registered: Cell::new(false),
        hovering: Cell::new(false),
        taskbar_created: 0xC000,
        sender,
    };
    let dispatch = |message, action| unsafe {
        handle_message(
            HWND::default(),
            message,
            WPARAM(1),
            LPARAM(action as isize),
            1,
            std::ptr::from_ref(&callback) as usize,
        )
    };
    dispatch(ICON_MESSAGE, WM_LBUTTONDOWN);
    dispatch(ICON_MESSAGE, WM_RBUTTONDOWN);
    dispatch(WM_CLOSE, 0);
    assert!(receiver.is_empty());
    callback.hovering.set(true);
    dispatch(ICON_MESSAGE, WM_LBUTTONUP);
    assert!(!callback.hovering.get());
    callback.hovering.set(true);
    dispatch(ICON_MESSAGE, WM_RBUTTONUP);
    assert!(!callback.hovering.get());
    dispatch(WAKE_MESSAGE, 0);
    assert_eq!(receiver.try_recv(), Ok(TrayEvent::PrimaryClick));
    assert_eq!(receiver.try_recv(), Ok(TrayEvent::ContextMenu));
    assert_eq!(receiver.try_recv(), Ok(TrayEvent::WakeRequested));
    assert!(receiver.is_empty());
}
