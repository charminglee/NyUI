#[cfg(windows)]
#[path = "lite_showcase/demo.rs"]
mod demo;

#[cfg(windows)]
fn main() -> std::io::Result<()> {
    use std::time::{Duration, Instant};

    use nyui_lite::tokens::{ThemeMode, ThemeTokens};
    use nyui_lite::win32::dpi::enable_per_monitor_v2;
    use windows::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW,
        MSG,
        MsgWaitForMultipleObjects,
        PM_REMOVE,
        PeekMessageW,
        QS_ALLINPUT,
        TranslateMessage,
        WM_QUIT,
    };

    enable_per_monitor_v2();
    let t = ThemeTokens::new("showcase", ThemeMode::Dark);
    if std::env::args().any(|arg| arg == "--bench") {
        use nyui_lite::render::{Interaction, Renderer};
        use nyui_lite::ui::Size;
        let roots = [demo::flyout(&t, 72), demo::flyout(&t, 73)];
        let mut renderer = Renderer::new()?;
        for dpi in [96, 120] {
            let mut times = Vec::new();
            for i in 0..=200 {
                let start = Instant::now();
                renderer.render(&roots[i % 2], Size::new(1024., 768.), dpi, Interaction::default())?;
                if i > 0 {
                    times.push(start.elapsed().as_micros());
                }
            }
            times.sort_unstable();
            let frame = renderer.frame();
            println!(
                "{dpi} DPI · {} × {} px · 200 次内容更新 · 中位数 {} μs · P95 {} μs",
                frame.width_px, frame.height_px, times[99], times[189]
            );
        }
        return Ok(());
    }
    let smoke = std::env::args().any(|arg| arg == "--smoke");
    let mut tick = demo::start(t)?;
    let start = Instant::now();
    loop {
        let mut message = MSG::default();
        unsafe {
            while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                if message.message == WM_QUIT {
                    return Ok(());
                }
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
        if !tick()? {
            break;
        }
        if smoke && start.elapsed() >= Duration::from_millis(450) {
            println!("NyUI Lite 四个预设均已启动并处理窗口消息");
            break;
        }
        unsafe {
            MsgWaitForMultipleObjects(None, false, 200, QS_ALLINPUT);
        }
    }
    Ok(())
}

#[cfg(not(windows))]
fn main() {
    eprintln!("窗口演示需要 Windows");
}
