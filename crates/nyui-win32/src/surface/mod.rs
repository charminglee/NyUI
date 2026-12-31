mod placement;
mod window;

use std::io;
use std::time::{Duration, Instant};

pub use placement::{DockEdge, MonitorTarget, Placement, ScreenAlign, Side};
use window::{Dib, Input, Window};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON};
use windows::Win32::UI::WindowsAndMessaging::{GWL_EXSTYLE, GetWindowLongW, IsWindowVisible, WS_EX_TOPMOST};

use crate::dpi::{MonitorMetrics, ScreenRect, cursor_position, monitor_at_point, taskbar_hwnd, window_rect};

#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SurfaceRole {
    Popover,
    ClickThroughHud,
    FloatingWidget { topmost: bool, snap_dip: f32 },
    Docked { host_hwnd: isize, embed_child: bool },
}

#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DismissPolicy {
    Manual,
    HoverBridge { anchor: ScreenRect, grace_ms: u32 },
    AutoHide { duration_ms: u32, fade_ms: u32 },
    ClickOutside,
}

#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfaceEvent {
    PointerMoved((i32, i32)),
    PointerLeft,
    PrimaryDown((i32, i32)),
    PrimaryUp((i32, i32)),
    SecondaryUp((i32, i32)),
    CaptureLost,
    DragMoved { origin: (i32, i32) },
    DpiChanged(u32),
    HostResized(ScreenRect),
    Dismissed,
}

/// 预乘 BGRA，自顶向下连续排列。宽高和对称阴影留白均为物理像素。
pub struct SurfaceFrame<'a> {
    pub bgra:          &'a [u8],
    pub width_px:      i32,
    pub height_px:     i32,
    pub shadow_pad_px: i32,
    pub dpi:           u32,
    pub drag_handles:  &'a [ScreenRect],
}

pub struct WindowSurface {
    role:            SurfaceRole,
    window:          Window,
    dib:             Option<Dib>,
    pad:             i32,
    dpi:             u32,
    origin:          (i32, i32),
    placement:       Placement,
    policy:          DismissPolicy,
    shown:           Option<Instant>,
    left:            Option<Instant>,
    alpha:           u8,
    cursor_anchor:   (i32, i32),
    drag_offset_dip: Option<(f32, f32)>,
    handles:         Vec<ScreenRect>,
    button_down:     bool,
    taskbar:         bool,
    host_state:      Option<(ScreenRect, bool)>,
    last_check:      Instant,
}

fn button_down() -> bool {
    unsafe { GetAsyncKeyState(VK_LBUTTON.0 as i32) < 0 || GetAsyncKeyState(VK_RBUTTON.0 as i32) < 0 }
}

fn opacity(elapsed: u128, duration: u32, fade: u32) -> u8 {
    let remaining = (duration as u128).saturating_sub(elapsed);
    let fade = fade.min(duration / 2) as u128;
    (255 * elapsed.min(remaining).min(fade))
        .checked_div(fade)
        .unwrap_or(255) as u8
}

impl WindowSurface {
    pub fn new(role: SurfaceRole) -> io::Result<Self> {
        let taskbar = matches!(role, SurfaceRole::Docked { host_hwnd, .. } if taskbar_hwnd() == Some(host_hwnd));
        Ok(Self {
            role,
            window: Window::new(role)?,
            dib: None,
            pad: 0,
            dpi: 96,
            origin: (0, 0),
            placement: Placement::Manual { x: 0, y: 0 },
            policy: DismissPolicy::Manual,
            shown: None,
            left: None,
            alpha: 255,
            cursor_anchor: (0, 0),
            drag_offset_dip: None,
            handles: Vec::new(),
            button_down: false,
            taskbar,
            host_state: None,
            last_check: Instant::now(),
        })
    }

    pub fn is_visible(&self) -> bool {
        self.shown.is_some()
    }

    pub fn placement(&self) -> Placement {
        self.placement
    }

    pub fn content_rect(&self) -> ScreenRect {
        let size = self
            .dib
            .as_ref()
            .map_or((0, 0), |d| (d.size.0 - self.pad * 2, d.size.1 - self.pad * 2));
        ScreenRect::from_origin(self.origin, size)
    }

    pub fn present(&mut self, frame: SurfaceFrame<'_>, placement: Placement, policy: DismissPolicy) -> io::Result<()> {
        self.store(frame)?;
        self.show(placement, policy)
    }

    pub fn update(&mut self, frame: SurfaceFrame<'_>) -> io::Result<()> {
        self.store(frame)?;
        if self.is_visible() && self.window.alive() {
            self.reposition()?;
        }
        Ok(())
    }

