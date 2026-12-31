use gpui_kit::base::motion::Interpolate;
use gpui_kit::base::{RadiusTokens, SpacingTokens, TextStyleToken};
pub use nyui_tokens::Density;
use nyui_tokens::{ElevationScale, MetricScale, Radius, Shadow, Spacing, TypeScale, TypeStyle};

use super::colors::{from_color, to_color};
use crate::gpui::{BoxShadow, FontWeight, Hsla, Pixels, SharedString, px, rgb};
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
        Self::from(&TypeScale::default())
    }
}

impl From<&TypeScale> for Typography {
    fn from(t: &TypeScale) -> Self {
        let style = |s: TypeStyle| {
            let mut token = TextStyleToken::default();
            token.size = px(s.size);
            token.line_height = px(s.line_height);
            token.weight = FontWeight(s.weight);
            token
        };
        Self {
            family:      t.family.clone().into(),
            mono_family: t.mono_family.clone().into(),
            hint:        style(t.hint),
            caption:     style(t.caption),
            label:       style(t.label),
            body:        style(t.body),
            subtitle:    style(t.subtitle),
            heading:     style(t.heading),
            mono:        style(t.mono),
            regular:     FontWeight(t.regular),
            medium:      FontWeight(t.medium),
            semibold:    FontWeight(t.semibold),
            bold:        FontWeight(t.bold),
        }
    }
}

impl From<&Typography> for TypeScale {
    fn from(t: &Typography) -> Self {
        let style = |s: TextStyleToken| TypeStyle {
            size:        s.size.into(),
            line_height: s.line_height.into(),
            weight:      s.weight.0,
        };
        Self {
            family:         t.family.to_string(),
            display_family: t.family.to_string(),
            mono_family:    t.mono_family.to_string(),
            hint:           style(t.hint),
            caption:        style(t.caption),
            label:          style(t.label),
            body:           style(t.body),
            subtitle:       style(t.subtitle),
            heading:        style(t.heading),
            mono:           style(t.mono),
            regular:        t.regular.0,
            medium:         t.medium.0,
            semibold:       t.semibold.0,
            bold:           t.bold.0,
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
        MetricScale::default().into()
    }
}

impl From<MetricScale> for Metrics {
    fn from(m: MetricScale) -> Self {
        let mut spacing = SpacingTokens::default();
        spacing.xxs = px(m.spacing.xxs);
        spacing.xs = px(m.spacing.xs);
        spacing.sm = px(m.spacing.sm);
        spacing.md = px(m.spacing.md);
        spacing.lg = px(m.spacing.lg);
        spacing.xl = px(m.spacing.xl);
        spacing.xxl = px(m.spacing.xxl);
        let mut radius = RadiusTokens::default();
        radius.none = px(m.radius.none);
        radius.sm = px(m.radius.sm);
        radius.md = px(m.radius.md);
        radius.lg = px(m.radius.lg);
        radius.xl = px(m.radius.xl);
        radius.full = px(m.radius.full);
        Self {
            density: m.density,
            spacing,
            radius,
            border: px(m.border),
            padding: px(m.padding),
            dialog_padding: px(m.dialog_padding),
            control_height: px(m.control_height),
            control_height_sm: px(m.control_height_sm),
            nav_item_height: px(m.nav_item_height),
            icon_size: px(m.icon_size),
            switch_width: px(m.switch_width),
            switch_height: px(m.switch_height),
            check_size: px(m.check_size),
            toast_width: px(m.toast_width),
        }
    }
}

impl From<Metrics> for MetricScale {
    fn from(m: Metrics) -> Self {
        Self {
            density:           m.density,
            spacing:           Spacing {
                xxs: m.spacing.xxs.into(),
                xs:  m.spacing.xs.into(),
                sm:  m.spacing.sm.into(),
                md:  m.spacing.md.into(),
                lg:  m.spacing.lg.into(),
                xl:  m.spacing.xl.into(),
                xxl: m.spacing.xxl.into(),
            },
            radius:            Radius {
                none: m.radius.none.into(),
                sm:   m.radius.sm.into(),
                md:   m.radius.md.into(),
                lg:   m.radius.lg.into(),
                xl:   m.radius.xl.into(),
                full: m.radius.full.into(),
            },
            border:            m.border.into(),
            padding:           m.padding.into(),
            dialog_padding:    m.dialog_padding.into(),
            control_height:    m.control_height.into(),
            control_height_sm: m.control_height_sm.into(),
            nav_item_height:   m.nav_item_height.into(),
            icon_size:         m.icon_size.into(),
            switch_width:      m.switch_width.into(),
            switch_height:     m.switch_height.into(),
            check_size:        m.check_size.into(),
            toast_width:       m.toast_width.into(),
        }
    }
}

impl Metrics {
    pub fn set_density(&mut self, density: Density) {
        let mut scale = MetricScale::from(*self);
        scale.set_density(density);
        *self = scale.into();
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

impl From<ElevationScale> for Elevation {
    fn from(e: ElevationScale) -> Self {
        Self::from_scale(e, from_color)
    }
}

impl Elevation {
    pub fn new(mode: ThemeMode) -> Self {
        let scale = ElevationScale::with_colors(mode, |hex, alpha| Hsla::from(rgb(hex)).opacity(alpha));
        Self::from_scale(scale, std::convert::identity)
    }

    fn from_scale<C>(e: ElevationScale<C>, color: impl Fn(C) -> Hsla) -> Self {
        Self {
            disabled_opacity: e.disabled_opacity,
            inverse_disabled_opacity: e.inverse_disabled_opacity,
            menu_shadow: color(e.menu_shadow),
            overlay_shadow: e.overlay_shadow.map(|s| BoxShadow {
                color:         color(s.color),
                offset:        crate::gpui::point(px(s.offset.0), px(s.offset.1)),
                blur_radius:   px(s.blur_radius),
                spread_radius: px(s.spread_radius),
                inset:         s.inset,
            }),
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

impl From<&Elevation> for ElevationScale {
    fn from(e: &Elevation) -> Self {
        Self {
            disabled_opacity: e.disabled_opacity,
            inverse_disabled_opacity: e.inverse_disabled_opacity,
            menu_shadow: to_color(e.menu_shadow),
            overlay_shadow: e.overlay_shadow.each_ref().map(|s| Shadow {
                color:         to_color(s.color),
                offset:        (s.offset.x.into(), s.offset.y.into()),
                blur_radius:   s.blur_radius.into(),
                spread_radius: s.spread_radius.into(),
                inset:         s.inset,
            }),
        }
    }
}
