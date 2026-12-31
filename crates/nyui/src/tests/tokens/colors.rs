use crate::gpui::{self, Hsla, Rgba, px, rgb};
use crate::motion::mix_color;
use crate::theme::ThemeBuilder;
use crate::tokens::Density;

fn luminance(c: Hsla) -> f32 {
    let c = Rgba::from(c);
    let linear = |x: f32| {
        if x <= 0.04045 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(c.r) + 0.7152 * linear(c.g) + 0.0722 * linear(c.b)
}

#[gpui::test]
fn shared_theme_round_trip_preserves_custom_values() {
    use nyui_tokens::{Color, ThemeMode, ThemeTokens};
    let mut t = ThemeTokens::new("custom", ThemeMode::Dark);
    t.apply_accent(Color::rgb(0x00AA88));
    t.metrics.set_density(Density::Compact);
    t.typography.display_family = "Display".into();
    t.typography.heading.weight = 660.;
    t.elevation.overlay_shadow[0].inset = true;
    t.syntax.keyword = Color::rgba(0xFA3344, 0.42);
    assert_eq!(ThemeBuilder::from_tokens(&t).build().to_tokens(), t);
    assert_eq!(
        ThemeBuilder::dark("custom").build().to_tokens(),
        ThemeTokens::new("custom", ThemeMode::Dark)
    );
}

#[gpui::test]
fn warm_red_defaults_and_derived_foregrounds_meet_aa() {
    let light = ThemeBuilder::light("light").build();
    let dark = ThemeBuilder::dark("dark").build();
    assert_eq!(light.elevation.menu_shadow.a, 0.14);
    assert_eq!(dark.elevation.overlay_shadow[0].color.a, 0.24);
    assert_eq!(light.colors.accent, rgb(0xCE3E35).into());
    assert_eq!(dark.colors.accent, rgb(0xE05A50).into());
    for c in [
        light.colors,
        dark.colors,
        ThemeBuilder::dark("red").accent(rgb(0xCE3E35)).build().colors,
        ThemeBuilder::light("yellow").accent(rgb(0xFFFF00)).build().colors,
        ThemeBuilder::light("green").accent(rgb(0x087C68)).build().colors,
        ThemeBuilder::light("gray").accent(rgb(0x808080)).build().colors,
    ] {
        let a = luminance(c.accent);
        let b = luminance(c.on_accent);
        assert!((a.max(b) + 0.05) / (a.min(b) + 0.05) >= 4.5);
        assert_eq!(c.accent, c.focus);
    }
    assert_eq!(light.colors.on_accent, rgb(0xFFFFFF).into());
    assert_eq!(dark.colors.on_accent, rgb(0x181B20).into());
}

#[gpui::test]
fn customization_respects_order_density_and_mode() {
    let theme = ThemeBuilder::dark("teal")
        .accent(Hsla::from(rgb(0x087C68)).opacity(0.2))
        .colors(|c| c.focus = c.success)
        .density(Density::Compact)
        .radius(px(7.))
        .build();
    assert_eq!(theme.colors.accent.l, 0.58);
    assert_eq!(theme.colors.accent.a, 1.);
    assert_eq!(theme.colors.selection.a, 0.32);
    assert_eq!(theme.colors.focus, theme.colors.success);
    assert_eq!(theme.metrics.control_height, px(36.) * 0.88);
    assert_eq!(theme.metrics.border, px(1.));
    assert_eq!(theme.metrics.radius.md, px(9.));
    assert_eq!(theme.metrics.radius.lg, px(14.));
    assert_eq!(theme.typography.body.size, px(14.));
    assert_eq!(
        ThemeBuilder::light("pale")
            .accent(rgb(0xFFEEEE))
            .build()
            .colors
            .accent
            .l,
        0.55
    );
}

#[gpui::test]
fn rgba_interpolation_preserves_endpoints_and_alpha() {
    let a = Hsla::from(rgb(0xFF0012)).opacity(0.2);
    let b = Hsla::from(rgb(0xFF1200)).opacity(0.8);
    assert_eq!(mix_color(a, b, 0.), a);
    assert_eq!(mix_color(a, b, 1.), b);
    let mid = Rgba::from(mix_color(a, b, 0.5));
    for (actual, expected) in [(mid.r, 1.), (mid.g, 9. / 255.), (mid.b, 9. / 255.), (mid.a, 0.5)] {
        assert!((actual - expected).abs() < 0.00001);
    }
}
