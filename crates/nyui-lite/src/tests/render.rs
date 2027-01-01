use nyui_tokens::{Color, ThemeMode, ThemeTokens};

use crate::render::{Interaction, Renderer};
use crate::ui::{Align, ImageFit, ImageId, Length, Node, Rect, Size, Style, Text};

const SIZE: Size = Size::new(800., 600.);

fn plain_renderer() -> Renderer {
    let mut renderer = Renderer::new().unwrap();
    renderer.outline = None;
    renderer
}

#[test]
fn layout_outlines_follow_nested_bounds_at_device_scale_without_adding_hits() {
    let mut renderer = Renderer::new().unwrap();
    assert_eq!(
        renderer.outline.is_some(),
        std::env::var("NYUI_DEBUG_LAYOUT").as_deref() == Ok("1")
    );
    renderer.outline = Some(Color::rgb(0xFF1678));
    let root = Node::column().padding(4., 4.).child(Node::container().size(16., 8.));
    for scale in [1, 2] {
        let frame = renderer
            .render(&root, SIZE, 96 * scale, Interaction::default())
            .unwrap();
        let s = scale as usize;
        assert_eq!(
            (frame.width_px, frame.height_px),
            (24 * scale as i32, 16 * scale as i32)
        );
        assert!(frame.hits.0.is_empty());
        let alpha = |x: usize| frame.bgra[(8 * s * frame.width_px as usize + x) * 4 + 3];
        assert_eq!(alpha(0), 255);
        assert_eq!(alpha(1), 0);
        assert_eq!(alpha(4 * s), 255);
        assert_eq!(alpha(4 * s + 1), 0);
        assert_eq!(alpha(20 * s - 1), 255);
    }
}

#[test]
fn transparent_pixels_hover_and_dirty_check() {
    let mut renderer = plain_renderer();
    let root = Node::container()
        .size(80., 40.)
        .radius(8.)
        .background(Color::rgba(0xFF0000, 0.5))
        .hover(Style {
            background: Some(Color::rgb(0x00FF00)),
            ..Default::default()
        });
    let frame = renderer.render(&root, SIZE, 120, Interaction::default()).unwrap();
    assert_eq!((frame.width_px, frame.height_px), (100, 50));
    assert_eq!(&frame.bgra[..4], &[0, 0, 0, 0]);
    let center = (25 * 100 + 50) * 4;
    assert_eq!(&frame.bgra[center..center + 4], &[0, 0, 128, 128]);
    let revision = frame.revision;
    assert_eq!(
        renderer
            .render(&root, SIZE, 120, Interaction::default())
            .unwrap()
            .revision,
        revision
    );
    let next = renderer
        .render(
            &root,
            SIZE,
            120,
            Interaction {
                hovered: Some(0),
                pressed: None,
            },
        )
        .unwrap();
    assert_eq!(next.revision, revision + 1);
    assert_eq!(&next.bgra[center..center + 4], &[0, 255, 0, 255]);
    assert_eq!(
        renderer
            .render(&root, SIZE, 96, Interaction::default())
            .unwrap()
            .width_px,
        80
    );
}

#[test]
fn variable_text_wraps_and_uses_grayscale_on_transparency() {
    let mut t = ThemeTokens::new("test", ThemeMode::Dark);
    t.typography.family = "Segoe UI Variable".into();
    let text = Text::new(&t, "NyUI 字体 · 100% 125%")
        .weight(623.)
        .color(Color::rgb(0xFFFFFF))
        .align(Align::Center, Align::Center);
    let mut renderer = plain_renderer();
    let single = text.clone().node().width(Length::Fixed(65.));
    let frame = renderer.render(&single, SIZE, 96, Interaction::default()).unwrap();
    assert_eq!(frame.height_px, 20);
    assert!(frame.bgra.as_chunks::<4>().0.iter().any(|p| p[3] > 0 && p[3] < 255));
    assert!(
        frame
            .bgra
            .as_chunks::<4>()
            .0
            .iter()
            .all(|p| p[0] == p[1] && p[1] == p[2])
    );
    let multi = text.wrap(true).node().width(Length::Fixed(65.));
    assert!(
        renderer
            .render(&multi, SIZE, 96, Interaction::default())
            .unwrap()
            .height_px
            >= 40
    );
}

