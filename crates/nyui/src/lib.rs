pub use assets::CompositeAssets;
pub use gpui_kit as gpui;
pub use gpui_kit::open_window;
pub use i18n::{UiStrings, set_strings, strings};
pub use init::{UiConfig, init};
pub use overlay::{close_dialog, confirm, has_dialog, open_dialog};

mod adapter;
pub mod assets;
pub mod components;
pub mod i18n;
mod init;
pub mod motion;
pub mod overlay;
pub mod prelude;
pub mod theme;
pub mod tokens;

#[cfg(test)]
mod tests;
