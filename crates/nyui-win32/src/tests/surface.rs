use super::*;
use crate::dpi::MonitorMetrics;

fn monitor(dpi: u32) -> MonitorMetrics {
    let work_area = ScreenRect::from_origin((-1920, -120), (1920, 1040));
    MonitorMetrics {
        work_area,
        monitor_area: ScreenRect::from_origin((-1920, -120), (1920, 1080)),
        dpi,
    }
}

#[test]
fn anchor_flips_and_clamps_to_negative_work_area() {
    let place = |x, y, side, dpi| {
        Placement::AnchorToRect {
            rect:       ScreenRect::from_origin((x, y), (20, 20)),
            preferred:  side,
            gap_dip:    8.,
            margin_dip: 8.,
        }
        .resolve(monitor(dpi), (300, 120), (0, 0))
    };
    assert_eq!(place(-20, 930, Side::Top, 120), (-310, 790));
    assert_eq!(place(-1920, -120, Side::Top, 96), (-1912, -92));
    assert_eq!(place(-1910, 910, Side::Left, 120), (-1880, 790));
    assert_eq!(place(-24, -115, Side::Right, 96), (-332, -112));
    assert_eq!(
        placement::snap((-1911, 791), (300, 120), monitor(120), 8.),
        (-1920, 800)
    );
    assert_eq!(placement::snap((-1911, 791), (300, 120), monitor(96), 8.), (-1911, 791));
}

#[test]
fn bridge_is_limited_to_the_gap() {
    let icon = ScreenRect::from_origin((140, 110), (20, 20));
    let card = ScreenRect::from_origin((0, 0), (300, 100));
    assert!(placement::bridged(icon, card, (120, 105)));
    assert!(!placement::bridged(icon, card, (15, 108)));
    assert!(!placement::bridged(icon, card, (149, 130)));
    assert!(placement::bridged(icon, card, (149, 119)));
}

#[test]
fn alpha_is_symmetric_and_handles_short_intervals() {
    assert_eq!(opacity(50, 1400, 100), 127);
    assert_eq!(opacity(1350, 1400, 100), 127);
    assert_eq!(opacity(20, 40, 100), 255);
    assert_eq!(opacity(1, 50, 0), 255);
}

#[test]
fn native_layered_window_reuses_pixels_and_excludes_shadow() {
    let mut surface = WindowSurface::new(SurfaceRole::ClickThroughHud).unwrap();
    let mut frame = SurfaceFrame {
        bgra:          &[0; 4 * 10 * 8],
        width_px:      10,
        height_px:     8,
        shadow_pad_px: 1,
        dpi:           96,
        drag_handles:  &[],
    };
    frame.shadow_pad_px = 4;
    assert!(surface.update(frame).is_err());
    let frame = SurfaceFrame {
        bgra:          &[0; 4 * 10 * 8],
        width_px:      10,
        height_px:     8,
        shadow_pad_px: 1,
        dpi:           96,
        drag_handles:  &[],
    };
    surface.update(frame).unwrap();
    let placement = Placement::Manual { x: -20, y: 20 };
    surface.show(placement, DismissPolicy::Manual).unwrap();
    assert_eq!(surface.content_rect(), ScreenRect::from_origin((-20, 20), (8, 6)));
    surface
        .show(
            placement,
            DismissPolicy::AutoHide {
                duration_ms: 0,
                fade_ms:     0,
            },
        )
        .unwrap();
    assert_eq!(surface.poll().unwrap(), [SurfaceEvent::Dismissed]);
    assert!(!surface.is_visible());
}

#[test]
fn tray_gap_can_be_smaller_than_the_other_three_margins() {
    for dpi in [96, 120] {
        let m = monitor(dpi);
        let r = m.work_area;
        let margin = m.px(8.);
        for dip in [0., 3., 6., 12.] {
            let gap = m.px(dip);
            let place = |x, y, preferred| {
                Placement::AnchorToRect {
                    rect: ScreenRect::from_origin((x, y), (20, 20)),
                    preferred,
                    gap_dip: dip,
                    margin_dip: 8.,
                }
                .resolve(m, (300, 120), (0, 0))
            };
            assert_eq!(place(-20, r.bottom, Side::Top), (-300 - margin, r.bottom - gap - 120));
            assert_eq!(place(r.left, r.top - 20, Side::Top), (r.left + margin, r.top + gap));
            assert_eq!(place(r.right, r.top, Side::Left), (r.right - gap - 300, r.top + margin));
            assert_eq!(
                place(r.left - 20, r.bottom - 20, Side::Left),
                (r.left + gap, r.bottom - margin - 120)
            );
        }
    }
}

#[test]
fn redraw_keeps_the_cursor_anchor_and_reclamps_the_new_size() {
    let mut surface = WindowSurface::new(SurfaceRole::ClickThroughHud).unwrap();
    let placement = Placement::NearCursor {
        offset_dip: (4., 6.),
        margin_dip: 8.,
    };
    let frame = |width| SurfaceFrame {
        bgra:          if width == 40 {
            &[0; 40 * 20 * 4]
        } else {
            &[0; 60 * 20 * 4]
        },
        width_px:      width,
        height_px:     20,
        dpi:           96,
        shadow_pad_px: 0,
        drag_handles:  &[],
    };
    surface.present(frame(40), placement, DismissPolicy::Manual).unwrap();
    let m = crate::dpi::primary_monitor();
    let anchor = (m.work_area.right - 5, m.work_area.top + 30);
    surface.cursor_anchor = anchor;
    surface.update(frame(60)).unwrap();
    assert_eq!(surface.origin, placement.resolve(m, (60, 20), anchor));
    assert_eq!(surface.origin.0, m.work_area.right - m.px(8.) - 60);
}

#[test]
fn drag_offset_and_snapping_use_target_scale_before_and_after_redraw() {
    let mut surface = WindowSurface::new(SurfaceRole::FloatingWidget {
        topmost:  false,
        snap_dip: 8.,
    })
    .unwrap();
    let frame = |dpi| SurfaceFrame {
        bgra: if dpi == 96 {
            &[0; 80 * 32 * 4]
        } else {
            &[0; 100 * 40 * 4]
        },
        width_px: if dpi == 96 { 80 } else { 100 },
        height_px: if dpi == 96 { 32 } else { 40 },
        dpi,
        shadow_pad_px: 0,
        drag_handles: &[],
    };
    for dpi in [96, 120] {
        surface.update(frame(dpi)).unwrap();
        assert_eq!(
            surface.drag_origin((-500, 200), (40., 12.), monitor(120), 8.),
            (-550, 185)
        );
        assert_eq!(
            surface.drag_origin((-59, 200), (40., 12.), monitor(120), 8.),
            (-100, 185)
        );
        assert_eq!(
            surface.drag_origin((-500, 200), (40., 12.), monitor(96), 8.),
            (-540, 188)
        );
    }
}
