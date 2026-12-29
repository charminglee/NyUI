use gpui_kit::base::motion::Interpolate;
use gpui_kit::base::{RadiusTokens, SpacingTokens, TextStyleToken};
use gpui_kit::{BoxShadow, FontWeight, Hsla, Pixels, SharedString, px, rgb};

use crate::motion::mix_color;
use crate::theme::ThemeMode;

#[derive(Clone, Debug, PartialEq)]
pub struct Typography {
    pub family:      SharedString,
    pub mono_family: SharedString,
    pub hint:        TextStyleToken,
    pub caption:     TextStyleToken,
    pub label:       TextStyleToken,
    pub body:        TextStyleToken,
    pub subtitle:    TextStyleToken,
    pub heading:     TextStyleToken,
    pub mono:        TextStyleToken,
    pub regular:     FontWeight,
    pub medium:      FontWeight,
    pub semibold:    FontWeight,
    pub bold:        FontWeight,
}

impl Default for Typography {
    fn default() -> Self {
        let style = |size, height, weight| {
            let mut token = TextStyleToken::default();
            token.size = px(size);
            token.line_height = px(height);
            token.weight = weight;
            token
        };
        Self {
            family:      "Microsoft YaHei UI".into(),
            mono_family: "Consolas".into(),
            hint:        style(11., 16., FontWeight::NORMAL),
            caption:     style(12., 17., FontWeight::NORMAL),
            label:       style(13., 19., FontWeight::MEDIUM),
            body:        style(14., 20., FontWeight::NORMAL),
            subtitle:    style(17., 24., FontWeight::SEMIBOLD),
            heading:     style(22., 30., FontWeight::BOLD),
            mono:        style(13., 21.5, FontWeight::NORMAL),
            regular:     FontWeight::NORMAL,
            medium:      FontWeight::MEDIUM,
            semibold:    FontWeight::SEMIBOLD,
            bold:        FontWeight::BOLD,
        }
    }
}

#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Density {
    Compact,
    #[default]
    Normal,
    Comfortable,
}

impl Density {
    pub fn scale(self) -> f32 {
        match self {
            Self::Compact => 0.88,
            Self::Normal => 1.,
            Self::Comfortable => 1.12,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Metrics {
    pub density:           Density,
    pub spacing:           SpacingTokens,
    pub radius:            RadiusTokens,
    pub border:            Pixels,
    pub padding:           Pixels,
    pub dialog_padding:    Pixels,
    pub control_height:    Pixels,
    pub control_height_sm: Pixels,
    pub nav_item_height:   Pixels,
    pub icon_size:         Pixels,
    pub switch_width:      Pixels,
    pub switch_height:     Pixels,
    pub check_size:        Pixels,
    pub toast_width:       Pixels,
}

impl Default for Metrics {
    fn default() -> Self {
        let mut spacing = SpacingTokens::default();
        spacing.sm = px(6.);
        spacing.md = px(8.);
        spacing.lg = px(12.);
        spacing.xl = px(16.);
        spacing.xxl = px(24.);
        let mut radius = RadiusTokens::default();
        radius.sm = px(6.);
        radius.md = px(8.);
        radius.lg = px(12.);
        radius.xl = px(16.);
        Self {
            density: Density::Normal,
            spacing,
            radius,
            border: px(1.),
            padding: px(14.),
            dialog_padding: px(24.),
            control_height: px(36.),
            control_height_sm: px(28.),
            nav_item_height: px(44.),
            icon_size: px(16.),
            switch_width: px(36.),
            switch_height: px(20.),
            check_size: px(16.),
            toast_width: px(360.),
        }
    }
}

impl Metrics {
    pub fn set_density(&mut self, density: Density) {
        let factor = density.scale() / self.density.scale();
        self.density = density;
        let s = &mut self.spacing;
        for value in [
            &mut s.xxs,
            &mut s.xs,
            &mut s.sm,
            &mut s.md,
            &mut s.lg,
            &mut s.xl,
            &mut s.xxl,
            &mut self.padding,
            &mut self.dialog_padding,
            &mut self.control_height,
            &mut self.control_height_sm,
            &mut self.nav_item_height,
        ] {
            *value *= factor;
        }
    }

    pub fn focus_ring(&self, color: Hsla) -> Vec<BoxShadow> {
        vec![BoxShadow::new(px(0.), px(0.), color).spread_radius(px(2.))]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Elevation {
    pub disabled_opacity: f32,
    pub inverse_disabled_opacity: f32,
    pub menu_shadow: Hsla,
    pub overlay_shadow: [BoxShadow; 2],
}

impl Elevation {
    pub fn new(mode: ThemeMode) -> Self {
        let dark = mode == ThemeMode::Dark;
        let color: Hsla = rgb(if dark { 0 } else { 0x181B20 }).into();
        Self {
            disabled_opacity: 0.5,
            inverse_disabled_opacity: 0.45,
            menu_shadow: color.opacity(if dark { 0.42 } else { 0.14 }),
            overlay_shadow: [
                BoxShadow::new(px(0.), px(2.), color.opacity(if dark { 0.24 } else { 0.06 })).blur_radius(px(6.)),
                BoxShadow::new(px(0.), px(14.), color.opacity(if dark { 0.44 } else { 0.14 })).blur_radius(px(40.)),
            ],
        }
    }

    pub fn blend(&self, target: &Self, t: f32) -> Self {
        Self {
            disabled_opacity: self.disabled_opacity.interpolate(&target.disabled_opacity, t),
            inverse_disabled_opacity: self
                .inverse_disabled_opacity
                .interpolate(&target.inverse_disabled_opacity, t),
            menu_shadow: mix_color(self.menu_shadow, target.menu_shadow, t),
            overlay_shadow: std::array::from_fn(|i| {
                let a = &self.overlay_shadow[i];
                let b = &target.overlay_shadow[i];
                BoxShadow {
                    color:         mix_color(a.color, b.color, t),
                    offset:        a.offset.interpolate(&b.offset, t),
                    blur_radius:   a.blur_radius.interpolate(&b.blur_radius, t),
                    spread_radius: a.spread_radius.interpolate(&b.spread_radius, t),
                    inset:         if t < 0.5 { a.inset } else { b.inset },
                }
            }),
        }
    }
}
