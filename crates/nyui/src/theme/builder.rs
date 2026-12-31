use gpui_kit::{Hsla, Pixels, px};

use super::{ThemeDefinition, ThemeExtension, ThemeId, ThemeMode};
use crate::tokens::{Colors, Density, Elevation, Metrics, MotionTokens, SyntaxColors, Typography, apply_accent};

pub struct ThemeBuilder(ThemeDefinition);

#[derive(Clone)]
struct DisplayFamily(String);

impl ThemeExtension for DisplayFamily {
    fn blend(&self, target: &Self, t: f32) -> Self {
        if t < 0.5 { self } else { target }.clone()
    }
}

impl ThemeDefinition {
    /// 导出两种渲染器共享的令牌，动效和业务扩展由桌面端持有。
    pub fn to_tokens(&self) -> nyui_tokens::ThemeTokens {
        let mut typography = nyui_tokens::TypeScale::from(&self.typography);
        if let Some(display) = self.extension::<DisplayFamily>() {
            typography.display_family.clone_from(&display.0);
        }
        nyui_tokens::ThemeTokens {
            id: self.id.0.to_string(),
            mode: self.mode,
            colors: self.colors.into(),
            syntax: self.syntax.into(),
            typography,
            metrics: self.metrics.into(),
            elevation: (&self.elevation).into(),
        }
    }
}

impl ThemeBuilder {
    pub fn from_tokens(tokens: &nyui_tokens::ThemeTokens) -> Self {
        Self(ThemeDefinition {
            id:         tokens.id.clone().into(),
            mode:       tokens.mode,
            colors:     tokens.colors.into(),
            syntax:     tokens.syntax.into(),
            typography: (&tokens.typography).into(),
            metrics:    tokens.metrics.into(),
            elevation:  tokens.elevation.into(),
            motion:     MotionTokens::default(),
            extensions: Default::default(),
        })
        .extension(DisplayFamily(tokens.typography.display_family.clone()))
    }

    pub fn light(id: impl Into<ThemeId>) -> Self {
        Self::new(id.into(), ThemeMode::Light)
    }

    pub fn dark(id: impl Into<ThemeId>) -> Self {
        Self::new(id.into(), ThemeMode::Dark)
    }

    fn new(id: ThemeId, mode: ThemeMode) -> Self {
        Self(ThemeDefinition {
            id,
            mode,
            colors: Colors::new(mode),
            syntax: SyntaxColors::new(mode),
            typography: Typography::default(),
            metrics: Metrics::default(),
            elevation: Elevation::new(mode),
            motion: MotionTokens::default(),
            extensions: Default::default(),
        })
    }

    pub fn accent(mut self, color: impl Into<Hsla>) -> Self {
        apply_accent(&mut self.0.colors, self.0.mode, color.into());
        self
    }

    pub fn radius(mut self, radius: Pixels) -> Self {
        let r = &mut self.0.metrics.radius;
        r.sm = radius;
        r.md = radius + px(2.);
        r.lg = radius * 2.;
        self
    }

    pub fn density(mut self, density: Density) -> Self {
        self.0.metrics.set_density(density);
        self
    }

    pub fn extension(mut self, extension: impl ThemeExtension) -> Self {
        self.0.extensions.insert(extension);
        self
    }

    pub fn colors(mut self, edit: impl FnOnce(&mut Colors)) -> Self {
        edit(&mut self.0.colors);
        self
    }

    pub fn syntax(mut self, edit: impl FnOnce(&mut SyntaxColors)) -> Self {
        edit(&mut self.0.syntax);
        self
    }

    pub fn typography(mut self, edit: impl FnOnce(&mut Typography)) -> Self {
        edit(&mut self.0.typography);
        self
    }

    pub fn metrics(mut self, edit: impl FnOnce(&mut Metrics)) -> Self {
        edit(&mut self.0.metrics);
        self
    }

    pub fn elevation(mut self, edit: impl FnOnce(&mut Elevation)) -> Self {
        edit(&mut self.0.elevation);
        self
    }

    pub fn motion(mut self, edit: impl FnOnce(&mut MotionTokens)) -> Self {
        edit(&mut self.0.motion);
        self
    }

    pub fn build(self) -> ThemeDefinition {
        self.0
    }
}
