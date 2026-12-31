use std::io;

use crate::dpi::{MonitorMetrics, ScreenRect, cursor_position, monitor_at_point};

#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
    Top,
    Bottom,
}
pub use Side as DockEdge;

#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MonitorTarget {
    Primary,
    Cursor,
    Point(i32, i32),
}

#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScreenAlign {
    TopLeft,
    Top,
    TopRight,
    Left,
    Center,
    Right,
    BottomLeft,
    Bottom,
    BottomRight,
}

#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Placement {
    AnchorToRect {
        rect:       ScreenRect,
        preferred:  Side,
        gap_dip:    f32,
        margin_dip: f32,
    },
    ScreenAnchor {
        target:     MonitorTarget,
        align:      ScreenAlign,
        offset_dip: (f32, f32),
    },
    NearCursor {
        offset_dip: (f32, f32),
        margin_dip: f32,
    },
    DockedEdge {
        host_rect:  ScreenRect,
        edge:       DockEdge,
        offset_dip: (f32, f32),
    },
    Manual {
        x: i32,
        y: i32,
    },
}

impl Placement {
    pub fn monitor(self) -> io::Result<MonitorMetrics> {
        let (x, y) = match self {
            Self::AnchorToRect { rect, .. } | Self::DockedEdge { host_rect: rect, .. } => rect.center(),
            Self::NearCursor { .. }
            | Self::ScreenAnchor {
                target: MonitorTarget::Cursor,
                ..
            } => cursor_position()?,
            Self::ScreenAnchor {
                target: MonitorTarget::Point(x, y),
                ..
            }
            | Self::Manual { x, y } => (x, y),
            Self::ScreenAnchor {
                target: MonitorTarget::Primary,
                ..
            } => (0, 0),
        };
        Ok(monitor_at_point(x, y))
    }

    /// 所有放置策略都按内容区定位，不含阴影。
    pub fn resolve(self, m: MonitorMetrics, (w, h): (i32, i32), cursor: (i32, i32)) -> (i32, i32) {
        let offset = |(x, y): (f32, f32)| (m.px(x), m.px(y));
        let work = m.work_area;
        match self {
            Self::Manual { x, y } => (x, y),
            Self::NearCursor { offset_dip, margin_dip } => {
                let (dx, dy) = offset(offset_dip);
                fit((cursor.0 + dx, cursor.1 + dy), (w, h), work, [m.px(margin_dip); 4])
            },
            Self::ScreenAnchor { align, offset_dip, .. } => {
                use ScreenAlign::*;
                let (dx, dy) = offset(offset_dip);
                let (cx, cy) = work.center();
                let x = match align {
                    TopLeft | Left | BottomLeft => work.left,
                    TopRight | Right | BottomRight => work.right - w,
                    _ => cx - w / 2,
                };
                let y = match align {
                    TopLeft | Top | TopRight => work.top,
                    BottomLeft | Bottom | BottomRight => work.bottom - h,
                    _ => cy - h / 2,
                };
                fit((x + dx, y + dy), (w, h), work, [0; 4])
            },
            Self::DockedEdge {
                host_rect: r,
                edge,
                offset_dip,
            } => {
                let (dx, dy) = offset(offset_dip);
                let (cx, cy) = r.center();
                let (x, y) = match edge {
                    Side::Left => (r.left, cy - h / 2),
                    Side::Right => (r.right - w, cy - h / 2),
                    Side::Top => (cx - w / 2, r.top),
                    Side::Bottom => (cx - w / 2, r.bottom - h),
                };
                fit((x + dx, y + dy), (w, h), r, [0; 4])
            },
            Self::AnchorToRect {
                rect: r,
                preferred,
                gap_dip,
                margin_dip,
            } => {
                let (cx, cy) = r.center();
                let gap = m.px(gap_dip).max(0);
                let margin = m.px(margin_dip).max(0);
                // 靠锚点的一边允许贴近工作区，另外三边仍保留安全边距。
                let near = margin.min(gap);
                let (above, below) = (r.top - gap - h, r.bottom + gap);
                let (left, right) = (r.left - gap - w, r.right + gap);
                let (p, margins) = match preferred {
                    Side::Top | Side::Bottom => {
                        let top = above >= work.top + margin;
                        let bottom = below + h <= work.bottom - margin;
                        if (preferred == Side::Top && top) || !bottom {
                            ((cx - w / 2, above), [margin, margin, margin, near])
                        } else {
                            ((cx - w / 2, below), [margin, near, margin, margin])
                        }
                    },
                    Side::Left | Side::Right => {
                        let before = left >= work.left + margin;
                        let after = right + w <= work.right - margin;
                        if (preferred == Side::Left && before) || !after {
                            ((left, cy - h / 2), [margin, margin, near, margin])
                        } else {
                            ((right, cy - h / 2), [near, margin, margin, margin])
                        }
                    },
                };
                fit(p, (w, h), work, margins)
            },
        }
    }
}

fn fit((x, y): (i32, i32), (w, h): (i32, i32), r: ScreenRect, [left, top, right, bottom]: [i32; 4]) -> (i32, i32) {
    let (rw, rh) = r.size();
    let clamp = |pos: i32, start: i32, space: i32, before: i32, after: i32| {
        let space = space.max(0);
        pos.clamp(
            start + before.clamp(0, space / 2),
            start + space - after.clamp(0, space / 2),
        )
    };
    (
        clamp(x, r.left, rw - w, left, right),
        clamp(y, r.top, rh - h, top, bottom),
    )
}

pub(super) fn snap(origin: (i32, i32), size: (i32, i32), m: MonitorMetrics, dip: f32) -> (i32, i32) {
    let r = m.work_area;
    let (x, y) = fit(origin, size, r, [0; 4]);
    let d = m.px(dip);
    let edge = |p: i32, a: i32, b: i32| {
        if p - a <= d {
            a
        } else if b - p <= d {
            b.max(a)
        } else {
            p
        }
    };
    (edge(x, r.left, r.right - size.0), edge(y, r.top, r.bottom - size.1))
}

pub(super) fn bridged(anchor: ScreenRect, content: ScreenRect, p: (i32, i32)) -> bool {
    if anchor.contains(p) || content.contains(p) {
        return true;
    }
    let (x, y) = p;
    // 仅连接相对的两条边，避免两侧的大块空白延迟关闭。
    let between = |a: i32, b: i32, v: i32, l1: i32, r1: i32, l2: i32, r2: i32, u: i32| {
        if v < a || v >= b {
            return false;
        }
        let t = (v - a) as f32 / (b - a) as f32;
        let interp = |a: i32, b: i32| a as f32 + (b - a) as f32 * t;
        (interp(l1, l2) - 3. ..=interp(r1, r2) + 3.).contains(&(u as f32))
    };
    [(anchor, content), (content, anchor)].into_iter().any(|(a, b)| {
        between(a.bottom, b.top, y, a.left, a.right, b.left, b.right, x)
            || between(a.right, b.left, x, a.top, a.bottom, b.top, b.bottom, y)
    })
}
