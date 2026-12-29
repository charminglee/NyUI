use super::*;
use crate::gpui;

const DEFAULT: Size<Pixels> = size(px(1040.), px(732.));
const MIN: Size<Pixels> = size(px(870.), px(610.));

#[test]
fn follows_rearranged_displays_with_negative_coordinates() {
    let offset = point(px(120.5), px(65.25));
    for origin in [point(px(-1600.), px(0.)), point(px(0.), px(-900.))] {
        let work = Bounds::new(origin, size(px(1600.), px(860.)));
        let restored = fit(work, DEFAULT, Some(offset));
        assert_eq!(restored.origin, origin + offset);
        assert_eq!(restored.size, DEFAULT);
    }
}

#[test]
fn clamps_both_axes_to_the_available_work_area() {
    let work = Bounds::new(point(px(1920.), px(-50.)), size(px(1280.), px(800.)));
    let restored = fit(work, size(px(1800.), px(700.)), Some(point(px(-20.), px(650.))));
    assert_eq!(restored.origin, point(px(1920.), px(50.)));
    assert_eq!(restored.size, size(px(1280.), px(700.)));
    assert_eq!(
        fit(work, DEFAULT, Some(point(px(600.), px(-10.)))).origin,
        point(px(2160.), px(-50.))
    );
}

#[gpui::test]
fn centers_on_primary_if_the_saved_display_was_disconnected(cx: &mut gpui::TestAppContext) {
    let secondary = DisplayId::new(2);
    cx.simulate_display_added(secondary, None);
    let saved = cx.read(|cx| SavedPlacement {
        display_uuid: Some(cx.find_display(secondary).unwrap().uuid().unwrap().to_string()),
        x:            120.5,
        y:            65.25,
        width:        1000.,
        height:       700.,
        maximized:    true,
    });
    let restored = cx.read(|cx| plan_restore(Some(&saved), DEFAULT, MIN, cx));
    assert!(restored.maximized);
    assert!(matches!(restored.bounds, WindowBounds::Windowed(_)));
    assert_eq!(restored.display_id, Some(secondary));
    assert_eq!(restored.bounds.get_bounds().origin, point(px(120.5), px(65.25)));

    cx.simulate_display_removed(secondary);
    cx.read(|cx| {
        let primary = cx.primary_display().unwrap();
        let restored = plan_restore(Some(&saved), DEFAULT, MIN, cx);
        assert_eq!(restored.display_id, Some(primary.id()));
        assert_eq!(restored.bounds.get_bounds().center(), primary.visible_bounds().center());
        assert_eq!(restored.bounds.get_bounds().size, size(px(1000.), px(700.)));
        assert!(restored.maximized);
    });
}

#[gpui::test]
fn missing_and_invalid_geometry_uses_defaults_and_respects_minimum(cx: &mut gpui::TestAppContext) {
    cx.read(|cx| {
        let display = cx.primary_display().unwrap();
        let work = display.visible_bounds();
        let first = plan_restore(None, DEFAULT, MIN, cx);
        assert_eq!(first.bounds.get_bounds(), Bounds::centered_at(work.center(), DEFAULT));
        assert!(!first.maximized);
        let invalid = SavedPlacement {
            display_uuid: Some(display.uuid().unwrap().to_string()),
            x:            45.,
            y:            f32::INFINITY,
            width:        f32::NAN,
            height:       4.,
            maximized:    false,
        };
        let restored = plan_restore(Some(&invalid), DEFAULT, MIN, cx);
        assert_eq!(restored.bounds.get_bounds().center(), work.center());
        assert_eq!(restored.bounds.get_bounds().size, size(DEFAULT.width, MIN.height));
        let larger_than_display = size(px(4096.), px(2160.));
        assert_eq!(
            plan_restore(None, DEFAULT, larger_than_display, cx).bounds.get_bounds(),
            work
        );
    });
}

#[test]
fn uses_target_dpi_for_normal_bounds_when_maximized() {
    let placement = RestoredWindow {
        work:        None,
        client_size: false,
        display_id:  Some(DisplayId::new(1)),
        bounds:      WindowBounds::Windowed(Bounds::new(point(px(-1200.), px(80.)), size(px(1000.), px(700.)))),
        maximized:   true,
        scale:       1.5,
    };
    let rect = placement.normal_rect(Size::default());
    assert_eq!((rect.left, rect.top), (-1800, 120));
    assert_eq!((rect.right, rect.bottom), (-300, 1170));
}

#[test]
fn fractional_positions_do_not_change_the_rounded_frame_size() {
    for scale in [1., 1.25, 1.5, 1.75, 2.] {
        let placement = RestoredWindow {
            work: None,
            client_size: false,
            display_id: Some(DisplayId::new(2)),
            bounds: WindowBounds::Windowed(Bounds::new(point(px(2048.25), px(-380.5)), size(px(1001.), px(719.)))),
            maximized: false,
            scale,
        };
        let rect = placement.normal_rect(Size::default());
        assert_eq!(rect.right - rect.left, (1001. * scale).round() as i32);
        assert_eq!(rect.bottom - rect.top, (719. * scale).round() as i32);
    }
}

#[gpui::test]
fn unavailable_native_handle_does_not_create_a_persistable_placement(cx: &mut gpui::TestAppContext) {
    let window = cx.add_empty_window();
    window.update(|window, cx| {
        let restored = plan_restore(None, DEFAULT, MIN, cx);
        apply_after_open(restored, window, cx);
        assert!(capture(window, cx).is_none());
    });
    cx.run_until_parked();
}

#[test]
fn restore_flag_only_applies_to_minimized_windows() {
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let mut state = WINDOWPLACEMENT {
        showCmd: SW_SHOWMAXIMIZED.0 as u32,
        ..Default::default()
    };
    assert!(restore_maximized(&state));
    state.showCmd = SW_SHOWMINIMIZED.0 as u32;
    assert!(!restore_maximized(&state));
    state.flags = WPF_RESTORETOMAXIMIZED;
    assert!(restore_maximized(&state));
    state.showCmd = SW_SHOWNORMAL.0 as u32;
    assert!(!restore_maximized(&state));
}

#[test]
fn client_frame_stays_inside_the_work_area_even_when_the_monitor_shrinks() {
    let work = Bounds::new(point(px(2048.), px(-379.2)), size(px(1152.), px(2048.)));
    let mut restored = RestoredWindow {
        display_id:  Some(DisplayId::new(2)),
        bounds:      WindowBounds::Windowed(work),
        work:        Some(work),
        scale:       1.25,
        maximized:   false,
        client_size: true,
    };
    let frame = size(18, 9);
    let full = restored.normal_rect(frame);
    assert_eq!((full.left, full.top, full.right, full.bottom), (2560, -474, 4000, 2086));

    let size = size(px(1000.), px(700.));
    restored.bounds = WindowBounds::Windowed(Bounds::new(work.bottom_right() - point(size.width, size.height), size));
    let edge = restored.normal_rect(frame);
    assert_eq!((edge.right, edge.bottom), (full.right, full.bottom));
    assert_eq!((edge.right - edge.left, edge.bottom - edge.top), (1268, 884));
}
