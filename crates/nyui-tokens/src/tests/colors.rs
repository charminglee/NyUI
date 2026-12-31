use super::{Color, luminance};
use crate::{ThemeMode, ThemeTokens};

#[test]
fn rgba_round_trips_and_opacity_scales_existing_alpha() {
    let c = Color::rgba(0x127FED, 0.5);
    assert_eq!([c.r, c.g, c.b, c.a], [18, 127, 237, 128]);
    assert_eq!(Color::from(c.to_rgba_f32()), c);
    assert_eq!(c.opacity(0.5), Color::rgba(0x127FED, 0.25));
    assert_eq!(c.opacity(2.), c);
    assert_eq!(c.opacity(-1.).a, 0);
}

#[test]
fn blending_clamps_the_fraction_and_interpolates_alpha() {
    let a = Color::rgba(0xFF0000, 0.);
    let b = Color::rgb(0x0000FF);
    assert_eq!(a.blend(b, 0.5), Color::rgba(0x800080, 0.5));
    assert_eq!(a.blend(b, f32::NAN), a);
    assert_eq!(a.blend(b, -0.1), a);
    assert_eq!(a.blend(b, 1.1), b);
}

#[test]
fn stored_accent_and_foreground_meet_aa_after_rounding() {
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        let mut theme = ThemeTokens::new("contrast", mode);
        for hex in [0, 0xFFFFFF, 0x222233, 0x087C68, 0x808080, 0xFFFF00] {
            theme.apply_accent(Color::rgba(hex, 0.3));
            let palette = theme.colors;
            assert_eq!(palette.focus, palette.accent);
            assert_eq!(palette.accent.a, 255);
            let a = luminance(palette.accent.to_rgba_f32());
            let b = luminance(palette.on_accent.to_rgba_f32());
            let contrast = (a.max(b) + 0.05) / (a.min(b) + 0.05);
            assert!(contrast >= 4.5, "{mode:?} #{hex:06X} {contrast}");
        }
    }
}

#[cfg(feature = "serde")]
#[test]
fn json_round_trip_preserves_custom_theme() {
    let mut theme = ThemeTokens::new("夜间", ThemeMode::Dark);
    theme.apply_accent(Color::rgb(0x087C68));
    theme.metrics.set_density(crate::Density::Compact);
    theme.typography.family = "等线".into();
    theme.syntax.keyword = Color::rgba(0x33AAFF, 0.42);
    theme.elevation.overlay_shadow[0].inset = true;
    let json = serde_json::to_vec(&theme).unwrap();
    assert_eq!(serde_json::from_slice::<ThemeTokens>(&json).unwrap(), theme);
}
