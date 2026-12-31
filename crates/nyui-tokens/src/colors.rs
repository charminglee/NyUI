use crate::ThemeMode;

pub const DEFAULT_ACCENT_LIGHT: u32 = 0xCE3E35;
pub const DEFAULT_ACCENT_DARK: u32 = 0xE05A50;

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const fn rgb(hex: u32) -> Self {
        Self::rgba(hex, 1.)
    }

    pub const fn rgba(hex: u32, alpha: f32) -> Self {
        Self {
            r: (hex >> 16) as u8,
            g: (hex >> 8) as u8,
            b: hex as u8,
            a: (alpha * 255. + 0.5) as u8,
        }
    }

    pub fn opacity(self, alpha: f32) -> Self {
        Self {
            a: (self.a as f32 * alpha.clamp(0., 1.)).round() as u8,
            ..self
        }
    }

    pub fn blend(self, target: Self, t: f32) -> Self {
        mix(self.to_rgba_f32(), target.to_rgba_f32(), t).into()
    }

    pub fn to_rgba_f32(self) -> [f32; 4] {
        [self.r, self.g, self.b, self.a].map(|c| c as f32 / 255.)
    }
}

impl From<[f32; 4]> for Color {
    fn from(value: [f32; 4]) -> Self {
        let [r, g, b, a] = value.map(|c| (c * 255.).round() as u8);
        Self { r, g, b, a }
    }
}

fn mix(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    let t = if t.is_nan() { 0. } else { t.clamp(0., 1.) };
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

macro_rules! semantic_colors {
    ($name:ident, $rgba:ident { $($field:ident : $light:expr, $dark:expr;)+ }) => {
        #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct $name<C = Color> {
            $(pub $field: C,)+
        }

        impl<C> $name<C> {
            pub fn with_colors(mode: ThemeMode, $rgba: impl Fn(u32, f32) -> C) -> Self {
                match mode {
                    ThemeMode::Light => Self { $($field: $light,)+ },
                    ThemeMode::Dark => Self { $($field: $dark,)+ },
                }
            }
        }

        impl $name {
            pub fn new(mode: ThemeMode) -> Self {
                Self::with_colors(mode, Color::rgba)
            }
        }
    };
}

semantic_colors!(Palette, rgba {
    canvas: rgba(0xF4F5F7, 1.), rgba(0x14161A, 1.);
    surface: rgba(0xFFFFFF, 1.), rgba(0x1C1F26, 1.);
    surface_hover: rgba(0xECEFF3, 1.), rgba(0x252932, 1.);
    surface_pressed: rgba(0xE1E6EC, 1.), rgba(0x2E333F, 1.);
    surface_muted: rgba(0xECEFF2, 1.), rgba(0x242831, 1.);
    scrim: rgba(0x101216, 0.48), rgba(0x080A0E, 0.68);
    border: rgba(0xCFD6DF, 1.), rgba(0x343A46, 1.);
    rule: rgba(0xE2E6EC, 1.), rgba(0x272C36, 1.);
    input_border: rgba(0xBAC3CF, 1.), rgba(0x424A59, 1.);
    focus: rgba(DEFAULT_ACCENT_LIGHT, 1.), rgba(DEFAULT_ACCENT_DARK, 1.);
    text: rgba(0x181B20, 1.), rgba(0xEDF0F5, 1.);
    text_muted: rgba(0x5B6470, 1.), rgba(0x9BA3B0, 1.);
    accent: rgba(DEFAULT_ACCENT_LIGHT, 1.), rgba(DEFAULT_ACCENT_DARK, 1.);
    accent_hover: rgba(0xB9362E, 1.), rgba(0xE86F66, 1.);
    accent_pressed: rgba(0xA12D26, 1.), rgba(0xCC4B42, 1.);
    on_accent: rgba(0xFFFFFF, 1.), rgba(0x181B20, 1.);
    highlight: rgba(0xF9E6E5, 1.), rgba(0x382325, 1.);
    on_highlight: rgba(0x9A2620, 1.), rgba(0xF5A39D, 1.);
    selection: rgba(DEFAULT_ACCENT_LIGHT, 0.24), rgba(DEFAULT_ACCENT_DARK, 0.32);
    danger: rgba(0xC9342B, 1.), rgba(0xE5534B, 1.);
    danger_hover: rgba(0xB32B23, 1.), rgba(0xEE6B64, 1.);
    danger_pressed: rgba(0x99231C, 1.), rgba(0xCC423A, 1.);
    on_danger: rgba(0xFFFFFF, 1.), rgba(0xFFFFFF, 1.);
    success: rgba(0x2B7A5B, 1.), rgba(0x46B383, 1.);
    warning: rgba(0xA6630C, 1.), rgba(0xE5A93C, 1.);
    control_track: rgba(0x181B20, 0.20), rgba(0xEDF0F5, 0.24);
    control_thumb: rgba(0xFFFFFF, 1.), rgba(0xF3F5F7, 1.);
    inverse_surface: rgba(0x222428, 1.), rgba(0x101216, 1.);
    inverse_header: rgba(0x2A2D33, 1.), rgba(0x181B21, 1.);
    inverse_footer: rgba(0x1C1E22, 1.), rgba(0x0D0F12, 1.);
    inverse_hover: rgba(0xFFFFFF, 0.10), rgba(0xFFFFFF, 0.08);
    inverse_pressed: rgba(0xFFFFFF, 0.18), rgba(0xFFFFFF, 0.15);
    inverse_border: rgba(0x525866, 1.), rgba(0x3A404D, 1.);
    inverse_rule: rgba(0x393E49, 1.), rgba(0x262A33, 1.);
    on_inverse: rgba(0xF3F5F7, 1.), rgba(0xF3F5F7, 1.);
    on_inverse_muted: rgba(0xB8C0CC, 1.), rgba(0x9CA4B2, 1.);
});

