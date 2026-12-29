use gpui_kit::base::{ReduceMotionPreference, Root, set_reduce_motion_preference};
use gpui_kit::{App, Global};

use crate::i18n::UiStrings;
use crate::overlay::NyOverlayPlugin;
use crate::theme::{ThemeBuilder, ThemeDefinition, ThemeError, ThemeId, ThemeManager, ThemeRegistry};

struct Initialized;
impl Global for Initialized {}

pub struct UiConfig {
    pub registry:       ThemeRegistry,
    pub initial_theme:  ThemeId,
    pub reduce_motion:  ReduceMotionPreference,
    pub strings:        UiStrings,
    registration_error: Option<ThemeError>,
}

impl Default for UiConfig {
    fn default() -> Self {
        let mut registry = ThemeRegistry::default();
        registry
            .register(ThemeBuilder::light("light").build())
            .expect("内置亮色主题无效");
        registry
            .register(ThemeBuilder::dark("dark").build())
            .expect("内置深色主题无效");
        Self::new(registry, "light")
    }
}

impl UiConfig {
    pub fn new(registry: ThemeRegistry, initial: impl Into<ThemeId>) -> Self {
        Self {
            registry,
            initial_theme: initial.into(),
            reduce_motion: ReduceMotionPreference::System,
            strings: UiStrings::default(),
            registration_error: None,
        }
    }

    pub fn with_theme(theme: ThemeDefinition) -> Self {
        let mut config = Self::new(ThemeRegistry::default(), theme.id.clone());
        config.registration_error = config.registry.register(theme).err();
        config
    }
}

pub fn init(config: UiConfig, cx: &mut App) -> Result<(), ThemeError> {
    if cx.has_global::<Initialized>() {
        return Ok(());
    }
    if let Some(error) = config.registration_error {
        return Err(error);
    }
    config.registry.get(&config.initial_theme)?;
    gpui_kit::init(cx);
    set_reduce_motion_preference(config.reduce_motion, cx);
    ThemeManager::install(config.registry, config.initial_theme, cx)?;
    cx.set_global(config.strings);
    Root::register_plugin(cx, NyOverlayPlugin::new);
    cx.set_global(Initialized);
    Ok(())
}
