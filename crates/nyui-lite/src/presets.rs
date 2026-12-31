use std::io;
use std::time::Duration;

use nyui_win32::dpi::{ScreenRect, taskbar_hwnd, window_rect};
use nyui_win32::surface::{
    DismissPolicy,
    DockEdge,
    MonitorTarget,
    Placement,
    ScreenAlign,
    Side,
    SurfaceEvent,
    SurfaceRole,
    WindowSurface,
};
use nyui_win32::tray::{TrayEvent, TrayHandle};

use crate::layout::Hit;
use crate::render::{Interaction, Renderer};
use crate::ui::{ActionId, ImageId, Node, Point, Size};

#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WidgetEvent {
    Action(ActionId),
    ContextMenu {
        action:   Option<ActionId>,
        position: (i32, i32),
    },
    Moved((i32, i32)),
    Dismissed,
}

struct View {
    surface:  WindowSurface,
    renderer: Renderer,
    state:    Interaction,
    pressed:  Option<ActionId>,
    revision: u64,
}

fn constraints(placement: Placement) -> io::Result<(Size, u32)> {
    let monitor = placement.monitor()?;
    let (w, h) = match placement {
        Placement::DockedEdge { host_rect, .. } => host_rect.size(),
        _ => monitor.work_area.size(),
    };
    let scale = 96. / monitor.dpi as f32;
    Ok((Size::new(w as f32 * scale, h as f32 * scale), monitor.dpi))
}

impl View {
    fn new(role: SurfaceRole) -> io::Result<Self> {
        Ok(Self {
            surface:  WindowSurface::new(role)?,
            renderer: Renderer::new()?,
            state:    Interaction::default(),
            pressed:  None,
            revision: 0,
        })
    }

    fn show(&mut self, root: &Node, placement: Placement, policy: DismissPolicy) -> io::Result<()> {
        let (size, dpi) = constraints(placement)?;
        if !self.surface.is_visible() {
            self.reset();
        }
        let frame = self.renderer.render(root, size, dpi, self.state)?;
        if frame.revision == self.revision {
            self.surface.show(placement, policy)?;
        } else {
            self.surface.present(frame.surface_frame(), placement, policy)?;
            self.revision = frame.revision;
        }
        Ok(())
    }

    fn update(&mut self, root: &Node) -> io::Result<()> {
        let (size, dpi) = constraints(self.surface.placement())?;
        let frame = self.renderer.render(root, size, dpi, self.state)?;
        if frame.revision != self.revision {
            self.surface.update(frame.surface_frame())?;
            self.revision = frame.revision;
        }
        Ok(())
    }

    fn reset(&mut self) {
        self.state = Interaction::default();
        self.pressed = None;
    }

    fn hit(&self, (x, y): (i32, i32)) -> Option<Hit> {
        let frame = self.renderer.frame();
        let scale = 96. / frame.dpi as f32;
        frame.hits.at((x as f32 * scale, y as f32 * scale))
    }

    fn input(&mut self, event: SurfaceEvent) -> Option<WidgetEvent> {
        match event {
            SurfaceEvent::PointerMoved(p) => self.state.hovered = self.hit(p).map(|h| h.index),
            SurfaceEvent::PointerLeft => self.state.hovered = None,
            SurfaceEvent::PrimaryDown(p) => {
                let hit = self.hit(p);
                self.pressed = hit.and_then(|h| h.action);
                self.state.pressed = hit.map(|h| h.index);
            },
            SurfaceEvent::PrimaryUp(p) => {
                let hit = self.hit(p);
                let pressed = self.pressed.take();
                self.state.pressed = None;
                self.state.hovered = hit.map(|h| h.index);
                if let Some(id) = pressed
                    && hit.and_then(|h| h.action) == Some(id)
                {
                    return Some(WidgetEvent::Action(id));
                }
            },
            SurfaceEvent::CaptureLost => {
                self.state.pressed = None;
                self.pressed = None;
            },
            SurfaceEvent::SecondaryUp(p) => {
                let r = self.surface.content_rect();
                return Some(WidgetEvent::ContextMenu {
                    action:   self.hit(p).and_then(|h| h.action),
                    position: (r.left + p.0, r.top + p.1),
                });
            },
            SurfaceEvent::DragMoved { origin } => {
                self.reset();
                return Some(WidgetEvent::Moved(origin));
            },
            SurfaceEvent::Dismissed => {
                self.reset();
                return Some(WidgetEvent::Dismissed);
            },
            _ => {},
        }
        None
    }

    fn poll(&mut self) -> io::Result<Vec<WidgetEvent>> {
        let before = self.state;
        let mut events = Vec::new();
        let mut resized = false;
        for event in self.surface.poll()? {
            if matches!(event, SurfaceEvent::DpiChanged(_) | SurfaceEvent::HostResized(_)) {
                resized = true;
            }
            if let Some(e) = self.input(event) {
                events.push(e);
            }
        }
        if self.surface.is_visible() && (resized || before != self.state) {
            let (size, dpi) = constraints(self.surface.placement())?;
            let frame = self.renderer.redraw(size, dpi, self.state)?;
            self.surface.update(frame.surface_frame())?;
            self.revision = frame.revision;
        }
        Ok(events)
    }
}

