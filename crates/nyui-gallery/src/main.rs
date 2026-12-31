mod app;
#[cfg(windows)]
#[path = "../../../examples/lite_showcase/demo.rs"]
mod lite;
mod stories;

use std::time::Duration;

use nyui::gpui::{TitlebarOptions, WindowBounds, size};
use nyui::prelude::*;

use crate::app::Gallery;

fn main() {
    gpui::application().with_assets(CompositeAssets::builtin()).run(|cx| {
        init(app::config(), cx).expect("无法初始化 NyUI");
        let smoke = std::env::var("NYUI_GALLERY_SMOKE").as_deref() == Ok("1");
        let extent = size(px(1120.), px(780.));
        let options = WindowOptions {
            titlebar: Some(TitlebarOptions {
                title: Some("NyUI · 组件画廊".into()),
                ..Default::default()
            }),
            window_bounds: Some(WindowBounds::centered(None, extent, cx)),
            window_min_size: Some(size(px(940.), px(600.))),
            show: !smoke,
            focus: !smoke,
            ..Default::default()
        };
        let opening = open_window(options, cx, |window, cx| cx.new(|cx| Gallery::new(window, cx)));
        cx.spawn(async move |cx| {
            let (window, _) = opening.await.expect("无法打开组件画廊");
            if !smoke {
                return;
            }
            // Windows 将隐藏窗口的初始尺寸推迟到显示时应用，离屏绘制前需显式请求布局。
            window.update(cx, |_, window, _| window.resize(extent)).unwrap();
            for _ in 0..100 {
                cx.background_executor().timer(Duration::from_millis(10)).await;
                let ready = window
                    .update(cx, |_, window, cx| {
                        let viewport = window.viewport_size();
                        if viewport.width < px(940.) || viewport.height < px(600.) {
                            return false;
                        }
                        window.draw(cx).clear(cx);
                        let pixels = window.render_to_image().expect("无法读回画廊首帧");
                        assert!(pixels.width() >= 940 && pixels.height() >= 600, "离屏渲染目标过小");
                        let first = pixels.get_pixel(0, 0);
                        assert!(pixels.pixels().any(|p| p != first), "画廊首帧为空");
                        println!("NyUI 首帧已绘制，{} × {}", pixels.width(), pixels.height());
                        cx.quit();
                        true
                    })
                    .expect("无法绘制画廊首帧");
                if ready {
                    return;
                }
            }
            panic!("等待画廊窗口尺寸生效超时");
        })
        .detach();
    });
}

#[cfg(test)]
mod tests;
