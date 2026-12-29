use nyui::gpui::base::Root;
use nyui::gpui::{TestAppContext, size};
use nyui::prelude::*;

use crate::app::{self, Gallery};

#[gpui::test]
fn gallery_switches_stories_and_updates_global_controls(cx: &mut TestAppContext) {
    cx.update(|cx| {
        let mut config = app::config();
        config.reduce_motion = ReduceMotionPreference::Reduce;
        init(config, cx).unwrap();
    });
    let mut view = None;
    let (_, window) = cx.add_window_view(|window, cx| {
        let gallery = cx.new(|cx| Gallery::new(window, cx));
        view = Some(gallery.clone());
        Root::new(gallery, window, cx)
    });
    let view = view.unwrap();
    window.simulate_resize(size(px(940.), px(680.)));
    window.run_until_parked();
    let click = |id: &'static str, window: &mut gpui::VisualTestContext| {
        let bounds = window.debug_bounds(id).unwrap_or_else(|| panic!("未找到 {id}"));
        window.simulate_click(bounds.center(), Default::default());
        window.run_until_parked();
    };
    for (index, key) in [
        "Foundation",
        "Button",
        "Form",
        "Select & Menu",
        "Feedback",
        "Split",
        "Navigation",
        "Motion",
        "Settings",
    ]
    .into_iter()
    .enumerate()
    {
        click(key, window);
        window.update(|_, cx| assert_eq!(view.read(cx).story, index));
    }
    click("response-segment-1", window);
    window.update(|_, cx| assert_eq!(view.read(cx).mode, 1));
    click("reset", window);
    click("reset-settings-confirm", window);
    window.update(|w, cx| {
        assert!(!has_dialog(w, cx));
        assert_eq!(view.read(cx).mode, 0);
    });
    click("Feedback", window);
    click("open-workspace", window);
    click("label-color-2", window);
    window.update(|_, cx| assert_eq!(view.read(cx).label_color, 0x7C3AED));
    click("workspace-tabs-tab-1", window);
    click("record-key", window);
    window.simulate_keystrokes("ctrl-k");
    window.run_until_parked();
    window.update(|_, cx| assert!(view.read(cx).shortcut.is_some()));
    click("workspace-sheet-close", window);
    window.update(|_, cx| assert!(!view.read(cx).sheet_open));
    click("标准弹窗", window);
    window.update(|w, cx| assert!(has_dialog(w, cx)));
    click("close-preview", window);
    window.update(|w, cx| assert!(!has_dialog(w, cx)));
    click("成功", window);
    click("警告", window);
    assert!(window.debug_bounds("preview-toast-成功").is_some());
    click("details-警告", window);
    window.update(|w, cx| assert!(has_dialog(w, cx)));
    assert!(window.debug_bounds("preview-toast-警告").is_none());
    click("close-preview", window);
    click("preview-toast-成功", window);
    assert!(window.debug_bounds("preview-toast-成功").is_none());
    click("青绿", window);
    click("night", window);
    click("density", window);
    click("紧凑", window);
    window.update(|_, cx| {
        let t = ThemeManager::current(cx);
        assert_eq!(t.mode, ThemeMode::Dark);
        assert_eq!(t.metrics.density, Density::Compact);
        assert_eq!(
            t.colors.accent,
            ThemeBuilder::dark("expected")
                .accent(rgb(0x087C68))
                .build()
                .colors
                .accent
        );
    });
    click("reduce", window);
    window.update(|_, cx| assert!(!cx.reduce_motion()));
}
