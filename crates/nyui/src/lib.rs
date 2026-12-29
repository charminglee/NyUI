pub use assets::CompositeAssets;
pub use gpui_kit as gpui;
pub use gpui_kit::open_window;
pub use i18n::{UiStrings, set_strings, strings};
pub use init::{UiConfig, init};
pub use overlay::{
    close_dialog,
    confirm,
    dismiss_toast,
    guard_layers,
    has_dialog,
    has_toast,
    open_dialog,
    push_dialog,
    show_toast,
};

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
#[cfg(all(windows, feature = "windows-shell"))]
pub mod windows_shell;

#[cfg(test)]
mod tests;
