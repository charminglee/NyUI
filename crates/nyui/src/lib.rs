pub use assets::CompositeAssets;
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
mod debug_layout;
pub mod gpui {
    pub use gpui_kit as raw;
    pub use gpui_kit::*;

    pub use crate::debug_layout::{ParentElement, deferred};

    pub mod prelude {
        pub use gpui_kit::prelude::*;

        pub use super::ParentElement;
    }
}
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
