use crate::{Color, ThemeMode};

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

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypeStyle {
    pub size:        f32,
    pub line_height: f32,
    pub weight:      f32,
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Debug, PartialEq)]
pub struct TypeScale {
    pub family:         String,
    pub display_family: String,
    pub mono_family:    String,
    pub hint:           TypeStyle,
    pub caption:        TypeStyle,
    pub label:          TypeStyle,
    pub body:           TypeStyle,
    pub subtitle:       TypeStyle,
    pub heading:        TypeStyle,
    pub mono:           TypeStyle,
    pub regular:        f32,
    pub medium:         f32,
    pub semibold:       f32,
    pub bold:           f32,
}

impl Default for TypeScale {
    fn default() -> Self {
        let style = |size, line_height, weight| TypeStyle {
            size,
            line_height,
            weight,
        };
        Self {
            family:         "Microsoft YaHei UI".into(),
            display_family: "Microsoft YaHei UI".into(),
            mono_family:    "Consolas".into(),
            hint:           style(11., 16., 400.),
            caption:        style(12., 17., 400.),
            label:          style(13., 19., 500.),
            body:           style(14., 20., 400.),
            subtitle:       style(17., 24., 600.),
            heading:        style(22., 30., 700.),
            mono:           style(13., 21.5, 400.),
            regular:        400.,
            medium:         500.,
            semibold:       600.,
            bold:           700.,
        }
    }
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spacing {
    pub xxs: f32,
    pub xs:  f32,
    pub sm:  f32,
    pub md:  f32,
    pub lg:  f32,
    pub xl:  f32,
    pub xxl: f32,
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Radius {
    pub none: f32,
    pub sm:   f32,
    pub md:   f32,
    pub lg:   f32,
    pub xl:   f32,
    pub full: f32,
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MetricScale {
    pub density:           Density,
    pub spacing:           Spacing,
    pub radius:            Radius,
    pub border:            f32,
    pub padding:           f32,
    pub dialog_padding:    f32,
    pub control_height:    f32,
    pub control_height_sm: f32,
    pub nav_item_height:   f32,
    pub icon_size:         f32,
    pub switch_width:      f32,
    pub switch_height:     f32,
    pub check_size:        f32,
    pub toast_width:       f32,
}

impl Default for MetricScale {
    fn default() -> Self {
        Self {
            density:           Density::Normal,
            spacing:           Spacing {
                xxs: 2.,
                xs:  4.,
                sm:  6.,
                md:  8.,
                lg:  12.,
                xl:  16.,
                xxl: 24.,
            },
            radius:            Radius {
                none: 0.,
                sm:   6.,
                md:   8.,
                lg:   12.,
                xl:   16.,
                full: 9999.,
            },
            border:            1.,
            padding:           14.,
            dialog_padding:    24.,
            control_height:    36.,
            control_height_sm: 28.,
            nav_item_height:   44.,
            icon_size:         16.,
            switch_width:      36.,
            switch_height:     20.,
            check_size:        16.,
            toast_width:       360.,
        }
    }
}

impl MetricScale {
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
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shadow<C=Color> {
    pub color:         C,
    pub offset:        (f32, f32),
    pub blur_radius:   f32,
    pub spread_radius: f32,
    pub inset:         bool,
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ElevationScale<C=Color> {
    pub disabled_opacity: f32,
    pub inverse_disabled_opacity: f32,
    pub menu_shadow: C,
    pub overlay_shadow: [Shadow<C>; 2],
}

impl ElevationScale {
    pub fn new(mode: ThemeMode) -> Self {
        Self::with_colors(mode, Color::rgba)
    }
}

impl<C> ElevationScale<C> {
    pub fn with_colors(mode: ThemeMode, rgba: impl Fn(u32, f32) -> C) -> Self {
        let dark = mode == ThemeMode::Dark;
        let color = |alpha| rgba(if dark { 0 } else { 0x181B20 }, alpha);
        Self {
            disabled_opacity: 0.5,
            inverse_disabled_opacity: 0.45,
            menu_shadow: color(if dark { 0.42 } else { 0.14 }),
            overlay_shadow: [
                Shadow {
                    color:         color(if dark { 0.24 } else { 0.06 }),
                    offset:        (0., 2.),
                    blur_radius:   6.,
                    inset:         false,
                    spread_radius: 0.,
                },
                Shadow {
                    color:         color(if dark { 0.44 } else { 0.14 }),
                    offset:        (0., 14.),
                    blur_radius:   40.,
                    inset:         false,
                    spread_radius: 0.,
                },
            ],
        }
    }
}