    fn store(&mut self, frame: SurfaceFrame<'_>) -> io::Result<()> {
        let size = (frame.width_px, frame.height_px);
        let pad = frame.shadow_pad_px;
        if pad < 0
            || size.0.min(size.1) <= pad.saturating_mul(2)
            || frame.dpi == 0
            || (size.0 as usize)
                .checked_mul(size.1 as usize)
                .and_then(|n| n.checked_mul(4))
                != Some(frame.bgra.len())
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "窗口帧尺寸、留白或像素数量无效",
            ));
        }
        if self.dib.as_ref().is_none_or(|d| d.size != size) {
            self.dib = Some(Dib::new(size)?);
        }
        if let Some(dib) = &mut self.dib {
            dib.write(&frame);
        }
        self.pad = pad;
        self.dpi = frame.dpi;
        self.handles.clear();
        self.handles.extend_from_slice(frame.drag_handles);
        Ok(())
    }

    /// 重复显示复用当前帧，重置倒计时且保持已显示内容可见。
    pub fn show(&mut self, placement: Placement, policy: DismissPolicy) -> io::Result<()> {
        if self.dib.is_none() {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "请先提供窗口帧"));
        }
        let was_visible = self.is_visible();
        if matches!(placement, Placement::NearCursor { .. }) {
            self.cursor_anchor = cursor_position()?;
        }
        self.placement = placement;
        self.policy = policy;
        self.left = None;
        self.button_down = button_down();
        self.alpha = if !was_visible && matches!(policy, DismissPolicy::AutoHide { fade_ms: 1.., .. }) {
            0
        } else {
            255
        };
        if let SurfaceRole::Docked { host_hwnd, embed_child } = self.role {
            self.host_state = None;
            self.sync_host(host_hwnd, embed_child)?;
        } else {
            self.reposition()?;
            self.window.show(self.tick_ms())?;
        }
        self.shown = Some(Instant::now());
        Ok(())
    }

    fn tick_ms(&self) -> u32 {
        match self.policy {
            DismissPolicy::AutoHide { .. } | DismissPolicy::ClickOutside => 16,
            DismissPolicy::HoverBridge { .. } => 50,
            DismissPolicy::Manual if matches!(self.role, SurfaceRole::Docked { .. }) => 200,
            _ => 0,
        }
    }

    pub fn hide(&mut self) {
        self.shown = None;
        self.drag_offset_dip = None;
        self.window.hide();
    }

    fn monitor(&self) -> io::Result<MonitorMetrics> {
        if matches!(self.placement, Placement::NearCursor { .. }) {
            let (x, y) = self.cursor_anchor;
            Ok(monitor_at_point(x, y))
        } else {
            self.placement.monitor()
        }
    }

    fn reposition(&mut self) -> io::Result<()> {
        self.origin = self
            .placement
            .resolve(self.monitor()?, self.content_rect().size(), self.cursor_anchor);
        self.upload()
    }

    fn upload(&self) -> io::Result<()> {
        let dib = self
            .dib
            .as_ref()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "请先提供窗口帧"))?;
        self.window.upload(dib, self.origin, self.pad, self.alpha)
    }

    fn sync_host(&mut self, host: isize, embed_child: bool) -> io::Result<()> {
        let current = if self.taskbar { taskbar_hwnd() } else { Some(host) };
        let Some(hwnd) = current.filter(|h| unsafe { IsWindowVisible(HWND(*h as _)) }.as_bool()) else {
            self.host_state = None;
            self.window.hide();
            return Ok(());
        };
        let rect = window_rect(hwnd)?;
        let topmost = unsafe { GetWindowLongW(HWND(hwnd as _), GWL_EXSTYLE) } as u32 & WS_EX_TOPMOST.0 != 0;
        if hwnd != host || !self.window.alive() {
            let role = SurfaceRole::Docked {
                host_hwnd: hwnd,
                embed_child,
            };
            self.window = Window::new(role)?;
            self.role = role;
            self.host_state = None;
        }
        if self.host_state != Some((rect, topmost)) {
            if let Placement::DockedEdge { host_rect, .. } = &mut self.placement {
                *host_rect = rect;
            }
            self.reposition()?;
            self.window.show(self.tick_ms())?;
            self.host_state = Some((rect, topmost));
        }
        Ok(())
    }

    fn drag_origin(
        &self,
        (x, y): (i32, i32),
        offset: (f32, f32),
        monitor: MonitorMetrics,
        snap_dip: f32,
    ) -> (i32, i32) {
        // 目标屏幕的新帧尚未绘制，手柄偏移和吸附边界都按目标 DPI 计算。
        let (w, h) = self.content_rect().size();
        let scale = |px: i32| monitor.px(px as f32 * 96. / self.dpi as f32);
        let origin = (x - monitor.px(offset.0), y - monitor.px(offset.1));
        placement::snap(origin, (scale(w), scale(h)), monitor, snap_dip)
    }

    fn should_close(&mut self, shown: Instant) -> io::Result<bool> {
        match self.policy {
            DismissPolicy::Manual => {},
            DismissPolicy::HoverBridge { anchor, grace_ms } => {
                if placement::bridged(anchor, self.content_rect(), cursor_position()?) {
                    self.left = None;
                } else if self.left.get_or_insert_with(Instant::now).elapsed().as_millis() >= grace_ms as u128 {
                    return Ok(true);
                }
            },
            DismissPolicy::ClickOutside => {
                let down = button_down();
                let clicked = down && !self.button_down;
                self.button_down = down;
                if clicked && !self.content_rect().contains(cursor_position()?) {
                    return Ok(true);
                }
            },
            DismissPolicy::AutoHide { duration_ms, fade_ms } => {
                let elapsed = shown.elapsed().as_millis();
                if elapsed >= duration_ms as u128 {
                    return Ok(true);
                }
                let mut next = opacity(elapsed, duration_ms, fade_ms);
                if elapsed < (duration_ms / 2) as u128 {
                    next = next.max(self.alpha);
                }
                if self.alpha != next {
                    self.alpha = next;
                    self.upload()?;
                }
            },
        }
        Ok(false)
    }

    /// 在创建线程分发完 Win32 消息后调用。跟踪宿主时也应定期唤醒，处理宿主销毁后的重建。
    pub fn poll(&mut self) -> io::Result<Vec<SurfaceEvent>> {
        let mut events = Vec::new();
        let Some(shown) = self.shown else {
            return Ok(events);
        };
        let mut display_changed = false;
        for input in self.window.inputs() {
            let event = match input {
                Input::Down(p) => {
                    if matches!(self.role, SurfaceRole::FloatingWidget { .. })
                        && self.handles.iter().any(|r| r.contains(p))
                    {
                        let dip = 96. / self.dpi as f32;
                        self.drag_offset_dip = Some((p.0 as f32 * dip, p.1 as f32 * dip));
                    }
                    SurfaceEvent::PrimaryDown(p)
                },
                Input::Move(p) => {
                    if let (Some(offset), SurfaceRole::FloatingWidget { snap_dip, .. }) =
                        (self.drag_offset_dip, self.role)
                    {
                        let (x, y) = cursor_position()?;
                        let monitor = monitor_at_point(x, y);
                        let origin = self.drag_origin((x, y), offset, monitor, snap_dip);
                        if self.origin == origin {
                            continue;
                        }
                        self.origin = origin;
                        self.placement = Placement::Manual {
                            x: origin.0,
                            y: origin.1,
                        };
                        self.upload()?;
                        SurfaceEvent::DragMoved { origin }
                    } else {
                        SurfaceEvent::PointerMoved(p)
                    }
                },
                Input::Leave => SurfaceEvent::PointerLeft,
                Input::Up(p) => {
                    self.drag_offset_dip = None;
                    SurfaceEvent::PrimaryUp(p)
                },
                Input::Right(p) => SurfaceEvent::SecondaryUp(p),
                Input::Cancel => {
                    self.drag_offset_dip = None;
                    SurfaceEvent::CaptureLost
                },
                Input::DisplayChanged => {
                    display_changed = true;
                    continue;
                },
                Input::Close => {
                    self.hide();
                    events.push(SurfaceEvent::Dismissed);
                    return Ok(events);
                },
            };
            events.push(event);
        }
        if self.should_close(shown)? {
            self.hide();
            events.push(SurfaceEvent::Dismissed);
        } else if display_changed
            || self.last_check.elapsed() >= Duration::from_millis(100)
            || self.drag_offset_dip.is_some()
        {
            self.last_check = Instant::now();
            if let SurfaceRole::Docked { host_hwnd, embed_child } = self.role {
                let previous = self.host_state;
                self.sync_host(host_hwnd, embed_child)?;
                if let Some((rect, _)) = self.host_state
                    && previous.is_none_or(|(old, _)| old.size() != rect.size())
                {
                    events.push(SurfaceEvent::HostResized(rect));
                }
            }
            let dpi = self.monitor()?.dpi;
            if dpi != self.dpi {
                events.push(SurfaceEvent::DpiChanged(dpi));
            } else if display_changed
                && matches!(
                    self.placement,
                    Placement::ScreenAnchor { .. } | Placement::AnchorToRect { .. } | Placement::NearCursor { .. }
                )
            {
                self.reposition()?;
            }
        }
        Ok(events)
    }
}

#[cfg(test)]
#[path = "../tests/surface.rs"]
mod tests;
