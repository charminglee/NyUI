use crate::components::ColorPicker;
use crate::gpui::test::TestWindowExt as _;
use crate::gpui::{
    self,
    Context,
    IntoElement,
    ParentElement as _,
    Render,
    Styled as _,
    TestAppContext,
    Window,
    div,
    px,
    size,
};
use crate::tests::fixture;

#[gpui::test]
fn selected_swatch_is_controlled_and_disabled_palette_ignores_clicks(cx: &mut TestAppContext) {
    struct Palette {
        selected: Option<u32>,
        changes:  usize,
    }
    impl Render for Palette {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let colors = [0x35D6A0, 0x44D62C, 0xFFFFFF];
            div()
                .flex()
                .flex_col()
                .child(
                    ColorPicker::new("swatch", self.selected)
                        .colors(colors)
                        .label("主色")
                        .swatch_size(px(24.))
                        .on_change(cx.listener(|this, &value, _, cx| {
                            this.selected = Some(value);
                            this.changes += 1;
                            cx.notify();
                        })),
                )
                .child(
                    ColorPicker::new(("disabled", 1usize), 0x35D6A0)
                        .colors(colors)
                        .disabled(true)
                        .on_change(|_, _, _| panic!("禁用的色板不应触发回调")),
                )
        }
    }

    fixture::init(cx);
    let (view, cx) = cx.add_window_view(|_, _| Palette {
        selected: None,
        changes:  0,
    });
    let swatch = cx.debug_bounds("swatch-1").unwrap();
    assert_eq!(swatch.size, size(px(24.), px(24.)));
    cx.simulate_click(swatch.center(), Default::default());
    cx.run_until_parked();
    cx.simulate_click(swatch.center(), Default::default());
    let disabled = cx.debug_bounds("disabled-1-1").unwrap();
    cx.simulate_click(disabled.center(), Default::default());
    cx.run_until_parked();
    cx.update(|_, cx| {
        assert_eq!(view.read(cx).selected, Some(0x44D62C));
        assert_eq!(view.read(cx).changes, 1);
    });
    cx.simulate_click(swatch.center(), Default::default());
    cx.update(|window, cx| window.focus_next(cx));
    cx.run_until_parked();
    cx.update(|window, cx| window.press("enter", cx));
    cx.run_until_parked();
    cx.update(|_, cx| {
        assert_eq!(view.read(cx).selected, Some(0xFFFFFF));
        assert_eq!(view.read(cx).changes, 2);
    });
}
