use super::*;
use crate::gpui::px;

#[test]
fn popup_stays_inside_work_area_on_a_scaled_secondary_monitor() {
    let work = Bounds::new(point(px(-1280.), px(-280.)), size(px(1280.), px(680.))).to_device_pixels(1.5);
    let requested = size(px(176.), px(98.)).to_device_pixels(1.5);
    let bottom = menu_bounds(POINT { x: -2, y: 612 }, work, requested).unwrap();
    assert_eq!(bottom.bottom(), work.bottom());
    assert_eq!(bottom.right(), work.right());
    assert_eq!(bottom.size, requested);
    let top = menu_bounds(POINT { x: -1920, y: -450 }, work, requested).unwrap();
    assert_eq!(top.origin, work.origin);
    let center = menu_bounds(POINT { x: -900, y: 140 }, work, requested).unwrap();
    assert_eq!(center.left().0, -1032);
    assert_eq!(center.bottom().0, 140);
    assert_eq!(center.to_pixels(1.5).to_device_pixels(1.5), center);
}

#[test]
fn popup_clamps_height_when_neither_side_fits_and_rejects_empty_bounds() {
    let work = Bounds::new(point(px(52.), px(0.)), size(px(1024.), px(640.))).to_device_pixels(1.25);
    let cursor = POINT { x: 420, y: 300 };
    let oversized = size(px(1200.), px(800.)).to_device_pixels(1.25);
    assert_eq!(menu_bounds(cursor, work, oversized), Some(work));
    let tall = size(px(176.), px(460.)).to_device_pixels(1.25);
    let popup = menu_bounds(cursor, work, tall).unwrap();
    assert_eq!(popup.bottom(), work.bottom());
    assert_eq!(popup.size, tall);
    assert_eq!(menu_bounds(cursor, work, Size::default()), None);
}
