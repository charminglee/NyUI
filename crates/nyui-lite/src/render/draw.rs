use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

use nyui_tokens::{Color, Shadow};
use windows::Win32::Foundation::E_INVALIDARG;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D_RECT_F,
    D2D_SIZE_F,
    D2D1_COLOR_F,
    D2D1_FIGURE_BEGIN_FILLED,
    D2D1_FIGURE_BEGIN_HOLLOW,
    D2D1_FIGURE_END_CLOSED,
    D2D1_FIGURE_END_OPEN,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_ANTIALIAS_MODE_ALIASED,
    D2D1_ARC_SEGMENT,
    D2D1_ARC_SIZE_LARGE,
    D2D1_ARC_SIZE_SMALL,
    D2D1_DRAW_TEXT_OPTIONS_CLIP,
    D2D1_ELLIPSE,
    D2D1_ROUNDED_RECT,
    D2D1_SWEEP_DIRECTION_CLOCKWISE,
    D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE,
    ID2D1SolidColorBrush,
};
use windows::Win32::Graphics::Imaging::IWICBitmap;
use windows::core::{Error, Result};
use windows_numerics::{Matrix3x2, Vector2};

use super::{Factories, Interaction, Target};
use crate::layout::{Layer, Layout};
use crate::ui::{ImageFit, ImageId, Kind, Point, Rect, Shape, Size, Style, Text};

fn rect(r: Rect) -> D2D_RECT_F {
    D2D_RECT_F {
        left:   r.x,
        top:    r.y,
        right:  r.x + r.width,
        bottom: r.y + r.height,
    }
}

fn point((x, y): Point) -> Vector2 {
    Vector2 { X: x, Y: y }
}

fn rounded_rect(bounds: Rect, radius: f32) -> D2D1_ROUNDED_RECT {
    let r = radius.max(0.).min(bounds.width.min(bounds.height) * 0.5);
    D2D1_ROUNDED_RECT {
        rect:    rect(bounds),
        radiusX: r,
        radiusY: r,
    }
}

impl Target {
    fn brush(&self, color: Color) -> &ID2D1SolidColorBrush {
        let [r, g, b, a] = color.to_rgba_f32();
        unsafe {
            self.brush.SetColor(&D2D1_COLOR_F { r, g, b, a });
        }
        &self.brush
    }

    fn rounded(&self, bounds: Rect, radius: f32, color: Color, stroke: Option<f32>) {
        let shape = rounded_rect(bounds, radius);
        unsafe {
            if let Some(width) = stroke {
                self.rt.DrawRoundedRectangle(&shape, self.brush(color), width, None);
            } else {
                self.rt.FillRoundedRectangle(&shape, self.brush(color));
            }
        }
    }

    fn shadow(&self, bounds: Rect, radius: f32, shadow: Shadow) {
        let base = bounds.offset(shadow.offset);
        if shadow.inset {
            let width = shadow.spread_radius.max(0.) + shadow.blur_radius.max(1.) * 0.5;
            self.rounded(base.inset(width * 0.5), radius, shadow.color, Some(width));
            return;
        }
        // 同心轮廓由外向内衰减，避免软件目标依赖设备上下文特效。
        let blur = shadow.blur_radius.max(0.);
        let steps = (blur.ceil() as u32).clamp(1, 16);
        let mut alpha = 0.;
        for step in (0..steps).rev() {
            let t = step as f32 / steps as f32;
            let spread = shadow.spread_radius + blur * t;
            let wanted = shadow.color.a as f32 / 255. * (1. - t) * (1. - t);
            let opacity = (wanted - alpha) / (1. - alpha).max(f32::EPSILON);
            let a = (opacity * 255.).round() as u8;
            if a != 0 {
                self.rounded(base.inset(-spread), radius + spread, Color { a, ..shadow.color }, None);
                alpha += a as f32 / 255. * (1. - alpha);
            }
        }
    }

    fn text(&self, f: &Factories, t: &Text, bounds: Rect) -> Result<()> {
        let layout = f.text.layout(t, Size::new(bounds.width, bounds.height))?;
        unsafe {
            self.rt.DrawTextLayout(
                point((bounds.x, bounds.y)),
                &layout,
                self.brush(t.color),
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
            );
        }
        Ok(())
    }

