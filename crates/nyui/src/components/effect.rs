use std::f32::consts::FRAC_PI_2;
use std::time::Instant;

use crate::gpui::{
    App,
    Bounds,
    ClickEvent,
    Hsla,
    IntoElement,
    Path,
    PathBuilder,
    Pixels,
    Point,
    RenderOnce,
    Styled as _,
    Window,
    canvas,
    fill,
    linear_color_stop,
    linear_gradient,
    point,
    px,
    transparent_black,
};
use crate::motion::{Easing, mix_color};
use crate::theme::ThemeManager;

#[cfg(test)]
#[path = "../tests/components/navigation.rs"]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HighlightPaint {
    Static(Hsla),
    Gradient(Hsla, Hsla),
    Cycle([Hsla; 4]),
}

impl HighlightPaint {
    fn stops(self, phase: f32) -> [Hsla; 2] {
        match self {
            Self::Static(color) => [color; 2],
            Self::Gradient(a, b) => [a, b],
            Self::Cycle(colors) => {
                let scaled = phase.rem_euclid(1.0) * 4.0;
                let i = scaled as usize % 4;
                let t = Easing::EaseInOut.sample(scaled.fract());
                [mix_color(colors[i], colors[(i + 1) % 4], t); 2]
            },
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Ripple {
    /// 窗口逻辑坐标，键盘激活时取控件中心。
    pub origin: Point<Pixels>,
    pub start:  Instant,
}

impl Ripple {
    pub fn from_click(event: &ClickEvent, cx: &App) -> Self {
        let origin = match event {
            ClickEvent::Keyboard(event) => event.bounds.center(),
            _ => event.position(),
        };
        Self {
            origin,
            start: cx.background_executor().now(),
        }
    }
}

#[derive(IntoElement)]
pub struct HighlightEffect {
    paint:        HighlightPaint,
    radius:       Option<Pixels>,
    border_width: Option<Pixels>,
    ripple:       Option<Ripple>,
}

impl HighlightEffect {
    pub fn new(paint: HighlightPaint) -> Self {
        Self {
            paint,
            radius: None,
            border_width: None,
            ripple: None,
        }
    }

    pub fn radius(mut self, radius: Pixels) -> Self {
        self.radius = Some(radius);
        self
    }

    pub fn border_width(mut self, width: Pixels) -> Self {
        self.border_width = Some(width);
        self
    }

    pub fn ripple(mut self, ripple: Option<Ripple>) -> Self {
        self.ripple = ripple;
        self
    }
}

impl RenderOnce for HighlightEffect {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let radius = self.radius.unwrap_or(theme.metrics.radius.md);
        let width = self.border_width.unwrap_or(theme.metrics.border * 2.0);
        canvas(
            |_, _, _| (),
            move |bounds, _, window, cx| {
                if !bounds.intersects(&window.content_mask().bounds) {
                    return;
                }
                let limit = bounds.size.width.min(bounds.size.height) * 0.5;
                if limit <= px(0.0) {
                    return;
                }
                let radius = radius.clamp(px(0.0), limit);
                let width = width.clamp(px(0.0), limit);
                let now = cx.background_executor().now();
                let mut animate = !cx.reduce_motion() && matches!(self.paint, HighlightPaint::Cycle(_));
                let phase = if animate {
                    ThemeManager::cycle_phase(now, theme.motion.cycle, cx)
                } else {
                    0.0
                };
                let [a, b] = self.paint.stops(phase);
                window.paint_quad(fill(bounds, a.opacity(0.12)).corner_radii(radius));

                let spec = &theme.motion.ripple;
                if let Some(ripple) = self.ripple
                    && !cx.reduce_motion()
                    && now.saturating_duration_since(ripple.start) < spec.duration
                {
                    animate = true;
                    let elapsed = now.saturating_duration_since(ripple.start);
                    let progress = spec
                        .easing
                        .sample(elapsed.as_secs_f32() / spec.duration.as_secs_f32())
                        .clamp(0.0, 1.0);
                    let extent = bounds.size.width.as_f32().hypot(bounds.size.height.as_f32());
                    let wave = px(1.0 + extent * progress);
                    let inset = width.max(WAVE_STROKE * 0.5);
                    if let Some((inside, front)) =
                        ripple_paths(bounds.inset(inset), (radius - inset).max(px(0.0)), ripple.origin, wave)
                    {
                        window.paint_path(inside, a.opacity(0.22 * (1.0 - progress)));
                        if let Some(front) = front {
                            window.paint_path(front, a.opacity(0.9 * (1.0 - progress)));
                        }
                    }
                }
                if width > px(0.0) {
                    if a == b {
                        window.paint_quad(
                            fill(bounds, transparent_black())
                                .corner_radii(radius)
                                .border_widths(width)
                                .border_color(a),
                        );
                    } else {
                        let mut path = PathBuilder::stroke(width);
                        let inset = width * 0.5;
                        path.add_polygon(
                            &rounded_outline(bounds.inset(inset), (radius - inset).max(px(0.0))),
                            true,
                        );
                        if let Ok(path) = path.build() {
                            window.paint_path(
                                path,
                                linear_gradient(90.0, linear_color_stop(a, 0.0), linear_color_stop(b, 1.0)),
                            );
                        }
                    }
                }
                if animate && window.is_visible() && window.is_window_active() {
                    window.request_animation_frame();
                }
            },
        )
        .absolute()
        .inset_0()
    }
}

const WAVE_STROKE: Pixels = px(1.5);

fn rounded_outline(bounds: Bounds<Pixels>, r: Pixels) -> Vec<Point<Pixels>> {
    if r <= px(0.0) {
        return vec![
            bounds.origin,
            bounds.top_right(),
            bounds.bottom_right(),
            bounds.bottom_left(),
        ];
    }
    let corners = [
        point(bounds.right() - r, bounds.bottom() - r),
        point(bounds.left() + r, bounds.bottom() - r),
        point(bounds.left() + r, bounds.top() + r),
        point(bounds.right() - r, bounds.top() + r),
    ];
    let mut vertices = Vec::with_capacity(36);
    for (i, center) in corners.into_iter().enumerate() {
        for step in 0..=8 {
            let (sin, cos) = (FRAC_PI_2 * (i as f32 + step as f32 / 8.0)).sin_cos();
            vertices.push(center + point(r * cos, r * sin));
        }
    }
    vertices
}

// 按顺时针保留圆内的矩形边段，用圆弧连接相邻交点。只给圆弧描边，避免在裁切边缘绘出额外亮线。
fn ripple_paths(
    bounds: Bounds<Pixels>,
    corner: Pixels,
    center: Point<Pixels>,
    radius: Pixels,
) -> Option<(Path, Option<Path>)> {
    if bounds.size.width <= px(0.0) || bounds.size.height <= px(0.0) || radius <= px(0.0) {
        return None;
    }
    let outline = rounded_outline(bounds, corner);
    let mut segments = Vec::new();
    let mut a = *outline.last()?;
    for &b in &outline {
        let d = b - a;
        let p = a - center;
        let dot = |u: Point<Pixels>, v: Point<Pixels>| u.x.as_f32() * v.x.as_f32() + u.y.as_f32() * v.y.as_f32();
        let length_sq = dot(d, d);
        let projection = dot(p, d);
        let disc = projection * projection - length_sq * (dot(p, p) - radius.as_f32().powi(2));
        if disc > 0.0 && length_sq > 1e-8 {
            let lo = (-projection - disc.sqrt()) / length_sq;
            let hi = (-projection + disc.sqrt()) / length_sq;
            if lo < 1.0 && hi > 0.0 {
                let start = if lo <= 0.0 { a } else { a + d * lo };
                let end = if hi >= 1.0 { b } else { a + d * hi };
                segments.push((start, end));
            }
        }
        a = b;
    }
    let radii = point(radius, radius);
    let mut inside = PathBuilder::fill();
    let mut front = PathBuilder::stroke(WAVE_STROKE);
    let mut has_arc = false;
    if segments.is_empty() {
        // 无交点时，圆只能完全在内部或完全在外部。
        let inner = bounds.inset(corner);
        let offset = center
            - point(
                center.x.clamp(inner.left(), inner.right()),
                center.y.clamp(inner.top(), inner.bottom()),
            );
        if offset.x.as_f32().hypot(offset.y.as_f32()) > corner.as_f32() {
            return None;
        }
        let dx = point(radius, px(0.0));
        for path in [&mut inside, &mut front] {
            path.move_to(center + dx);
            path.arc_to(radii, px(0.0), false, true, center - dx);
            path.arc_to(radii, px(0.0), false, true, center + dx);
            path.close();
        }
        has_arc = true;
    } else {
        let mut last = segments.last()?.1;
        inside.move_to(last);
        for (start, end) in segments {
            if last != start {
                let (u, v) = (last - center, start - center);
                let large = u.x.as_f32() * v.y.as_f32() < u.y.as_f32() * v.x.as_f32();
                inside.arc_to(radii, px(0.0), large, true, start);
                front.move_to(last);
                front.arc_to(radii, px(0.0), large, true, start);
                has_arc = true;
            }
            inside.line_to(end);
            last = end;
        }
        inside.close();
    }
    Some((inside.build().ok()?, has_arc.then(|| front.build().ok()).flatten()))
}
