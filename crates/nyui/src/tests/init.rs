use crate::gpui::{self, TestAppContext, rgb};
use crate::theme::{ThemeBuilder, ThemeError, ThemeManager};
use crate::{UiConfig, UiStrings, init, set_strings, strings};

#[gpui::test]
fn init_validates_before_installation_and_preserves_live_settings(cx: &mut TestAppContext) {
    cx.update(|cx| {
        let invalid = UiConfig::with_theme(ThemeBuilder::light(" ").build());
        assert!(matches!(init(invalid, cx), Err(ThemeError::Invalid { .. })));
        assert!(!cx.has_global::<ThemeManager>());
        let mut config = UiConfig::with_theme(ThemeBuilder::light("teal").accent(rgb(0x087C68)).build());
        config.strings.loading = "请稍候".into();
        init(config, cx).unwrap();
        assert_eq!(strings(cx).loading.as_ref(), "请稍候");
        set_strings(
            UiStrings {
                confirm: "完成".into(),
                ..Default::default()
            },
            cx,
        );
        init(UiConfig::default(), cx).unwrap();
        assert_eq!(strings(cx).confirm.as_ref(), "完成");
        assert_eq!(ThemeManager::current(cx).colors.accent, rgb(0x087C68).into());
    });
}