#[test]
fn image_cache_and_canvas_draw_to_the_same_target() {
    let mut renderer = plain_renderer();
    let id = ImageId(1);
    let mut bmp = vec![0u8; 58];
    bmp[0..2].copy_from_slice(b"BM");
    for (i, value) in [
        (2, 58),
        (10, 54),
        (14, 40),
        (18, 1),
        (22, 1),
        (26, 1),
        (28, 24),
        (54, 255),
    ] {
        bmp[i] = value;
    }
    renderer.load_image(id, &bmp).unwrap();
    drop(bmp);
    let root = Node::row()
        .child(Node::image(id, ImageFit::Cover, 1.).size(20., 30.))
        .child(Node::canvas(30., 30., |p| {
            let red = Color::rgb(0xFF0000);
            p.arc((15., 15.), 12., 0., 4., red, 2.);
            p.circle((15., 15.), 4., red);
            p.polygon(&[(0., 0.), (5., 0.), (5., 5.)], red);
            p.polyline(&[(4., 0.), (6., 2.), (8., 0.)], red, 1.);
            p.stroke_rounded_rect(Rect::new(1., 1., 28., 28.), 3., red, 1.);
        }));
    let frame = renderer.render(&root, SIZE, 96, Interaction::default()).unwrap();
    assert_eq!(&frame.bgra[0..4], &[255, 0, 0, 255]);
    let i = (50 * 15 + 35) * 4;
    assert_eq!(&frame.bgra[i..i + 4], &[0, 0, 255, 255]);
    for fit in [ImageFit::Cover, ImageFit::Contain] {
        let image = Node::image(id, fit, 0.5).size(20., 30.).radius(10.);
        let frame = renderer.render(&image, SIZE, 96, Interaction::default()).unwrap();
        let pixel = |x: usize, y: usize| frame.bgra[(y * 20 + x) * 4 + 3];
        let top = if fit == ImageFit::Cover { 0 } else { 5 };
        assert_eq!(pixel(0, top), 0);
        assert_eq!(pixel(19, 29 - top), 0);
        assert!((126..=129).contains(&pixel(10, 15)));
        assert!(pixel(10, top) > 100);
        if fit == ImageFit::Contain {
            assert_eq!(pixel(10, 4), 0);
        }
    }
    renderer.remove_image(id);
    assert!(renderer.render(&root, SIZE, 96, Interaction::default()).is_err());
}

#[test]
fn nested_card_shadows_extend_past_the_root_without_extending_hits() {
    use nyui_tokens::Shadow;

    use crate::ui::ActionId;
    let shadow = Shadow {
        color: Color::rgb(0x101010),
        offset: (-3., 2.),
        spread_radius: 2.,
        ..Default::default()
    };
    let card = Node::container()
        .size(20., 20.)
        .background(Color::rgb(0xFFFFFF))
        .shadows([shadow])
        .on_click(ActionId(3));
    let root = Node::row().gap(8.).child(card.clone()).child(card);
    let mut renderer = plain_renderer();
    let frame = renderer.render(&root, SIZE, 96, Interaction::default()).unwrap();
    assert_eq!(frame.shadow_pad_px, 5);
    assert_eq!((frame.width_px, frame.height_px), (58, 30));
    let pixel = |x: usize, y: usize| frame.bgra[(y * 58 + x) * 4 + 3];
    assert_eq!(pixel(1, 12), 255);
    assert_eq!(pixel(31, 12), 255);
    assert_eq!(pixel(35, 27), 255);
    assert_eq!(pixel(57, 12), 0);
    assert!(frame.hits.at((-4., 7.)).is_none());
    assert!(frame.hits.at((26., 7.)).is_none());
    assert_eq!(frame.hits.at((3., 7.)).unwrap().action, Some(ActionId(3)));
}
