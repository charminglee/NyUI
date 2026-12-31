use nyui_tokens::{Color, ThemeMode, ThemeTokens};

use super::*;
use crate::widgets::*;

#[test]
fn hit_actions_require_a_matching_release_and_drag_cancels_click() {
    let mut view = View::new(SurfaceRole::Popover).unwrap();
    let id = ActionId(77);
    let root = Node::container().size(80., 40.).on_click(id);
    view.renderer
        .render(&root, Size::new(300., 200.), 120, Interaction::default())
        .unwrap();
    let down = SurfaceEvent::PrimaryDown((95, 45));
    let up = SurfaceEvent::PrimaryUp((95, 45));
    view.input(down);
    assert_eq!(view.input(up), Some(WidgetEvent::Action(id)));
    view.input(down);
    assert_eq!(view.input(SurfaceEvent::PrimaryUp((101, 45))), None);
    view.input(down);
    assert_eq!(
        view.input(SurfaceEvent::DragMoved { origin: (40, 50) }),
        Some(WidgetEvent::Moved((40, 50)))
    );
    assert_eq!(view.input(up), None);
}

#[test]
fn native_presets_refresh_and_hide_without_recreating_content() {
    let t = ThemeTokens::new("test", ThemeMode::Dark);
    let root = flyout_shell(&t).width(crate::ui::Length::Fixed(200.)).child(
        card(&t)
            .child(pill(&t, "CPU 42%"))
            .child(battery_glyph(64, true, Color::rgb(0x65EEAA)))
            .child(progress_bar(&t, 0.42, t.colors.success)),
    );
    let mut osd = ScreenOsd::new(MonitorTarget::Primary, ScreenAlign::Top, (0., 0.)).unwrap();
    osd.flash(&root, Duration::ZERO).unwrap();
    osd.flash(&root, Duration::from_secs(5)).unwrap();
    assert!(osd.poll().unwrap().is_empty());
    assert_eq!(osd.view.revision, 1);
    osd.hide();
    let mut flyout = TrayFlyout::new().unwrap();
    flyout.set_menu_open(true);
    let rect = ScreenRect::from_origin((100, 200), (20, 20));
    flyout.show_at(&root, rect).unwrap();
    assert!(!flyout.is_visible());
    flyout.set_menu_open(false);
    flyout.show_at(&root, rect).unwrap();
    flyout.update(&root).unwrap();
    assert_eq!(flyout.view.revision, 1);
    flyout.update(&root.clone().child(divider_h(&t))).unwrap();
    assert_eq!(flyout.view.revision, 2);
    flyout.set_menu_open(true);
    assert!(!flyout.is_visible());
}
