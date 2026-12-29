use crate::components::{Button, ButtonSize, ButtonVariant};
use crate::gpui::assets::IconName;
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
use crate::i18n::UiStrings;
use crate::tests::fixture;

#[derive(Default)]
struct Buttons {
    clicks:   usize,
    disabled: bool,
    loading:  bool,
}

impl Render for Buttons {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .gap(px(8.))
            .child(
                Button::new("save")
                    .label("保存")
                    .icon(IconName::Check)
                    .variant(ButtonVariant::Primary)
                    .disabled(self.disabled)
                    .loading(self.loading)
                    .on_click(cx.listener(|this, _, _, _| this.clicks += 1)),
            )
            .child(
                Button::new("cancel")
                    .variant(ButtonVariant::Secondary)
                    .label("取消")
                    .size(ButtonSize::Small),
            )
            .child(
                Button::new("search")
                    .variant(ButtonVariant::Ghost)
                    .icon_only(IconName::Search, "搜索")
                    .size(ButtonSize::Compact),
            )
            .child(Button::new("delete").variant(ButtonVariant::Danger).label("删除"))
            .child(
                Button::new("inverse")
                    .variant(ButtonVariant::Inverse)
                    .label("反色")
                    .toggled(true),
            )
    }
}

#[gpui::test]
fn variants_render_and_keep_keyboard_accessibility(cx: &mut TestAppContext) {
    fixture::init(cx);
    let (view, cx) = cx.add_window_view(|_, _| Buttons::default());
    cx.update(|window, cx| {
        window.render_frame(cx);
        for id in ["save", "cancel", "search", "delete", "inverse"] {
            let button = window.find(id);
            assert!(button.visible());
            assert_eq!(button.role(), Some(Role::Button));
        }
        let compact = window.find("search");
        assert_eq!(compact.label(), Some("搜索"));
        assert_eq!(compact.bounds().size.width, compact.bounds().size.height);
        assert!(compact.bounds().size.height < window.find("cancel").bounds().size.height);
        assert!(window.find("cancel").bounds().size.height < window.find("save").bounds().size.height);
        assert_eq!(window.find("inverse").checked(), Some(true));
        window.click("save", cx);
        window.press("enter", cx);
        window.press("space", cx);
        assert_eq!(view.read(cx).clicks, 3);
    });
}

#[gpui::test]
fn disabled_and_localized_loading_block_activation(cx: &mut TestAppContext) {
    fixture::init(cx);
    let (view, cx) = cx.add_window_view(|_, _| Buttons::default());
    cx.update(|window, cx| {
        window.click("save", cx);
        crate::set_strings(
            UiStrings {
                loading: "正在保存…".into(),
                ..Default::default()
            },
            cx,
        );
        for loading in [false, true] {
            view.update(cx, |view, cx| {
                view.disabled = !loading;
                view.loading = loading;
                cx.notify();
            });
            window.render_frame(cx);
            let label = if loading { "正在保存…" } else { "保存" };
            assert_eq!(window.find("save").label(), Some(label));
            assert_eq!(window.find("save").disabled(), Some(true));
            assert!(texts(window).iter().any(|text| text.visible() && text.text() == label));
            window.click("save", cx);
            window.press("space", cx);
            assert_eq!(view.read(cx).clicks, 1);
        }
    });
}