    fn image(
        &mut self,
        images: &HashMap<ImageId, IWICBitmap>,
        id: ImageId,
        b: Rect,
        fit: ImageFit,
        opacity: f32,
        radius: f32,
    ) -> Result<()> {
        unsafe {
            if let std::collections::hash_map::Entry::Vacant(e) = self.images.entry(id) {
                let bitmap = images
                    .get(&id)
                    .ok_or_else(|| Error::new(E_INVALIDARG, "图像尚未加载"))?;
                let image = self.rt.CreateBitmapFromWicBitmap(bitmap, None)?;
                e.insert(self.rt.CreateBitmapBrush(&image, None, None)?);
            }
            let brush = &self.images[&id];
            let size = brush.GetBitmap()?.GetSize();
            if !size.width.is_finite() || !size.height.is_finite() || size.width <= 0. || size.height <= 0. {
                return Err(Error::new(E_INVALIDARG, "图像尺寸无效"));
            }
            let (x, y) = (b.width / size.width, b.height / size.height);
            let scale = match fit {
                ImageFit::Contain => x.min(y),
                ImageFit::Cover => x.max(y),
            };
            let (w, h) = (scale * size.width, scale * size.height);
            let dest = Rect::new(b.x + (b.width - w) * 0.5, b.y + (b.height - h) * 0.5, w, h);
            brush.SetOpacity(opacity);
            brush.SetTransform(&Matrix3x2 {
                M11: scale,
                M22: scale,
                M31: dest.x,
                M32: dest.y,
                ..Default::default()
            });
            let area = match fit {
                ImageFit::Cover => b,
                ImageFit::Contain => dest,
            };
            self.rt.FillRoundedRectangle(&rounded_rect(area, radius), brush);
        }
        Ok(())
    }

    fn shape(&self, f: &Factories, origin: Point, shape: &Shape) -> Result<()> {
        let pos = |(x, y): Point| point((origin.0 + x, origin.1 + y));
        unsafe {
            match *shape {
                Shape::Rounded(r, radius, color, stroke) => self.rounded(r.offset(origin), radius, color, stroke),
                Shape::Text(r, ref t) => self.text(f, t, r.offset(origin))?,
                Shape::Circle(c, r, color) => {
                    self.rt.FillEllipse(
                        &D2D1_ELLIPSE {
                            point:   pos(c),
                            radiusX: r,
                            radiusY: r,
                        },
                        self.brush(color),
                    );
                },
                Shape::Path(ref points, color, stroke) if points.len() >= 2 => {
                    if let Some(width) = stroke
                        && points.len() == 2
                    {
                        self.rt
                            .DrawLine(pos(points[0]), pos(points[1]), self.brush(color), width, None);
                        return Ok(());
                    }
                    let path = f.d2d.CreatePathGeometry()?;
                    let sink = path.Open()?;
                    sink.BeginFigure(
                        pos(points[0]),
                        if stroke.is_some() {
                            D2D1_FIGURE_BEGIN_HOLLOW
                        } else {
                            D2D1_FIGURE_BEGIN_FILLED
                        },
                    );
                    for &p in &points[1..] {
                        sink.AddLine(pos(p));
                    }
                    sink.EndFigure(
                        if stroke.is_some() {
                            D2D1_FIGURE_END_OPEN
                        } else {
                            D2D1_FIGURE_END_CLOSED
                        },
                    );
                    sink.Close()?;
                    if let Some(width) = stroke {
                        self.rt.DrawGeometry(&path, self.brush(color), width, None);
                    } else {
                        self.rt.FillGeometry(&path, self.brush(color), None);
                    }
                },
                Shape::Path(..) => {},
                Shape::Arc {
                    center,
                    radius,
                    start,
                    sweep,
                    color,
                    width,
                } => {
                    if sweep.abs() >= TAU {
                        self.rt.DrawEllipse(
                            &D2D1_ELLIPSE {
                                point:   pos(center),
                                radiusX: radius,
                                radiusY: radius,
                            },
                            self.brush(color),
                            width,
                            None,
                        );
                        return Ok(());
                    }
                    let at = |a: f32| pos((center.0 + a.cos() * radius, center.1 + a.sin() * radius));
                    let path = f.d2d.CreatePathGeometry()?;
                    let sink = path.Open()?;
                    sink.BeginFigure(at(start), D2D1_FIGURE_BEGIN_HOLLOW);
                    sink.AddArc(&D2D1_ARC_SEGMENT {
                        point:          at(start + sweep),
                        size:           D2D_SIZE_F {
                            width:  radius,
                            height: radius,
                        },
                        rotationAngle:  0.,
                        sweepDirection: if sweep > 0. {
                            D2D1_SWEEP_DIRECTION_CLOCKWISE
                        } else {
                            D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE
                        },
                        arcSize:        if sweep.abs() > PI {
                            D2D1_ARC_SIZE_LARGE
                        } else {
                            D2D1_ARC_SIZE_SMALL
                        },
                    });
                    sink.EndFigure(D2D1_FIGURE_END_OPEN);
                    sink.Close()?;
                    self.rt.DrawGeometry(&path, self.brush(color), width, None);
                },
            }
        }
        Ok(())
    }

