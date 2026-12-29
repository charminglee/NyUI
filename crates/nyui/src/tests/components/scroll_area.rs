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
