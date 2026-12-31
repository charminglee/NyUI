use nyui_tokens::{Accent, Color, Palette, SyntaxPalette};
pub use nyui_tokens::{DEFAULT_ACCENT_DARK, DEFAULT_ACCENT_LIGHT};

use crate::gpui::{Hsla, Rgba, rgb};
use crate::motion::mix_color;
use crate::theme::ThemeMode;

fn channels(value: Hsla) -> [f32; 4] {
    let Rgba { r, g, b, a } = value.into();
    [r, g, b, a]
}

fn hsla([r, g, b, a]: [f32; 4]) -> Hsla {
    Rgba { r, g, b, a }.into()
}

pub(super) fn from_color(value: Color) -> Hsla {
    hsla(value.to_rgba_f32())
}

pub(super) fn to_color(value: Hsla) -> Color {
    channels(value).into()
}

macro_rules! semantic_colors {
    ($name:ident, $palette:ident, $($field:ident)+) => {
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct $name {
            $(pub $field: Hsla,)+
        }

        impl $name {
            pub fn new(mode: ThemeMode) -> Self {
                let colors = $palette::with_colors(mode, |hex, alpha| Hsla::from(rgb(hex)).opacity(alpha));
                Self { $($field: colors.$field,)+ }
            }

            pub fn blend(self, target: Self, t: f32) -> Self {
                Self { $($field: mix_color(self.$field, target.$field, t),)+ }
            }
        }

        impl From<$palette> for $name {
            fn from(value: $palette) -> Self {
                Self { $($field: from_color(value.$field),)+ }
            }
        }

        impl From<$name> for $palette {
            fn from(value: $name) -> Self {
                Self { $($field: to_color(value.$field),)+ }
            }
        }
    };
}

semantic_colors!(Colors, Palette,
    canvas surface surface_hover surface_pressed surface_muted scrim border rule input_border focus text text_muted
    accent accent_hover accent_pressed on_accent highlight on_highlight selection danger danger_hover
    danger_pressed on_danger success warning control_track control_thumb inverse_surface inverse_header
    inverse_footer inverse_hover inverse_pressed inverse_border inverse_rule on_inverse on_inverse_muted
);
semantic_colors!(SyntaxColors, SyntaxPalette, comment keyword property string function number);

pub fn apply_accent(colors: &mut Colors, mode: ThemeMode, mut raw: Hsla) {
    raw.a = 1.;
    raw.l = Accent::lightness(mode, raw.l);
    let accent = Accent::new(mode, channels(raw), channels(colors.surface));
    colors.accent = raw;
    colors.focus = raw;
    colors.on_accent = from_color(accent.on_accent);
    colors.accent_hover = hsla(accent.hover);
    colors.accent_pressed = hsla(accent.pressed);
    colors.highlight = hsla(accent.highlight);
    colors.on_highlight = hsla(accent.on_highlight);
    colors.selection = raw.opacity(accent.selection_alpha);
}
