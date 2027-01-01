mod colors;
mod metrics;

use std::sync::LazyLock;

pub use colors::{Accent, Color, DEFAULT_ACCENT_DARK, DEFAULT_ACCENT_LIGHT, Palette, SyntaxPalette};
pub use metrics::{Density, ElevationScale, MetricScale, Radius, Shadow, Spacing, TypeScale, TypeStyle};

/// 桌面和轻量渲染器共用的诊断色，首次构建界面时读取一次开关。
pub fn debug_layout_color() -> Option<Color> {
    static COLOR: LazyLock<Option<Color>> = LazyLock::new(|| {
        (std::env::var("NYUI_DEBUG_LAYOUT").as_deref() == Ok("1")).then_some(Color::rgba(0xFF1678, 0.75))
    });
    *COLOR
}

#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    Light,
    Dark,
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Debug, PartialEq)]
pub struct ThemeTokens {
    pub id:         String,
    pub mode:       ThemeMode,
    pub colors:     Palette,
    pub syntax:     SyntaxPalette,
    pub typography: TypeScale,
    pub metrics:    MetricScale,
    pub elevation:  ElevationScale,
}

impl ThemeTokens {
    pub fn new(id: impl Into<String>, mode: ThemeMode) -> Self {
        Self {
            id: id.into(),
            mode,
            colors: Palette::new(mode),
            syntax: SyntaxPalette::new(mode),
            typography: TypeScale::default(),
            metrics: MetricScale::default(),
            elevation: ElevationScale::new(mode),
        }
    }

    pub fn apply_accent(&mut self, color: Color) {
        self.colors.apply_accent(self.mode, color);
    }
}
