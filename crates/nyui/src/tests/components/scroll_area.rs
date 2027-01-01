use crate::components::ScrollArea;
use crate::gpui::base::ScrollbarAxis;
use crate::gpui::{
    self,
    Context,
    InteractiveElement as _,
    IntoElement,
    ParentElement as _,
    Render,
    ScrollDelta,
    ScrollEvent,
    ScrollHandle,
    Styled as _,
    TestAppContext,
    Window,
    div,
    point,
    px,
};
use crate::tests::fixture;

struct Panes {
    horizontal: ScrollHandle,
}

impl Render for Panes {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let panes = ["first", "second"].into_iter().enumerate().map(|(index, name)| {
            ScrollArea::new(("pane", index))
                .size(px(120.))
                .child(div().debug_selector(|| name.to_owned()).h(px(400.)).w_full())
        });
        div().flex().children(panes).child(
            ScrollArea::new("horizontal")
                .size(px(120.))
                .axis(ScrollbarAxis::Horizontal)
                .track_scroll(&self.horizontal)
                .child(div().w(px(480.)).h_full()),
        )
    }
}

#[gpui::test]
fn scroll_offsets_survive_redraws_and_stay_local_to_their_viewport(cx: &mut TestAppContext) {
    fixture::init(cx);
    let horizontal = ScrollHandle::new();
    let (view, cx) = cx.add_window_view(|_, _| Panes {
        horizontal: horizontal.clone(),
    });
    cx.run_until_parked();
    let first = cx.debug_bounds("first").unwrap();
    let second = cx.debug_bounds("second").unwrap();
    let area = cx.debug_bounds("pane-0").unwrap();
    assert_eq!(area.size.height, px(120.));
    cx.simulate_event(ScrollEvent {
        position: area.center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(-64.))),
        ..Default::default()
    });
    cx.update(|_, cx| view.update(cx, |_, cx| cx.notify()));
    cx.run_until_parked();
    assert!(cx.debug_bounds("first").unwrap().top() < first.top());
    assert_eq!(cx.debug_bounds("second"), Some(second));
    let position = cx.debug_bounds("horizontal").unwrap().center();
    cx.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(-48.), px(0.))),
        ..Default::default()
    });
    assert!(horizontal.offset().x < px(0.));
    assert_eq!(horizontal.offset().y, px(0.));
}

#[gpui::test]
fn nested_scroll_stays_in_the_overflowing_pane_even_at_its_edges(cx: &mut TestAppContext) {
    struct Nested {
        page: ScrollHandle,
        list: ScrollHandle,
    }

    impl Render for Nested {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            ScrollArea::new("page").size(px(240.)).track_scroll(&self.page).child(
                div()
                    .h(px(480.))
                    .child(
                        ScrollArea::new("list")
                            .size(px(120.))
                            .track_scroll(&self.list)
                            .child(div().h(px(400.))),
                    )
                    .child(
                        ScrollArea::new("wide")
                            .size(px(120.))
                            .axis(ScrollbarAxis::Both)
                            .child(div().debug_selector(|| "strip".into()).w(px(400.)).h(px(40.))),
                    ),
            )
        }
    }

    fixture::init(cx);
    let page = ScrollHandle::new();
    let list = ScrollHandle::new();
    let (_, cx) = cx.add_window_view(|_, _| Nested {
        page: page.clone(),
        list: list.clone(),
    });
    cx.run_until_parked();
    let position = cx.debug_bounds("wide").unwrap().center();
    let left = cx.debug_bounds("strip").unwrap().left();
    cx.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(-48.), px(-4.))),
        ..Default::default()
    });
    assert_eq!(cx.debug_bounds("strip").unwrap().left(), left - px(48.));
    assert_eq!(page.offset().y, px(0.));
    cx.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(0.), px(-32.))),
        ..Default::default()
    });
    assert_eq!(page.offset().y, px(-32.));
    let position = list.bounds().center();
    let mut scroll = |delta| {
        cx.simulate_event(ScrollEvent {
            position,
            delta,
            ..Default::default()
        });
        assert_eq!(page.offset().y, px(-32.));
    };
    scroll(ScrollDelta::Lines(point(0., -1.)));
    assert!(list.offset().y < px(0.));
    scroll(ScrollDelta::Pixels(point(px(0.), px(-500.))));
    scroll(ScrollDelta::Lines(point(0., -1.)));
    assert_eq!(list.offset().y, -list.max_offset().y);
    scroll(ScrollDelta::Pixels(point(px(0.), px(500.))));
    scroll(ScrollDelta::Lines(point(0., 1.)));
    assert_eq!(list.offset().y, px(0.));
}
