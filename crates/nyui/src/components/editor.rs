use std::collections::BTreeMap;
use std::ops::Range;
use std::rc::{Rc, Weak};

use super::input::InputFrame;
use crate::gpui::base::input::{
    Editor,
    EditorLineNumberRenderer,
    EditorState,
    TextDecoration,
    TextDecorationCollection,
};
use crate::gpui::{
    App,
    AppContext as _,
    Entity,
    FontStyle,
    HighlightStyle,
    Hsla,
    IntoElement,
    ParentElement as _,
    Pixels,
    RenderOnce,
    ShapedLine,
    SharedString,
    Styled as _,
    TextStyle,
    UnderlineStyle,
    Window,
};
use crate::theme::{ResolvedTheme, ThemeManager};

#[cfg(test)]
#[path = "../tests/components/input.rs"]
mod tests;

#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SyntaxKind {
    Comment,
    Keyword,
    Property,
    String,
    Function,
    Number,
    Invalid,
}

impl SyntaxKind {
    fn style(self, theme: &ResolvedTheme) -> HighlightStyle {
        let syntax = theme.syntax;
        let mut style = HighlightStyle::default();
        style.color = Some(match self {
            Self::Comment => {
                style.font_style = Some(FontStyle::Italic);
                syntax.comment
            },
            Self::Keyword => {
                style.font_weight = Some(theme.typography.bold);
                syntax.keyword
            },
            Self::Property => syntax.property,
            Self::String => syntax.string,
            Self::Function => syntax.function,
            Self::Number => syntax.number,
            Self::Invalid => {
                style.underline = Some(UnderlineStyle {
                    thickness: theme.metrics.border,
                    color:     Some(theme.colors.danger),
                    wavy:      true,
                });
                theme.colors.danger
            },
        });
        style
    }
}

pub struct CodeDocument {
    input:   Entity<EditorState>,
    layers:  BTreeMap<SyntaxKind, TextDecorationCollection>,
    pending: Option<BTreeMap<SyntaxKind, Vec<Range<usize>>>>,
    applied: Weak<ResolvedTheme>,
}

impl CodeDocument {
    pub fn new(window: &mut Window, cx: &mut App) -> Self {
        Self {
            input:   cx.new(|cx| EditorState::new(window, cx).soft_wrap(false).line_number(true)),
            layers:  BTreeMap::new(),
            pending: None,
            applied: Weak::new(),
        }
    }

    pub fn input(&self) -> &Entity<EditorState> {
        &self.input
    }

    /// 按当前文本的 UTF-8 字节区间替换全部高亮。后续编辑由底层装饰集合追踪区间。
    pub fn set_highlights(&mut self, spans: impl IntoIterator<Item=(Range<usize>, SyntaxKind)>) {
        let mut pending = BTreeMap::<_, Vec<_>>::new();
        for (range, kind) in spans {
            pending.entry(kind).or_default().push(range);
        }
        self.pending = Some(pending);
    }

    fn sync(&mut self, theme: &Rc<ResolvedTheme>, cx: &mut App) {
        let current = Rc::downgrade(theme);
        let mut pending = self.pending.take();
        if let Some(spans) = &pending {
            for &kind in spans.keys() {
                self.layers.entry(kind).or_insert_with(|| {
                    self.input
                        .update(cx, |state, cx| state.create_decorations_collection(Vec::new(), cx))
                });
            }
        } else if self.applied.ptr_eq(&current) {
            return;
        }
        for (&kind, layer) in &self.layers {
            let ranges = match pending.as_mut() {
                Some(spans) => spans.remove(&kind).unwrap_or_default(),
                None => layer.get_ranges(cx),
            };
            let style = kind.style(theme);
            layer.set(
                ranges
                    .into_iter()
                    .map(|range| TextDecoration::new(range, style))
                    .collect(),
                cx,
            );
        }
        self.applied = current;
    }
}

struct ColoredLineNumbers(Hsla);

impl EditorLineNumberRenderer for ColoredLineNumbers {
    fn measure_line_numbers(&self, digits: usize, style: &TextStyle, window: &Window) -> (Pixels, Pixels) {
        ().measure_line_numbers(digits, style, window)
    }

    fn shape_line_number(
        &self,
        number: usize,
        active: bool,
        style: &TextStyle,
        window: &Window,
        cx: &App,
    ) -> ShapedLine {
        let mut style = style.clone();
        style.color = self.0;
        ().shape_line_number(number, active, &style, window, cx)
    }
}

#[derive(IntoElement)]
pub struct CodeEditor {
    input:    Entity<EditorState>,
    label:    SharedString,
    height:   Pixels,
    disabled: bool,
}

impl CodeEditor {
    pub fn new(document: &mut CodeDocument, label: impl Into<SharedString>, cx: &mut App) -> Self {
        let theme = ThemeManager::current(cx);
        document.sync(&theme, cx);
        Self {
            input:    document.input.clone(),
            label:    label.into(),
            height:   theme.typography.mono.line_height * 10.,
            disabled: false,
        }
    }

    pub fn height(mut self, height: Pixels) -> Self {
        self.height = height;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for CodeEditor {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let numbers = ColoredLineNumbers(ThemeManager::current(cx).syntax.comment);
        InputFrame {
            disabled: self.disabled,
            label: Some(self.label),
            ..Default::default()
        }
        .render(&self.input, window, cx)
        .h(self.height)
        .child(Editor::new(&self.input).with_line_number_renderer(numbers))
    }
}