    fn layer(
        &mut self,
        f: &Factories,
        images: &HashMap<ImageId, IWICBitmap>,
        layer: &Layer<'_>,
        b: Rect,
        style: Style,
    ) -> Result<()> {
        let n = layer.node;
        let radius = style.radius.unwrap_or_default();
        if let Some(color) = style.background {
            self.rounded(b, radius, color, None);
        }
        if let Kind::Image(id, fit, opacity) = n.kind {
            self.image(images, id, b, fit, opacity, radius)?;
        }
        for &s in n.shadows.iter().filter(|s| s.inset) {
            self.shadow(b, radius, s);
        }
        if let Some((width, color)) = style.border {
            self.rounded(b.inset(width / 2.), radius - width / 2., color, Some(width));
        }
        match &n.kind {
            Kind::Text(t) => self.text(
                f,
                t,
                Rect::new(
                    b.x + n.padding.0,
                    b.y + n.padding.1,
                    b.width - n.padding.0 * 2.,
                    b.height - n.padding.1 * 2.,
                ),
            )?,
            Kind::Canvas(painter) => {
                unsafe {
                    self.rt.PushAxisAlignedClip(&rect(b), D2D1_ANTIALIAS_MODE_ALIASED);
                }
                let result = painter.0.iter().try_for_each(|shape| self.shape(f, (b.x, b.y), shape));
                unsafe {
                    self.rt.PopAxisAlignedClip();
                }
                result?;
            },
            _ => {},
        }
        Ok(())
    }

    pub(super) fn draw(
        &mut self,
        f: &Factories,
        images: &HashMap<ImageId, IWICBitmap>,
        layout: &Layout<'_>,
        pad: f32,
        state: Interaction,
        outline: Option<Color>,
    ) -> Result<()> {
        unsafe {
            self.rt.BeginDraw();
            self.rt.Clear(Some(&D2D1_COLOR_F::default()));
            let result = layout.layers.iter().try_for_each(|layer| {
                let n = layer.node;
                let mut style = n.style;
                for (active, s) in [(state.hovered, n.hover), (state.pressed, n.pressed)] {
                    if active == Some(layer.index) {
                        style.background = s.background.or(style.background);
                        style.border = s.border.or(style.border);
                        style.radius = s.radius.or(style.radius);
                    }
                }
                let b = layer.bounds.offset((pad, pad));
                let clip = layer.clip.offset((pad, pad));
                // 外阴影可超出父容器，内容和命中区域仍按布局裁剪。
                for &shadow in n.shadows.iter().filter(|s| !s.inset) {
                    self.shadow(b.intersection(clip), style.radius.unwrap_or_default(), shadow);
                }
                self.rt.PushAxisAlignedClip(&rect(clip), D2D1_ANTIALIAS_MODE_ALIASED);
                let result = self.layer(f, images, layer, b, style);
                self.rt.PopAxisAlignedClip();
                result
            });
            if let Some(color) = outline {
                let width = 96. / self.key.2 as f32;
                let brush = self.brush(color);
                for layer in &layout.layers {
                    let clip = layer.clip.offset((pad, pad));
                    let bounds = layer.bounds.offset((pad, pad)).inset(width * 0.5);
                    self.rt.PushAxisAlignedClip(&rect(clip), D2D1_ANTIALIAS_MODE_ALIASED);
                    self.rt.DrawRectangle(&rect(bounds), brush, width, None);
                    self.rt.PopAxisAlignedClip();
                }
            }
            self.rt.EndDraw(None, None)?;
            result
        }
    }
}
