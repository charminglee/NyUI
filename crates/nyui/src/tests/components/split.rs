use crate::components::SplitPane;
use crate::gpui::test::TestWindowExt as _;
use crate::gpui::{
    self,
    Context,
    InteractiveElement as _,
    IntoElement,
    MouseButton,
    MouseDownEvent,
    MouseUpEvent,
    Pixels,
    Render,
    Styled as _,
    TestAppContext,
    Window,
    div,
    point,
    px,
    size,
};
use crate::tests::fixture;

#[derive(Default)]
struct Layout {
    widths:  Vec<Pixels>,
    heights: Vec<Pixels>,
}

impl Render for Layout {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let panel = |name: &'static str| div().debug_selector(move || name.into()).size_full();
        let right = SplitPane::vertical("vertical", panel("top"), panel("bottom"))
            .first_size(px(160.0))
            .minimums(px(90.0), px(70.0))
            .edge_divider()
            .reset_size(px(160.0))
            .on_resize(cx.listener(|this, &height, _, _| this.heights.push(height)));
        SplitPane::horizontal("horizontal", panel("left"), right)
            .first_size(self.widths.last().copied().unwrap_or(px(240.0)))
            .first_max(px(320.0))
            .minimums(px(120.0), px(180.0))
            .reset_size(px(240.0))
            .on_resize(cx.listener(|this, &width, _, cx| {
                this.widths.push(width);
                cx.notify();
            }))
    }
}

#[gpui::test]
fn nested_drags_and_double_clicks_are_isolated(cx: &mut TestAppContext) {
    fixture::init(cx);
    let (view, cx) = cx.add_window_view(|_, _| Layout::default());
    cx.simulate_resize(size(px(800.0), px(480.0)));
    cx.run_until_parked();
    let left = cx.debug_bounds("left").unwrap();
    let top = cx.debug_bounds("top").unwrap();
    let horizontal = cx.debug_bounds("horizontal-divider").unwrap().center();
    let vertical = cx.debug_bounds("vertical-edge-divider").unwrap().center();
    assert_eq!(left.size.width, px(240.0));
    assert_eq!(top.size.height, px(160.0));

    cx.update(|window, cx| window.drag(horizontal, point(px(400.0), horizontal.y), cx));
    cx.run_until_parked();
    assert_eq!(cx.debug_bounds("left").unwrap().size.width, px(320.0));
    assert_eq!(cx.debug_bounds("top").unwrap().size.height, px(160.0));
    cx.update(|_, cx| assert!(view.read(cx).heights.is_empty()));
    cx.update(|window, cx| window.drag(vertical, point(vertical.x, px(210.0)), cx));
    cx.run_until_parked();
    assert_eq!(cx.debug_bounds("left").unwrap().size.width, px(320.0));
    assert_eq!(cx.debug_bounds("top").unwrap().size.height, px(210.0));
    cx.update(|_, cx| {
        assert_eq!(view.read(cx).widths, [px(320.0)]);
        assert_eq!(view.read(cx).heights, [px(210.0)]);
    });

    for divider in ["horizontal-divider", "vertical-edge-divider"] {
        let position = cx.debug_bounds(divider).unwrap().center();
        cx.simulate_event(MouseDownEvent {
            position,
            button: MouseButton::Left,
            click_count: 2,
            modifiers: Default::default(),
            first_mouse: false,
        });
        cx.simulate_event(MouseUpEvent {
            position,
            button: MouseButton::Left,
            click_count: 2,
            modifiers: Default::default(),
        });
        cx.run_until_parked();
    }
    assert_eq!(cx.debug_bounds("left").unwrap(), left);
    assert_eq!(cx.debug_bounds("top").unwrap(), top);
    cx.update(|_, cx| {
        assert_eq!(view.read(cx).widths, [px(320.0), px(240.0)]);
        assert_eq!(view.read(cx).heights, [px(210.0), px(160.0)]);
    });
}

#[gpui::test]
fn narrow_layout_scales_minimums_without_changing_preferences(cx: &mut TestAppContext) {
    fixture::init(cx);
    let (view, cx) = cx.add_window_view(|_, _| Layout::default());
    cx.simulate_resize(size(px(256.0), px(128.0)));
    cx.run_until_parked();
    assert_eq!(cx.debug_bounds("left").unwrap().size.width, px(96.0));
    assert_eq!(cx.debug_bounds("top").unwrap().size, size(px(144.0), px(72.0)));
    assert_eq!(cx.debug_bounds("bottom").unwrap().size.height, px(56.0));
    cx.simulate_resize(size(px(800.0), px(480.0)));
    cx.run_until_parked();
    assert_eq!(cx.debug_bounds("left").unwrap().size.width, px(240.0));
    assert_eq!(cx.debug_bounds("top").unwrap().size.height, px(160.0));
    cx.update(|_, cx| {
        assert!(view.read(cx).widths.is_empty());
        assert!(view.read(cx).heights.is_empty());
    });
}
