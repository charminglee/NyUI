mod draw;
mod text;

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::{Rc, Weak};
use std::{io, ptr};

use nyui_tokens::{Color, debug_layout_color};
use nyui_win32::dpi::ScreenRect;
use nyui_win32::surface::SurfaceFrame;
use windows::Win32::Foundation::{D2DERR_RECREATE_TARGET, RPC_E_CHANGED_MODE};
use windows::Win32::Graphics::Direct2D::Common::{D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_PIXEL_FORMAT};
use windows::Win32::Graphics::Direct2D::{
    D2D1_FACTORY_TYPE_SINGLE_THREADED,
    D2D1_RENDER_TARGET_PROPERTIES,
    D2D1_RENDER_TARGET_TYPE_SOFTWARE,
    D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE,
    D2D1CreateFactory,
    ID2D1BitmapBrush,
    ID2D1Factory,
    ID2D1RenderTarget,
    ID2D1SolidColorBrush,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory,
    GUID_WICPixelFormat32bppPBGRA,
    IWICBitmap,
    IWICImagingFactory,
    WICBitmapCacheOnLoad,
    WICConvertBitmapSource,
    WICDecodeMetadataCacheOnLoad,
};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED,
    CoCreateInstance,
    CoInitializeEx,
    CoUninitialize,
};
use windows::Win32::UI::Shell::SHCreateMemStream;

use self::text::TextEngine;
use crate::layout::{HitTree, layout};
use crate::ui::{ImageId, Node, Size};

struct Apartment(bool);

impl Drop for Apartment {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize() };
        }
    }
}

struct Factories {
    d2d:        ID2D1Factory,
    text:       TextEngine,
    wic:        IWICImagingFactory,
    // 最后释放 COM，兼容宿主已经初始化的 STA 或 MTA。
    _apartment: Apartment,
}

impl Factories {
    fn shared() -> windows::core::Result<Rc<Self>> {
        thread_local! {
            static LOCAL: RefCell<Weak<Factories>> = const { RefCell::new(Weak::new()) };
        }
        LOCAL.with(|slot| {
            if let Some(f) = slot.borrow().upgrade() {
                return Ok(f);
            }
            unsafe {
                let hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
                if hr != RPC_E_CHANGED_MODE {
                    hr.ok()?;
                }
                let apartment = Apartment(hr.is_ok());
                let f = Rc::new(Self {
                    d2d:        D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?,
                    text:       TextEngine::new()?,
                    wic:        CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?,
                    _apartment: apartment,
                });
                slot.replace(Rc::downgrade(&f));
                Ok(f)
            }
        })
    }
}

struct Target {
    key:    (u32, u32, u32),
    bitmap: IWICBitmap,
    rt:     ID2D1RenderTarget,
    brush:  ID2D1SolidColorBrush,
    images: HashMap<ImageId, ID2D1BitmapBrush>,
}

impl Target {
    fn new(f: &Factories, key: (u32, u32, u32)) -> windows::core::Result<Self> {
        let (w, h, dpi) = key;
        let props = D2D1_RENDER_TARGET_PROPERTIES {
            r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
            pixelFormat: D2D1_PIXEL_FORMAT {
                format:    DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: dpi as f32,
            dpiY: dpi as f32,
            ..Default::default()
        };
        unsafe {
            let bitmap = f
                .wic
                .CreateBitmap(w, h, &GUID_WICPixelFormat32bppPBGRA, WICBitmapCacheOnLoad)?;
            let rt = f.d2d.CreateWicBitmapRenderTarget(&bitmap, &props)?;
            rt.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            let brush = rt.CreateSolidColorBrush(&D2D1_COLOR_F::default(), None)?;
            Ok(Self {
                key,
                bitmap,
                rt,
                brush,
                images: HashMap::new(),
            })
        }
    }
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Interaction {
    pub hovered: Option<usize>,
    pub pressed: Option<usize>,
}

#[derive(Default)]
pub struct Frame {
    pub bgra:          Vec<u8>,
    pub width_px:      i32,
    pub height_px:     i32,
    pub shadow_pad_px: i32,
    pub dpi:           u32,
    pub hits:          HitTree,
    pub revision:      u64,
    handles:           Vec<ScreenRect>,
}

impl Frame {
    pub fn surface_frame(&self) -> SurfaceFrame<'_> {
        SurfaceFrame {
            bgra:          &self.bgra,
            width_px:      self.width_px,
            height_px:     self.height_px,
            shadow_pad_px: self.shadow_pad_px,
            dpi:           self.dpi,
            drag_handles:  &self.handles,
        }
    }
}

pub struct Renderer {
    outline:   Option<Color>,
    target:    Option<Target>,
    images:    HashMap<ImageId, IWICBitmap>,
    frame:     Frame,
    previous:  Option<Node>,
    dirty:     bool,
    available: Size,
    state:     Interaction,
    factories: Rc<Factories>,
}

impl Renderer {
    pub fn new() -> io::Result<Self> {
        Ok(Self {
            outline:   debug_layout_color(),
            target:    None,
            images:    HashMap::new(),
            frame:     Frame::default(),
            previous:  None,
            dirty:     true,
            available: Size::default(),
            state:     Interaction::default(),
            factories: Factories::shared()?,
        })
    }

