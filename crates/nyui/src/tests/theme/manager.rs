use std::time::Duration;

use crate::gpui::base::{Theme, ThemeAppearance};
use crate::gpui::{self, Empty, TestAppContext, WindowVisibility, px};
use crate::theme::{ThemeBuilder, ThemeError, ThemeId, ThemeManager, ThemeRegistry};

#[gpui::test]
fn registry_reports_invalid_tokens_and_protects_existing_themes() {
    let mut registry = ThemeRegistry::default();
    for (index, reason) in [
        "主题标识不能为空",
        "字体名称不能为空",
        "尺寸令牌必须为正有限值",
        "间距与圆角令牌不能为负",
        "开关尺寸比例无效",
        "不透明度超出 0..=1 范围",
        "阴影参数无效",
        "周期动效时长必须大于零",
    ]
    .into_iter()
    .enumerate()
    {
        let mut theme = ThemeBuilder::light("invalid").build();
        match index {
            0 => theme.id = " ".into(),
            1 => theme.typography.mono_family = "".into(),
            2 => theme.typography.mono.line_height = px(f32::NAN),
            3 => theme.metrics.spacing.xxs = px(-1.),
            4 => theme.metrics.switch_width = px(8.),
            5 => theme.elevation.inverse_disabled_opacity = 1.5,
            6 => theme.elevation.overlay_shadow[1].blur_radius = px(-1.),
            _ => theme.motion.spin = Duration::ZERO,
        }
        let id = theme.id.clone();
        assert_eq!(registry.register(theme), Err(ThemeError::Invalid { id, reason }));
    }
    assert_eq!(registry.ids().len(), 0);
    registry.register(ThemeBuilder::light("day").build()).unwrap();
    assert_eq!(
        registry.register(ThemeBuilder::dark("day").build()),
        Err(ThemeError::Duplicate("day".into()))
    );
    assert!(matches!(registry.get(&"night".into()), Err(ThemeError::Unknown(_))));
}

fn setup(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui::init(cx);
        cx.set_reduce_motion(false);
        let mut registry = ThemeRegistry::default();
        for builder in [ThemeBuilder::light("day"), ThemeBuilder::dark("night").radius(px(10.))] {
            registry
                .register(
                    builder
                        .motion(|m| m.theme.duration = Duration::from_millis(500))
                        .build(),
                )
                .unwrap();
        }
        registry
            .register(
                ThemeBuilder::light("instant")
                    .motion(|m| m.theme.duration = Duration::ZERO)
                    .build(),
            )
            .unwrap();
        ThemeManager::install(registry, "day".into(), cx).unwrap();
    });
}

#[gpui::test]
fn switching_within_window_redirects_from_displayed_frame_and_projects_tokens(cx: &mut TestAppContext) {
    setup(cx);
    let window = cx.add_empty_window();
    window.update(|_, cx| ThemeManager::switch_to(&"night".into(), cx).unwrap());
    let mid = window.update(|window, cx| {
        cx.background_executor().advance_clock(Duration::from_millis(250));
        window.simulate_next_frame(cx);
        let mid = ThemeManager::current(cx);
        let base = Theme::global(cx);
        assert_ne!(
            mid.colors,
            ThemeManager::registry(cx).get(&"day".into()).unwrap().colors
        );
        assert_ne!(
            mid.colors,
            ThemeManager::registry(cx).get(&"night".into()).unwrap().colors
        );
        assert_eq!(base.tokens.colors.selection, mid.colors.selection);
        assert_eq!(base.tokens.colors.primary, mid.colors.accent);
        assert_eq!(base.resizable.handle, Some(mid.colors.rule));
        assert_eq!(base.tokens.shadow.lg, mid.elevation.overlay_shadow);
        assert_eq!(base.tokens.radius.sm, px(6.));
        ThemeManager::switch_to(&"day".into(), cx).unwrap();
        mid
    });
    window.update(|window, cx| {
        window.simulate_next_frame(cx);
        assert_eq!(ThemeManager::current(cx).colors, mid.colors);
        cx.background_executor().advance_clock(Duration::from_millis(500));
        window.simulate_next_frame(cx);
        assert_eq!(
            ThemeManager::current(cx).colors,
            ThemeManager::registry(cx).get(&"day".into()).unwrap().colors
        );
    });
}

#[gpui::test]
fn driver_hands_off_after_close_then_finishes_when_all_windows_hide(cx: &mut TestAppContext) {
    setup(cx);
    cx.add_window(|_, _| Empty);
    cx.add_window(|_, _| Empty);
    let handles = cx.update(|cx| {
        ThemeManager::switch_to(&"night".into(), cx).unwrap();
        cx.windows()
    });
    handles[0].update(cx, |_, window, _| window.remove_window()).unwrap();
    handles[1]
        .update(cx, |_, window, cx| {
            cx.background_executor().advance_clock(Duration::from_millis(200));
            window.simulate_next_frame(cx);
            let mid = ThemeManager::current(cx);
            assert_ne!(
                mid.colors,
                ThemeManager::registry(cx).get(&"night".into()).unwrap().colors
            );
            assert_ne!(
                mid.colors,
                ThemeManager::registry(cx).get(&"day".into()).unwrap().colors
            );
        })
        .unwrap();
    cx.simulate_window_visibility_change(handles[1], WindowVisibility::Hidden);
    cx.update(|cx| {
        assert_eq!(ThemeManager::current(cx).id, ThemeId::from("night"));
        assert_eq!(Theme::global(cx).appearance, ThemeAppearance::Dark);
        assert_eq!(Theme::global(cx).tokens.radius.sm, px(10.));
    });
}

#[gpui::test]
fn hidden_driver_does_not_resume_a_stale_callback(cx: &mut TestAppContext) {
    setup(cx);
    cx.add_window(|_, _| Empty);
    cx.add_window(|_, _| Empty);
    let handles = cx.update(|cx| {
        ThemeManager::switch_to(&"night".into(), cx).unwrap();
        cx.windows()
    });
    cx.simulate_window_visibility_change(handles[0], WindowVisibility::Hidden);
    cx.simulate_window_visibility_change(handles[0], WindowVisibility::Visible);
    handles[1]
        .update(cx, |_, window, cx| {
            cx.background_executor().advance_clock(Duration::from_millis(500));
            window.simulate_next_frame(cx);
            assert_eq!(ThemeManager::current(cx).id, ThemeId::from("night"));
        })
        .unwrap();
}

#[gpui::test]
fn no_window_zero_duration_and_reduced_motion_apply_immediately(cx: &mut TestAppContext) {
    setup(cx);
    cx.update(|cx| {
        ThemeManager::switch_to(&"night".into(), cx).unwrap();
        assert_eq!(ThemeManager::current(cx).id, ThemeId::from("night"));
    });
    cx.add_window(|_, _| Empty);
    cx.update(|cx| {
        ThemeManager::switch_to(&"instant".into(), cx).unwrap();
        assert_eq!(ThemeManager::current(cx).id, ThemeId::from("instant"));
        cx.set_reduce_motion(true);
        ThemeManager::switch_to(&"night".into(), cx).unwrap();
        assert_eq!(ThemeManager::current(cx).id, ThemeId::from("night"));
        assert_eq!(
            Theme::global(cx).tokens.colors.primary,
            ThemeManager::current(cx).colors.accent
        );
    });
}