semantic_colors!(SyntaxPalette, rgba {
    comment: rgba(0x636C78, 1.), rgba(0x7E8796, 1.);
    keyword: rgba(0xA9332B, 1.), rgba(0xF07A70, 1.);
    property: rgba(0x245580, 1.), rgba(0x79B8F2, 1.);
    string: rgba(0x2D6A4F, 1.), rgba(0x74C69D, 1.);
    function: rgba(0x6E4287, 1.), rgba(0xC792EA, 1.);
    number: rgba(0x8F571D, 1.), rgba(0xE6B472, 1.);
});

fn luminance([r, g, b, _]: [f32; 4]) -> f32 {
    let linear = |c: f32| {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
}

/// 派生色在浮点空间计算，桌面主题无需经过 8 位量化。
pub struct Accent {
    pub color:           [f32; 4],
    pub on_accent:       Color,
    pub hover:           [f32; 4],
    pub pressed:         [f32; 4],
    pub highlight:       [f32; 4],
    pub on_highlight:    [f32; 4],
    pub selection_alpha: f32,
}

impl Accent {
    pub fn lightness(mode: ThemeMode, l: f32) -> f32 {
        match mode {
            ThemeMode::Dark if l < 0.56 => 0.58,
            ThemeMode::Light if l > 0.62 => 0.55,
            _ => l,
        }
    }

    pub fn new(mode: ThemeMode, mut raw: [f32; 4], surface: [f32; 4]) -> Self {
        let dark = mode == ThemeMode::Dark;
        raw[3] = 1.;
        let [r, g, b, _] = raw;
        let l = (r.max(g).max(b) + r.min(g).min(b)) * 0.5;
        let next = Self::lightness(mode, l);
        if l != next {
            // 保持 HSL 饱和度，按亮度变化调整色度。
            let scale = next.min(1. - next) / l.min(1. - l).max(f32::EPSILON);
            for c in &mut raw[..3] {
                *c = (next + (*c - l) * scale).clamp(0., 1.);
            }
        }
        let white = Color::rgb(0xFFFFFF);
        let black = Color::rgb(0);
        let contrast = if dark { white } else { black }.to_rgba_f32();
        Self {
            color:           raw,
            on_accent:       accent_foreground(raw),
            hover:           mix(raw, contrast, if dark { 0.12 } else { 0.10 }),
            pressed:         mix(raw, black.to_rgba_f32(), if dark { 0.14 } else { 0.22 }),
            highlight:       mix(surface, raw, if dark { 0.22 } else { 0.13 }),
            on_highlight:    mix(raw, contrast, if dark { 0.25 } else { 0.28 }),
            selection_alpha: if dark { 0.32 } else { 0.24 },
        }
    }
}

fn accent_foreground(color: [f32; 4]) -> Color {
    let ink = Color::rgb(0x181B20);
    let lightness = luminance(color);
    if 1.05 / (lightness + 0.05) >= 4.5 {
        Color::rgb(0xFFFFFF)
    } else if (lightness + 0.05) / (luminance(ink.to_rgba_f32()) + 0.05) >= 4.5 {
        ink
    } else {
        Color::rgb(0)
    }
}

impl Palette {
    pub fn apply_accent(&mut self, mode: ThemeMode, color: Color) {
        let accent = Accent::new(mode, color.to_rgba_f32(), self.surface.to_rgba_f32());
        self.accent = accent.color.into();
        self.focus = self.accent;
        // 8 位量化可能使临界色越过对比度阈值。
        self.on_accent = accent_foreground(self.accent.to_rgba_f32());
        self.accent_hover = accent.hover.into();
        self.accent_pressed = accent.pressed.into();
        self.highlight = accent.highlight.into();
        self.on_highlight = accent.on_highlight.into();
        self.selection = self.accent.opacity(accent.selection_alpha);
    }
}

#[cfg(test)]
#[path = "tests/colors.rs"]
mod tests;
