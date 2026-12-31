use std::cell::Cell;
use std::rc::Rc;

use crate::components::{Button, Dialog, Surface};
use crate::gpui::base::test_support::snapshots;
use crate::gpui::{
    self,
    Context,
    Hsla,
    InteractiveElement as _,
    IntoElement,
    ParentElement as _,
    Render,
    Rgba,
    Role,
    ScrollDelta,
    ScrollEvent,
    Styled as _,
    TestAppContext,
    Window,
    canvas,
    div,
    point,
    px,
    size,
};
use crate::tests::fixture;
use crate::theme::ThemeManager;

#[gpui::test]
fn two_dialogs_keep_separate_hosts_and_pin_actions_while_scrolling(cx: &mut TestAppContext) {
    struct Dialogs {
        saved: bool,
    }
    impl Render for Dialogs {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .child(Dialog::new("first", "预览").description("内容"))
                .child(
                    Dialog::new("second", "编辑")
                        .subtitle("副标题")
                        .body(
                            div()
                                .debug_selector(|| "long-body".into())
                                .h(px(900.))
                                .child("多行内容"),
                        )
                        .notice("请检查内容。")
                        .action(
                            Button::new("save")
                                .label("保存")
                                .on_click(cx.listener(|this, _, _, _| this.saved = true)),
                        ),
                )
        }
    }
    fixture::init(cx);
    let (view, cx) = cx.add_window_view(|_, _| Dialogs { saved: false });
    cx.simulate_resize(size(px(420.), px(340.)));
    cx.run_until_parked();
    assert!(cx.debug_bounds("first-content").is_some());
    let content = cx.debug_bounds("second-content").unwrap();
    let panel = cx.debug_bounds("second").unwrap();
    let button = cx.debug_bounds("save").unwrap();
    let before = cx.debug_bounds("long-body").unwrap();
    assert!(panel.size.height < px(340.));
    assert!(button.top() > content.bottom() && button.bottom() < panel.bottom());
    cx.update(|window, _| {
        let hosts = snapshots(window)
            .into_iter()
            .filter(|n| n.role() == Some(Role::Dialog))
            .collect::<Vec<_>>();
        assert_eq!(hosts.len(), 2);
        assert_ne!(hosts[0].path(), hosts[1].path());
    });
    cx.simulate_event(ScrollEvent {
        position: content.center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(-96.))),
        ..Default::default()
    });
    assert!(cx.debug_bounds("long-body").unwrap().top() < before.top());
    assert_eq!(cx.debug_bounds("save").unwrap(), button);
    cx.simulate_click(button.center(), Default::default());
    cx.update(|_, cx| assert!(view.read(cx).saved));
}

#[gpui::test]
fn dialog_text_styles_are_local_and_keep_the_default_line_heights(cx: &mut TestAppContext) {
    struct Panels;

    impl Render for Panels {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = ThemeManager::current(cx);
            let ty = &theme.typography;
            let panel = |id: &'static str| Dialog::new(id, "标题").subtitle("副标题").notice("提示");
            div().w(px(400.)).child(panel("default").into_panel()).child(
                panel("custom")
                    .surface(Surface::Inverse)
                    .title_style(ty.heading)
                    .subtitle_style(ty.subtitle)
                    .notice_style(ty.caption)
                    .into_panel(),
            )
        }
    }

    fixture::init(cx);
    let (_, cx) = cx.add_window_view(|_, _| Panels);
    cx.run_until_parked();
    let theme = cx.update(|_, cx| ThemeManager::current(cx));
    let ty = &theme.typography;
    for (id, expected) in [
        ("default-title", ty.subtitle),
        ("default-subtitle", ty.body),
        ("default-notice", ty.body),
        ("custom-title", ty.heading),
        ("custom-subtitle", ty.subtitle),
        ("custom-notice", ty.caption),
    ] {
        assert_eq!(cx.debug_bounds(id).unwrap().size.height, expected.line_height, "{id}");
    }
}

#[gpui::test]
fn dark_and_light_surfaces_use_contrasting_body_text(cx: &mut TestAppContext) {
    struct Probe {
        text:    Rc<Cell<Hsla>>,
        inverse: Rc<Cell<Hsla>>,
    }
    impl Render for Probe {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let sample = |slot: Rc<Cell<Hsla>>| {
                canvas(move |_, window, _| slot.set(window.text_style().color), |_, _, _, _| {}).size(px(4.))
            };
            div()
                .size_full()
                .child(Dialog::new("panel", "面板").body(sample(self.text.clone())))
                .child(
                    Dialog::new("inverse", "反色")
                        .surface(Surface::Inverse)
                        .body(sample(self.inverse.clone())),
                )
        }
    }
    fixture::init(cx);
    let text = Rc::new(Cell::new(Hsla::default()));
    let inverse = Rc::new(Cell::new(Hsla::default()));
    let (_, cx) = cx.add_window_view(|_, _| Probe {
        text:    text.clone(),
        inverse: inverse.clone(),
    });
    for theme in ["light", "dark"] {
        cx.update(|_, cx| ThemeManager::switch_to(&theme.into(), cx).unwrap());
        cx.run_until_parked();
        cx.update(|window, cx| {
            let c = ThemeManager::current(cx).colors;
            assert_eq!(text.get(), c.text);
            assert_eq!(inverse.get(), c.on_inverse);
            for (fg, bg) in [(text.get(), c.surface), (inverse.get(), c.inverse_surface)] {
                assert!(
                    window
                        .painted_quads()
                        .iter()
                        .any(|q| q.background == gpui::Background::from(bg))
                );
                let luma = |color: Hsla| {
                    let Rgba { r, g, b, .. } = color.into();
                    let lin = |x: f32| {
                        if x <= 0.04045 {
                            x / 12.92
                        } else {
                            ((x + 0.055) / 1.055).powf(2.4)
                        }
                    };
                    0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b) + 0.05
                };
                let (a, b) = (luma(fg), luma(bg));
                assert!(a.max(b) / a.min(b) >= 4.5);
            }
        });
    }
}