    pub fn load_image(&mut self, id: ImageId, encoded: &[u8]) -> io::Result<()> {
        if encoded.is_empty() || encoded.len() > u32::MAX as usize {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "图像数据长度无效"));
        }
        let wic = &self.factories.wic;
        let bitmap = unsafe {
            let stream = SHCreateMemStream(Some(encoded)).ok_or_else(|| io::Error::other("无法创建图像流"))?;
            let decoder = wic.CreateDecoderFromStream(&stream, ptr::null(), WICDecodeMetadataCacheOnLoad)?;
            let source = WICConvertBitmapSource(&GUID_WICPixelFormat32bppPBGRA, &decoder.GetFrame(0)?)?;
            wic.CreateBitmapFromSource(&source, WICBitmapCacheOnLoad)?
        };
        self.remove_image(id);
        self.images.insert(id, bitmap);
        Ok(())
    }

    pub fn remove_image(&mut self, id: ImageId) {
        if let Some(target) = &mut self.target {
            target.images.remove(&id);
        }
        self.images.remove(&id);
        self.dirty = true;
    }

    pub fn frame(&self) -> &Frame {
        &self.frame
    }

    pub(crate) fn redraw(&mut self, available: Size, dpi: u32, state: Interaction) -> io::Result<&Frame> {
        let root = self
            .previous
            .take()
            .ok_or_else(|| io::Error::other("没有可重绘的内容"))?;
        let result = self.draw(&root, available, dpi, state);
        self.previous = Some(root);
        result?;
        Ok(&self.frame)
    }

    pub fn render(&mut self, root: &Node, available: Size, dpi: u32, state: Interaction) -> io::Result<&Frame> {
        if !self.dirty
            && self.previous.as_ref() == Some(root)
            && self.available == available
            && self.frame.dpi == dpi
            && self.state == state
        {
            return Ok(&self.frame);
        }
        self.draw(root, available, dpi, state)?;
        self.previous = Some(root.clone());
        Ok(&self.frame)
    }

    fn draw(&mut self, root: &Node, available: Size, dpi: u32, state: Interaction) -> io::Result<()> {
        if dpi == 0 || !available.width.is_finite() || !available.height.is_finite() {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "布局约束或 DPI 无效"));
        }
        let f = &self.factories;
        let layout = layout(root, available, |t, w| Ok(f.text.measure(t, w)?))?;
        let scale = dpi as f32 / 96.;
        let pixels = |dip: f32| (dip * scale).ceil() as u32;
        let pad = pixels(layout.shadow_pad);
        let extent = |dip| pixels(dip).saturating_add(pad.saturating_mul(2));
        let (w, h) = (extent(layout.size.width), extent(layout.size.height));
        let bytes = w
            .checked_mul(h)
            .and_then(|n| n.checked_mul(4))
            .filter(|n| *n > 0 && *n <= i32::MAX as u32)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "离屏位图尺寸无效"))?;
        let key = (w, h, dpi);
        self.dirty = true;
        for attempt in 0..2 {
            if self.target.as_ref().is_none_or(|t| t.key != key) {
                self.target = Some(Target::new(f, key)?);
            }
            let target = self.target.as_mut().unwrap();
            let result = target.draw(f, &self.images, &layout, pad as f32 / scale, state, self.outline);
            if attempt == 0 && result.as_ref().is_err_and(|e| e.code() == D2DERR_RECREATE_TARGET) {
                self.target = None;
                continue;
            }
            result?;
            self.frame.bgra.resize(bytes as usize, 0);
            unsafe {
                target.bitmap.CopyPixels(ptr::null(), w * 4, &mut self.frame.bgra)?;
            }
            break;
        }
        self.frame.width_px = w as i32;
        self.frame.height_px = h as i32;
        self.frame.dpi = dpi;
        self.frame.shadow_pad_px = pad as i32;
        self.frame.hits = layout.hits;
        self.frame.handles.clear();
        self.frame
            .handles
            .extend(self.frame.hits.0.iter().filter(|hit| hit.drag).map(|hit| {
                let r = hit.bounds;
                let px = |v: f32| (v * scale).round() as i32;
                ScreenRect {
                    left:   px(r.x),
                    top:    px(r.y),
                    right:  px(r.x + r.width),
                    bottom: px(r.y + r.height),
                }
            }));
        self.frame.revision = self.frame.revision.wrapping_add(1);
        self.dirty = false;
        self.available = available;
        self.state = state;
        Ok(())
    }
}

#[cfg(test)]
#[path = "../tests/render.rs"]
mod tests;
