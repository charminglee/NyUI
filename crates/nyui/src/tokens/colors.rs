use gpui_kit::{Hsla, Rgba, rgb};

use crate::motion::mix_color;
use crate::theme::ThemeMode;

pub const DEFAULT_ACCENT_LIGHT: u32 = 0xCE3E35;
pub const DEFAULT_ACCENT_DARK: u32 = 0xE05A50;

macro_rules! semantic_colors {
    ($name:ident { $($field:ident : $light:expr, $dark:expr;)+ }) => {
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct $name {
            $(pub $field: Hsla,)+
        }

        impl $name {
            pub fn new(mode: ThemeMode) -> Self {
                match mode {
                    ThemeMode::Light => Self { $($field: $light,)+ },
                    ThemeMode::Dark => Self { $($field: $dark,)+ },
                }
            }

            pub fn blend(self, target: Self, t: f32) -> Self {
                Self { $($field: mix_color(self.$field, target.$field, t),)+ }
            }
        }
    };
}

fn color(value: u32) -> Hsla {
    rgb(value).into()
}

semantic_colors!(Colors {
    canvas: color(0xF4F5F7), color(0x14161A);
    surface: color(0xFFFFFF), color(0x1C1F26);
    surface_hover: color(0xECEFF3), color(0x252932);
    surface_pressed: color(0xE1E6EC), color(0x2E333F);
    surface_muted: color(0xECEFF2), color(0x242831);
    scrim: color(0x101216).opacity(0.48), color(0x080A0E).opacity(0.68);
    border: color(0xCFD6DF), color(0x343A46);
    rule: color(0xE2E6EC), color(0x272C36);
    input_border: color(0xBAC3CF), color(0x424A59);
    focus: color(DEFAULT_ACCENT_LIGHT), color(DEFAULT_ACCENT_DARK);
    text: color(0x181B20), color(0xEDF0F5);
    text_muted: color(0x5B6470), color(0x9BA3B0);
    accent: color(DEFAULT_ACCENT_LIGHT), color(DEFAULT_ACCENT_DARK);
    accent_hover: color(0xB9362E), color(0xE86F66);
    accent_pressed: color(0xA12D26), color(0xCC4B42);
    on_accent: color(0xFFFFFF), color(0x181B20);
    highlight: color(0xF9E6E5), color(0x382325);
    on_highlight: color(0x9A2620), color(0xF5A39D);
    selection: color(DEFAULT_ACCENT_LIGHT).opacity(0.24), color(DEFAULT_ACCENT_DARK).opacity(0.32);
    danger: color(0xC9342B), color(0xE5534B);
    danger_hover: color(0xB32B23), color(0xEE6B64);
    danger_pressed: color(0x99231C), color(0xCC423A);
    on_danger: color(0xFFFFFF), color(0xFFFFFF);
    success: color(0x2B7A5B), color(0x46B383);
    warning: color(0xA6630C), color(0xE5A93C);
    control_track: color(0x181B20).opacity(0.20), color(0xEDF0F5).opacity(0.24);
    control_thumb: color(0xFFFFFF), color(0xF3F5F7);
    inverse_surface: color(0x222428), color(0x101216);
    inverse_header: color(0x2A2D33), color(0x181B21);
    inverse_footer: color(0x1C1E22), color(0x0D0F12);
    inverse_hover: color(0xFFFFFF).opacity(0.10), color(0xFFFFFF).opacity(0.08);
    inverse_pressed: color(0xFFFFFF).opacity(0.18), color(0xFFFFFF).opacity(0.15);
    inverse_border: color(0x525866), color(0x3A404D);
    inverse_rule: color(0x393E49), color(0x262A33);
    on_inverse: color(0xF3F5F7), color(0xF3F5F7);
    on_inverse_muted: color(0xB8C0CC), color(0x9CA4B2);
});

semantic_colors!(SyntaxColors {
    comment: color(0x636C78), color(0x7E8796);
    keyword: color(0xA9332B), color(0xF07A70);
    property: color(0x245580), color(0x79B8F2);
    string: color(0x2D6A4F), color(0x74C69D);
    function: color(0x6E4287), color(0xC792EA);
    number: color(0x8F571D), color(0xE6B472);
});

fn luminance(color: Hsla) -> f32 {
    let Rgba { r, g, b, .. } = color.into();
    let linear = |c: f32| {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
}

pub fn apply_accent(colors: &mut Colors, mode: ThemeMode, mut raw: Hsla) {
    raw.a = 1.;
    let dark = mode == ThemeMode::Dark;
    if dark && raw.l < 0.56 {
        raw.l = 0.58;
    } else if !dark && raw.l > 0.62 {
        raw.l = 0.55;
    }
    let white = color(0xFFFFFF);
    let black = color(0);
    let ink = color(0x181B20);
    let lightness = luminance(raw);
    // 白字与常规深色文字都不足 4.5:1 时，用纯黑覆盖中间亮度区间。
    colors.on_accent = if 1.05 / (lightness + 0.05) >= 4.5 {
        white
    } else if (lightness + 0.05) / (luminance(ink) + 0.05) >= 4.5 {
        ink
    } else {
        black
    };
    colors.accent = raw;
    colors.focus = raw;
    if dark {
        colors.accent_hover = mix_color(raw, white, 0.12);
        colors.accent_pressed = mix_color(raw, black, 0.14);
        colors.highlight = mix_color(colors.surface, raw, 0.22);
        colors.on_highlight = mix_color(raw, white, 0.25);
        colors.selection = raw.opacity(0.32);
    } else {
        colors.accent_hover = mix_color(raw, black, 0.10);
        colors.accent_pressed = mix_color(raw, black, 0.22);
        colors.highlight = mix_color(colors.surface, raw, 0.13);
        colors.on_highlight = mix_color(raw, black, 0.28);
        colors.selection = raw.opacity(0.24);
    }
}
