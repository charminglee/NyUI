use std::cell::RefCell;
use std::collections::HashMap;

use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FACTORY_TYPE_SHARED,
    DWRITE_FONT_AXIS_TAG_WEIGHT,
    DWRITE_FONT_AXIS_VALUE,
    DWRITE_FONT_STRETCH_NORMAL,
    DWRITE_FONT_STYLE_NORMAL,
    DWRITE_FONT_WEIGHT,
    DWRITE_LINE_SPACING_METHOD_UNIFORM,
    DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_PARAGRAPH_ALIGNMENT_FAR,
    DWRITE_PARAGRAPH_ALIGNMENT_NEAR,
    DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING,
    DWRITE_TEXT_ALIGNMENT_TRAILING,
    DWRITE_TEXT_METRICS,
    DWRITE_TRIMMING,
    DWRITE_TRIMMING_GRANULARITY_CHARACTER,
    DWRITE_WORD_WRAPPING_NO_WRAP,
    DWRITE_WORD_WRAPPING_WRAP,
    DWriteCreateFactory,
    IDWriteFactory,
    IDWriteFactory6,
    IDWriteTextFormat,
    IDWriteTextLayout,
};
use windows::core::{HSTRING, Interface, Result, w};

use crate::ui::{Align, Size, Text};

#[derive(Hash, PartialEq, Eq)]
struct FormatKey {
    family:     String,
    weight:     u32,
    size:       u32,
    height:     u32,
    horizontal: Align,
    vertical:   Align,
    wrap:       bool,
}

pub(super) struct TextEngine {
    factory:  IDWriteFactory,
    variable: Option<IDWriteFactory6>,
    formats:  RefCell<HashMap<FormatKey, IDWriteTextFormat>>,
}

impl TextEngine {
    pub fn new() -> Result<Self> {
        let factory: IDWriteFactory = unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)? };
        Ok(Self {
            variable: factory.cast().ok(),
            factory,
            formats: RefCell::default(),
        })
    }

    fn format(&self, t: &Text) -> Result<IDWriteTextFormat> {
        let weight = t.style.weight.clamp(100., 900.);
        let key = FormatKey {
            family:     t.family.clone(),
            weight:     weight.to_bits(),
            size:       t.style.size.to_bits(),
            height:     t.style.line_height.to_bits(),
            horizontal: t.horizontal,
            vertical:   t.vertical,
            wrap:       t.wrap,
        };
        if let Some(format) = self.formats.borrow().get(&key) {
            return Ok(format.clone());
        }
        let name = HSTRING::from(&t.family);
        let axis = DWRITE_FONT_AXIS_VALUE {
            axisTag: DWRITE_FONT_AXIS_TAG_WEIGHT,
            value:   weight,
        };
        unsafe {
            let format: IDWriteTextFormat = if let Some(f) = &self.variable {
                f.CreateTextFormat(&name, None, &[axis], t.style.size, w!("zh-CN"))?
                    .into()
            } else {
                self.factory.CreateTextFormat(
                    &name,
                    None,
                    DWRITE_FONT_WEIGHT(weight.round() as i32),
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    t.style.size,
                    w!("zh-CN"),
                )?
            };
            format.SetTextAlignment(match t.horizontal {
                Align::Start => DWRITE_TEXT_ALIGNMENT_LEADING,
                Align::Center => DWRITE_TEXT_ALIGNMENT_CENTER,
                Align::End => DWRITE_TEXT_ALIGNMENT_TRAILING,
            })?;
            format.SetParagraphAlignment(match t.vertical {
                Align::Start => DWRITE_PARAGRAPH_ALIGNMENT_NEAR,
                Align::Center => DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                Align::End => DWRITE_PARAGRAPH_ALIGNMENT_FAR,
            })?;
            let line = t.style.line_height;
            format.SetLineSpacing(
                DWRITE_LINE_SPACING_METHOD_UNIFORM,
                line,
                (line + t.style.size * 0.68) * 0.5,
            )?;
            if t.wrap {
                format.SetWordWrapping(DWRITE_WORD_WRAPPING_WRAP)?;
            } else {
                format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
                let ellipsis = self.factory.CreateEllipsisTrimmingSign(&format)?;
                format.SetTrimming(
                    &DWRITE_TRIMMING {
                        granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                        ..Default::default()
                    },
                    &ellipsis,
                )?;
            }
            self.formats.borrow_mut().insert(key, format.clone());
            Ok(format)
        }
    }

    pub fn layout(&self, t: &Text, size: Size) -> Result<IDWriteTextLayout> {
        let format = self.format(t)?;
        let units: Vec<u16> = t.content.encode_utf16().collect();
        unsafe {
            self.factory
                .CreateTextLayout(&units, &format, size.width.max(0.01), size.height.max(0.01))
        }
    }

    pub fn measure(&self, t: &Text, width: f32) -> Result<Size> {
        let layout = self.layout(t, Size::new(if t.wrap { width } else { 1e6 }, 1e6))?;
        let mut metrics = DWRITE_TEXT_METRICS::default();
        unsafe {
            layout.GetMetrics(&mut metrics)?;
        }
        Ok(Size::new(
            metrics.widthIncludingTrailingWhitespace.ceil().min(width),
            metrics.height.ceil(),
        ))
    }
}
