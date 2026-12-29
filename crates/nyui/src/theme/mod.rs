use std::collections::BTreeMap;
use std::fmt;
use std::rc::Rc;

use gpui_kit::{Pixels, SharedString, px};

use crate::tokens::{Colors, Elevation, Metrics, MotionTokens, SyntaxColors, Typography};

mod builder;
mod extension;
mod manager;

pub use builder::ThemeBuilder;
pub use extension::{ExtensionMap, ThemeExtension};
pub use manager::ThemeManager;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ThemeId(pub SharedString);

impl<T: Into<SharedString>> From<T> for ThemeId {
    fn from(id: T) -> Self {
        Self(id.into())
    }
}

#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    Light,
    Dark,
}

#[derive(Clone)]
pub struct ThemeDefinition {
    pub id:         ThemeId,
    pub mode:       ThemeMode,
    pub colors:     Colors,
    pub syntax:     SyntaxColors,
    pub typography: Typography,
    pub metrics:    Metrics,
    pub elevation:  Elevation,
    pub motion:     MotionTokens,
    pub extensions: ExtensionMap,
}

pub type ResolvedTheme = ThemeDefinition;

impl ThemeDefinition {
    pub fn extension<T: ThemeExtension>(&self) -> Option<&T> {
        self.extensions.get()
    }

    fn validate(&self) -> Result<(), ThemeError> {
        let invalid = |reason| {
            Err(ThemeError::Invalid {
                id: self.id.clone(),
                reason,
            })
        };
        if self.id.0.trim().is_empty() {
            return invalid("主题标识不能为空");
        }
        let ty = &self.typography;
        if ty.family.trim().is_empty() || ty.mono_family.trim().is_empty() {
            return invalid("字体名称不能为空");
        }
        let m = self.metrics;
        let sizes = [
            m.control_height,
            m.control_height_sm,
            m.nav_item_height,
            m.icon_size,
            m.switch_width,
            m.switch_height,
            m.check_size,
            m.toast_width,
        ];
        let styles = [ty.hint, ty.caption, ty.label, ty.body, ty.subtitle, ty.heading, ty.mono];
        if sizes
            .into_iter()
            .chain(styles.into_iter().flat_map(|s| [s.size, s.line_height]))
            .any(|v| !f32::from(v).is_finite() || v <= px(0.))
        {
            return invalid("尺寸令牌必须为正有限值");
        }
        let s = m.spacing;
        let r = m.radius;
        if [
            s.xxs,
            s.xs,
            s.sm,
            s.md,
            s.lg,
            s.xl,
            s.xxl,
            r.none,
            r.sm,
            r.md,
            r.lg,
            r.xl,
            r.full,
            m.border,
            m.padding,
            m.dialog_padding,
        ]
        .into_iter()
        .any(|v| !f32::from(v).is_finite() || v < px(0.))
        {
            return invalid("间距与圆角令牌不能为负");
        }
        if m.switch_width < m.switch_height || m.switch_height <= m.border * 4. {
            return invalid("开关尺寸比例无效");
        }
        let e = &self.elevation;
        if [e.disabled_opacity, e.inverse_disabled_opacity]
            .into_iter()
            .any(|v| !(0.0..=1.0).contains(&v))
        {
            return invalid("不透明度超出 0..=1 范围");
        }
        for shadow in &e.overlay_shadow {
            let pixels: [Pixels; 4] = [
                shadow.offset.x,
                shadow.offset.y,
                shadow.blur_radius,
                shadow.spread_radius,
            ];
            if shadow.blur_radius < px(0.) || pixels.into_iter().any(|v| !f32::from(v).is_finite()) {
                return invalid("阴影参数无效");
            }
        }
        if self.motion.sweep.is_zero() || self.motion.spin.is_zero() || self.motion.cycle.is_zero() {
            return invalid("周期动效时长必须大于零");
        }
        Ok(())
    }
}

#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ThemeError {
    Duplicate(ThemeId),
    Unknown(ThemeId),
    Invalid { id: ThemeId, reason: &'static str },
}

impl fmt::Display for ThemeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Duplicate(id) => write!(f, "主题「{}」已注册", id.0),
            Self::Unknown(id) => write!(f, "未注册主题「{}」", id.0),
            Self::Invalid { id, reason } => write!(f, "主题「{}」无效，{reason}", id.0),
        }
    }
}

impl std::error::Error for ThemeError {}

#[derive(Clone, Default)]
pub struct ThemeRegistry {
    themes: BTreeMap<ThemeId, Rc<ResolvedTheme>>,
}

impl ThemeRegistry {
    pub fn register(&mut self, theme: ThemeDefinition) -> Result<(), ThemeError> {
        theme.validate()?;
        if self.themes.contains_key(&theme.id) {
            return Err(ThemeError::Duplicate(theme.id));
        }
        self.themes.insert(theme.id.clone(), Rc::new(theme));
        Ok(())
    }

    pub fn get(&self, id: &ThemeId) -> Result<Rc<ResolvedTheme>, ThemeError> {
        self.themes
            .get(id)
            .cloned()
            .ok_or_else(|| ThemeError::Unknown(id.clone()))
    }

    pub fn ids(&self) -> impl ExactSizeIterator<Item=&ThemeId> {
        self.themes.keys()
    }
}
