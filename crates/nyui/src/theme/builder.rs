use gpui_kit::{Hsla, Pixels, px};

use super::{ThemeDefinition, ThemeExtension, ThemeId, ThemeMode};
use crate::tokens::{Colors, Density, Elevation, Metrics, MotionTokens, SyntaxColors, Typography, apply_accent};

pub struct ThemeBuilder(ThemeDefinition);

impl ThemeBuilder {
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
