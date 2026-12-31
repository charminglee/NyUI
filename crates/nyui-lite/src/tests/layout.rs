use crate::layout::{Layout, layout};
use crate::ui::{ActionId, Align, Length, Node, Rect, Size};

fn place(node: &Node, width: f32) -> Layout<'_> {
    layout(node, Size::new(width, 400.), |_, _| unreachable!()).unwrap()
}

#[test]
fn fill_line_uses_the_remainder_or_moves_to_a_full_row() {
    let row = Node::wrap().gap(6.).children([
        Node::container().size(75., 22.),
        Node::container().size(82., 22.),
        Node::container()
            .height(Length::Fixed(22.))
            .width(Length::FillLine { min_width: 80. }),
    ]);
    assert_eq!(place(&row, 249.).layers[3].bounds, Rect::new(169., 0., 80., 22.));
    let narrow = place(&row, 248.);
    assert_eq!(narrow.layers[3].bounds, Rect::new(0., 28., 248., 22.));
    assert_eq!(narrow.size, Size::new(248., 50.));
    assert_eq!(place(&row, 300.).layers[3].bounds.width, 131.);
}

#[test]
fn weighted_stack_and_clipped_overlay_hit_topmost_first() {
    let root = Node::row()
        .padding(10., 5.)
        .gap(5.)
        .align(Align::Start, Align::Center)
        .size(225., 60.)
        .child(Node::container().size(50., 30.).on_click(ActionId(1)))
        .child(
            Node::overlay()
                .width(Length::Fill(2.))
                .height(Length::Fill(1.))
                .drag_handle(true)
                .child(Node::container().size(100., 30.).offset(20., 0.).on_click(ActionId(2))),
        )
        .child(Node::container().width(Length::Fill(1.)).height(Length::Fill(1.)));
    let l = place(&root, 225.);
    assert_eq!(l.layers[1].bounds, Rect::new(10., 15., 50., 30.));
    assert_eq!(l.layers[2].bounds, Rect::new(65., 5., 100. * 145. / 150., 50.));
    assert!(l.hits.at((70., 10.)).unwrap().drag);
    assert_eq!(l.hits.at((90., 10.)).unwrap().action, Some(ActionId(2)));
    assert!(l.hits.at((170., 10.)).is_none());
}

#[test]
fn column_resolves_text_under_min_max_and_padding() {
    let t = nyui_tokens::ThemeTokens::new("test", nyui_tokens::ThemeMode::Light);
    let root = Node::column()
        .width(Length::MinMax { min: 80., max: 120. })
        .padding(5., 3.)
        .child(crate::ui::Text::new(&t, "long").wrap(true).node());
    let result = layout(&root, Size::new(400., 200.), |_, w| {
        assert_eq!(w, 110.);
        Ok(Size::new(40., 30.))
    })
    .unwrap();
    assert_eq!(result.size, Size::new(80., 36.));
}

#[test]
fn a_vertical_divider_matches_the_tallest_item_in_a_hug_row() {
    let t = nyui_tokens::ThemeTokens::new("test", nyui_tokens::ThemeMode::Light);
    let root = Node::row().children([
        Node::container().size(50., 20.),
        crate::widgets::divider_v(&t),
        Node::container().size(50., 28.),
    ]);
    let layout = place(&root, 300.);
    assert_eq!(layout.size, Size::new(101., 28.));
    assert_eq!(layout.layers[2].bounds, Rect::new(50., 0., 1., 28.));
}
