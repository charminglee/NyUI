use crate::components::{CheckboxState, Surface, Toggle};
use crate::gpui::base::test_support::texts;
use crate::gpui::test::TestWindowExt as _;
use crate::gpui::{
    self,
    Context,
    IntoElement,
    ParentElement as _,
    Render,
    Role,
    Styled as _,
    TestAppContext,
    Window,
    div,
    px,
};
use crate::tests::fixture;

struct Toggles {
    switch: bool,
    check:  CheckboxState,
}

impl Render for Toggles {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .p(px(12.))
            .gap(px(16.))
            .child(
                Toggle::switch("auto", "自动保存")
                    .checked(self.switch)
                    .on_change(cx.listener(|this, &enabled, _, cx| {
                        this.switch = enabled;
                        cx.notify();
                    })),
            )
            .child(
                Toggle::checkbox("all", "全选")
                    .inline_label(true)
                    .surface(Surface::Inverse)
                    .state(self.check)
                    .on_change(cx.listener(|this, &checked, _, cx| {
                        this.check = if checked {
                            CheckboxState::Checked
                        } else {
                            CheckboxState::Unchecked
                        };
                        cx.notify();
                    })),
            )
            .child(
                Toggle::checkbox("locked", "不可更改")
                    .disabled(true)
                    .on_change(|_, _, _| panic!("禁用项不应触发回调")),
            )
    }
}

#[gpui::test]
fn switch_and_mixed_checkbox_respond_to_click_and_space(cx: &mut TestAppContext) {
    fixture::init(cx);
    let (view, cx) = cx.add_window_view(|_, _| Toggles {
        switch: false,
        check:  CheckboxState::Indeterminate,
    });
    cx.update(|window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("auto").role(), Some(Role::Switch));
        assert_eq!(window.find("auto").label(), Some("自动保存"));
        assert_eq!(window.find("all").role(), Some(Role::CheckBox));
        assert_eq!(window.find("all").indeterminate(), Some(true));
        assert!(texts(window).iter().any(|text| text.visible() && text.text() == "全选"));
        assert!(!texts(window).iter().any(|text| text.text() == "自动保存"));
        window.click("auto", cx);
        assert!(view.read(cx).switch);
        window.press("space", cx);
        assert!(!view.read(cx).switch);
        window.click("all", cx);
        assert_eq!(view.read(cx).check, CheckboxState::Checked);
        window.press("space", cx);
        assert_eq!(view.read(cx).check, CheckboxState::Unchecked);
        window.click("locked", cx);
        assert_eq!(window.find("locked").disabled(), Some(true));
    });
}

#[gpui::test]
fn a_white_accent_uses_a_contrasting_thumb_when_enabled(cx: &mut TestAppContext) {
    use crate::theme::{ThemeBuilder, ThemeManager};

    cx.update(|cx| {
        let theme = ThemeBuilder::dark("mono").accent(gpui::rgb(0xFAFAFA)).build();
        let mut config = crate::UiConfig::with_theme(theme);
        config.reduce_motion = crate::motion::ReduceMotionPreference::Reduce;
        crate::init(config, cx).unwrap();
    });
    let (_, w) = cx.add_window_view(|_, _| Toggles {
        switch: true,
        check:  CheckboxState::Unchecked,
    });
    w.update(|window, cx| {
        window.render_frame(cx);
        let theme = ThemeManager::current(cx);
        let bounds = window.find("auto").bounds();
        let thumb = window.painted_quads().into_iter().find(|q| {
            q.background == theme.colors.on_accent.into()
                && q.bounds.size.width == q.bounds.size.height
                && q.bounds.origin.x.as_f32() / window.scale_factor() < bounds.right().as_f32()
        });
        assert!(thumb.is_some());
    });
}
