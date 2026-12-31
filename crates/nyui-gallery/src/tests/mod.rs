use nyui::gpui::NavigationDirection::{Back, Forward};
use nyui::gpui::base::Root;
use nyui::gpui::test::TestWindowExt as _;
use nyui::gpui::{Focusable as _, MouseButton, TestAppContext, VisualTestContext, point, size};
use nyui::prelude::*;

use crate::app::{self, Gallery};

fn open_gallery(cx: &mut TestAppContext) -> (Entity<Gallery>, &mut VisualTestContext) {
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
    window.simulate_resize(size(px(940.), px(680.)));
    window.run_until_parked();
    (view.unwrap(), window)
}

fn click(id: &'static str, window: &mut VisualTestContext) {
    let bounds = window.debug_bounds(id).unwrap_or_else(|| panic!("未找到 {id}"));
    window.simulate_click(bounds.center(), Default::default());
    window.run_until_parked();
}

#[gpui::test]
fn side_buttons_follow_story_history_and_dismiss_overlays_first(cx: &mut TestAppContext) {
    let (view, window) = open_gallery(cx);
    let navigate = |direction, expected, window: &mut VisualTestContext| {
        let button = MouseButton::Navigate(direction);
        let position = point(px(360.), px(320.));
        window.simulate_mouse_down(position, button, Default::default());
        window.run_until_parked();
        window.update(|_, cx| assert_eq!(view.read(cx).story, expected));
        window.simulate_mouse_up(position, button, Default::default());
        window.run_until_parked();
        window.update(|_, cx| assert_eq!(view.read(cx).story, expected));
    };
    click("Button", window);
    click("Feedback", window);
    click("Settings", window);
    navigate(Back, 4, window);
    click("Feedback", window);
    navigate(Forward, 8, window);
    navigate(Back, 4, window);
    for (trigger, layer) in [
        ("density", "densities-options"),
        ("标准弹窗", "close-preview"),
        ("open-workspace", "workspace-sheet"),
    ] {
        click(trigger, window);
        assert!(window.debug_bounds(layer).is_some(), "{trigger} 未打开");
        navigate(Forward, 4, window);
        assert!(window.debug_bounds(layer).is_some(), "前进误关了 {trigger}");
        navigate(Back, 4, window);
        assert!(window.debug_bounds(layer).is_none(), "返回未关闭 {trigger}");
    }
    navigate(Forward, 8, window);
    navigate(Back, 4, window);
    click("Form", window);
    navigate(Forward, 2, window);
    navigate(Back, 4, window);
    navigate(Back, 1, window);
    click("Select & Menu", window);
    click("context-trigger-1", window);
    assert!(window.debug_bounds("quick-filter").is_some());
    navigate(Forward, 3, window);
    assert!(window.debug_bounds("quick-filter").is_some());
    navigate(Back, 3, window);
    assert!(window.debug_bounds("quick-filter").is_none());
    navigate(Back, 1, window);
}

#[gpui::test]
fn navigation_over_a_disabled_field_leaves_the_field_unfocused(cx: &mut TestAppContext) {
    let (view, window) = open_gallery(cx);
    click("Form", window);
    click("editable", window);
    let position = window.update(|window, cx| {
        let gallery = view.read(cx);
        assert!(!gallery.editable);
        window.find(("text-input", gallery.name.entity_id())).bounds().center()
    });
    let button = MouseButton::Navigate(Back);
    window.simulate_mouse_down(position, button, Default::default());
    window.simulate_mouse_up(position, button, Default::default());
    window.run_until_parked();
    window.update(|window, cx| {
        let gallery = view.read(cx);
        assert_eq!(gallery.story, 0);
        assert!(!gallery.name.focus_handle(cx).is_focused(window));
    });
}

#[gpui::test]
fn gallery_switches_stories_and_updates_global_controls(cx: &mut TestAppContext) {
    let (view, window) = open_gallery(cx);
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
