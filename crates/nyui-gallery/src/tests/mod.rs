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
    window.simulate_resize(size(px(940.), px(600.)));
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
    ]
    .into_iter()
    .enumerate()
    {
        click(key, window);
        window.update(|_, cx| assert_eq!(view.read(cx).story, index));
    }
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