macro_rules! preset {
    ($name:ident) => {
        impl $name {
            pub fn load_image(&mut self, id: ImageId, encoded: &[u8]) -> io::Result<()> {
                self.view.renderer.load_image(id, encoded)
            }

            pub fn remove_image(&mut self, id: ImageId) {
                self.view.renderer.remove_image(id);
            }

            pub fn is_visible(&self) -> bool {
                self.view.surface.is_visible()
            }

            pub fn content_rect(&self) -> ScreenRect {
                self.view.surface.content_rect()
            }

            pub fn hide(&mut self) {
                self.view.surface.hide();
                self.view.reset();
            }

            /// 在绑定的 Win32 消息线程分发消息后调用。
            pub fn poll(&mut self) -> io::Result<Vec<WidgetEvent>> {
                self.view.poll()
            }
        }
    };
}

pub struct TrayFlyout {
    view:           View,
    pub preferred:  Side,
    pub grace_ms:   u32,
    pub gap_dip:    f32,
    pub margin_dip: f32,
    menu_open:      bool,
}

preset!(TrayFlyout);

impl TrayFlyout {
    pub fn new() -> io::Result<Self> {
        Ok(Self {
            view:       View::new(SurfaceRole::Popover)?,
            preferred:  Side::Top,
            grace_ms:   240,
            gap_dip:    6.,
            margin_dip: 8.,
            menu_open:  false,
        })
    }

    pub fn show_at(&mut self, root: &Node, rect: ScreenRect) -> io::Result<()> {
        if self.menu_open {
            return Ok(());
        }
        let placement = Placement::AnchorToRect {
            rect,
            preferred: self.preferred,
            gap_dip: self.gap_dip,
            margin_dip: self.margin_dip,
        };
        self.view.show(
            root,
            placement,
            DismissPolicy::HoverBridge {
                anchor:   rect,
                grace_ms: self.grace_ms,
            },
        )
    }

    pub fn update(&mut self, root: &Node) -> io::Result<()> {
        if self.is_visible() {
            self.view.update(root)?;
        }
        Ok(())
    }

    pub fn set_menu_open(&mut self, open: bool) {
        self.menu_open = open;
        if open {
            self.hide();
        }
    }

    /// 处理原生托盘菜单前转发事件，菜单关闭后调用 set_menu_open(false)。
    pub fn on_tray_event(&mut self, event: TrayEvent, tray: &TrayHandle, root: &Node) -> io::Result<()> {
        match event {
            TrayEvent::PointerEntered => {
                // 任务栏重建或溢出区关闭时，图标可能暂时没有屏幕坐标。
                if !self.menu_open
                    && let Ok(rect) = tray.icon_rect()
                {
                    self.show_at(root, rect)?;
                } else {
                    tray.reset_hover();
                }
            },
            TrayEvent::ContextMenu => self.set_menu_open(true),
            TrayEvent::TaskbarCreated | TrayEvent::PrimaryClick => self.hide(),
            _ => {},
        }
        Ok(())
    }
}

pub struct ScreenOsd {
    view:           View,
    pub target:     MonitorTarget,
    pub align:      ScreenAlign,
    pub offset_dip: Point,
    pub fade_ms:    u32,
}

preset!(ScreenOsd);

impl ScreenOsd {
    pub fn new(target: MonitorTarget, align: ScreenAlign, offset_dip: Point) -> io::Result<Self> {
        Ok(Self {
            view: View::new(SurfaceRole::ClickThroughHud)?,
            target,
            align,
            offset_dip,
            fade_ms: 130,
        })
    }

    pub fn flash(&mut self, root: &Node, duration: Duration) -> io::Result<()> {
        let placement = Placement::ScreenAnchor {
            target:     self.target,
            align:      self.align,
            offset_dip: self.offset_dip,
        };
        let duration_ms = duration.as_millis().min(u32::MAX as u128) as u32;
        self.view.show(
            root,
            placement,
            DismissPolicy::AutoHide {
                duration_ms,
                fade_ms: self.fade_ms,
            },
        )
    }
}

pub struct FloatingWidget {
    view:    View,
    initial: (i32, i32),
}

preset!(FloatingWidget);

impl FloatingWidget {
    pub fn new(origin: (i32, i32), topmost: bool, snap_dip: f32) -> io::Result<Self> {
        Ok(Self {
            view:    View::new(SurfaceRole::FloatingWidget { topmost, snap_dip })?,
            initial: origin,
        })
    }

    pub fn present(&mut self, root: &Node) -> io::Result<()> {
        if self.is_visible() {
            return self.view.update(root);
        }
        let placement = if self.view.revision == 0 {
            Placement::Manual {
                x: self.initial.0,
                y: self.initial.1,
            }
        } else {
            self.view.surface.placement()
        };
        self.view.show(root, placement, DismissPolicy::Manual)
    }
}

pub struct DockedBar {
    view:      View,
    placement: Placement,
}

preset!(DockedBar);

impl DockedBar {
    pub fn attach_taskbar(edge: DockEdge, offset_dip: Point) -> io::Result<Self> {
        let hwnd = taskbar_hwnd().ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "未找到任务栏"))?;
        Self::attach(hwnd, edge, offset_dip, false)
    }

    pub fn attach(host_hwnd: isize, edge: DockEdge, offset_dip: Point, embed_child: bool) -> io::Result<Self> {
        let host_rect = window_rect(host_hwnd)?;
        let view = View::new(SurfaceRole::Docked { host_hwnd, embed_child })?;
        Ok(Self {
            view,
            placement: Placement::DockedEdge {
                host_rect,
                edge,
                offset_dip,
            },
        })
    }

    pub fn present(&mut self, root: &Node) -> io::Result<()> {
        if self.is_visible() {
            return self.view.update(root);
        }
        let placement = if self.view.revision == 0 {
            self.placement
        } else {
            self.view.surface.placement()
        };
        self.view.show(root, placement, DismissPolicy::Manual)
    }
}

#[cfg(test)]
#[path = "tests/presets.rs"]
mod tests;
