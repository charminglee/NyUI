use std::sync::Arc;
use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::{
    AnyElement,
    Hsla,
    IntoElement,
    Pixels,
    RenderImage,
    SharedString,
    Styled,
    TimedTransformation,
    Transformation,
    img,
    svg,
};

use crate::tokens::Colors;

pub mod button;
pub mod dialog;
pub mod editor;
pub mod effect;
pub mod inline_notice;
pub mod input;
pub mod layout;
pub mod menu;
pub mod navigation;
pub mod progress;
pub mod scroll_area;
pub mod segmented;
pub mod select;
pub mod slider;
pub mod split;
pub mod toast;
pub mod toggle;

pub use button::{Button, ButtonOverride, ButtonSize, ButtonVariant};
pub use dialog::Dialog;
pub use editor::{CodeDocument, CodeEditor, SyntaxKind};
pub use effect::{HighlightEffect, HighlightPaint, Ripple};
pub use inline_notice::InlineNotice;
pub use input::{FormField, InputEvent, InputState, TextArea, TextInput, TextareaState};
pub use layout::{Card, Divider, EmptyState, Section, SettingRow};
pub use menu::{ContextMenu, popup_menu_separator, popup_menu_surface};
pub use navigation::{NavList, NavigationItem};
pub use progress::{ProgressBar, ProgressTone};
pub use scroll_area::ScrollArea;
pub use segmented::Segmented;
pub use select::{Select, SelectMenu, SelectOption};
pub use slider::{
    NumberSlider,
    NumberSliderEvent,
    NumberSliderState,
    Slider,
    SliderEvent,
    SliderState,
    SliderValue,
    ValueMapping,
};
pub use split::SplitPane;
pub use toast::{Toast, ToastKind};
pub use toggle::{CheckboxState, Toggle, ToggleKind};

#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Surface {
    #[default]
    Panel,
    Inverse,
}

#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StatusTone {
    #[default]
    Info,
    Success,
    Warning,
    Error,
}

impl StatusTone {
    pub fn color(self, colors: &Colors) -> Hsla {
        match self {
            Self::Info => colors.accent,
            Self::Success => colors.success,
            Self::Warning => colors.warning,
            Self::Error => colors.danger,
        }
    }
}

#[derive(Clone, Debug)]
pub enum IconSource {
    Name(IconName),
    Path(SharedString),
    Image(Arc<RenderImage>),
}

impl From<IconName> for IconSource {
    fn from(name: IconName) -> Self {
        Self::Name(name)
    }
}

impl From<&'static str> for IconSource {
    fn from(path: &'static str) -> Self {
        Self::Path(path.into())
    }
}

impl From<SharedString> for IconSource {
    fn from(path: SharedString) -> Self {
        Self::Path(path)
    }
}

impl From<Arc<RenderImage>> for IconSource {
    fn from(image: Arc<RenderImage>) -> Self {
        Self::Image(image)
    }
}

impl IconSource {
    pub fn render(&self, size: Pixels, color: Hsla) -> AnyElement {
        self.render_spinning(size, color, Duration::ZERO)
    }

    pub fn render_spinning(&self, size: Pixels, color: Hsla, period: Duration) -> AnyElement {
        let path = match self {
            Self::Name(name) => name.path(),
            Self::Path(path) => path.clone(),
            Self::Image(image) => return img(image.clone()).flex_shrink_0().size(size).into_any_element(),
        };
        svg()
            .path(path)
            .flex_shrink_0()
            .size(size)
            .text_color(color)
            .with_timed_transformation(TimedTransformation::rotation(period, Transformation::default()))
            .into_any_element()
    }
}
