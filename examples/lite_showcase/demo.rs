use std::io;
use std::time::Duration;

use nyui_lite::presets::{DockedBar, FloatingWidget, ScreenOsd, TrayFlyout, WidgetEvent};
use nyui_lite::tokens::ThemeTokens;
use nyui_lite::ui::{ActionId, Align, FontRole, Length, Node, Style, Text};
use nyui_lite::widgets::{badge, battery_glyph, card, divider_h, flyout_shell, pill, progress_bar, well};
use nyui_lite::win32::dpi::{ScreenRect, primary_monitor};
use nyui_lite::win32::surface::{DockEdge, MonitorTarget, ScreenAlign};
use nyui_lite::win32::tray::{TrayConfig, TrayEvent, TrayHandle};

const FLASH: ActionId = ActionId(1);
const EXIT: ActionId = ActionId(2);

fn button(t: &ThemeTokens, label: &str, id: ActionId) -> Node {
    pill(t, label)
        .on_click(id)
        .hover(Style {
            background: Some(t.colors.surface_hover),
            border: Some((t.metrics.border, t.colors.accent)),
            ..Default::default()
        })
        .pressed(Style {
            background: Some(t.colors.surface_pressed),
            ..Default::default()
        })
}

pub fn flyout(t: &ThemeTokens, level: u8) -> Node {
    let c = t.colors;
    let m = t.metrics;
    let title = Node::row()
        .align(Align::Start, Align::Center)
        .gap(m.spacing.md)
        .child(well(t).size(40., 36.).child(battery_glyph(level, true, c.success)))
        .child(
            Text::new(t, "无线耳机")
                .style(t.typography.label)
                .node()
                .width(Length::Fill(1.)),
        )
        .child(
            Text::new(t, format!("{level}%"))
                .font(t, FontRole::Mono)
                .style(t.typography.subtitle)
                .color(c.success)
                .node(),
        );
    let tags = Node::wrap()
        .gap(m.spacing.sm)
        .child(pill(t, "立体声"))
        .child(pill(t, "48 kHz"))
        .child(pill(t, "降噪模式").width(Length::FillLine { min_width: 84. }));
    flyout_shell(t).width(Length::Fixed(318.)).child(
        card(t)
            .width(Length::Fill(1.))
            .child(title)
            .child(progress_bar(t, level as f32 / 100., c.success))
            .child(tags)
            .on_click(FLASH)
            .hover(Style {
                border: Some((m.border, c.accent)),
                ..Default::default()
            }),
    )
}

fn widget(t: &ThemeTokens) -> Node {
    let m = t.metrics;
    let title = Node::row()
        .align(Align::Start, Align::Center)
        .gap(m.spacing.md)
        .drag_handle(true)
        .child(
            Text::new(t, "NyUI Lite")
                .font(t, FontRole::Display)
                .style(t.typography.subtitle)
                .node()
                .width(Length::Fill(1.)),
        )
        .child(badge(t, "拖动标题", t.colors.on_highlight));
    let graph = Node::canvas(208., 42., |p| {
        let samples = [
            32., 28., 30., 16., 17., 7., 14., 24., 17., 23., 15., 10., 22., 26., 19., 13., 8., 10.,
        ];
        let points: Vec<_> = samples
            .iter()
            .enumerate()
            .map(|(i, &y)| (2. + i as f32 * 12., y))
            .collect();
        p.polyline(&points, t.colors.accent, 2.);
        p.circle(*points.last().unwrap(), 3., t.colors.accent);
    });
    flyout_shell(t)
        .width(Length::Fixed(248.))
        .align(Align::Start, Align::Center)
        .child(title)
        .child(divider_h(t))
        .child(graph)
        .child(
            Node::row()
                .gap(m.spacing.md)
                .child(button(t, "显示音量", FLASH).width(Length::Fill(1.)))
                .child(button(t, "结束演示", EXIT)),
        )
}

pub fn start(t: ThemeTokens) -> io::Result<impl FnMut() -> io::Result<bool>> {
    let monitor = primary_monitor();
    let area = monitor.work_area;
    let (tray, events) = TrayHandle::create(TrayConfig::new("NyUI.Lite.Showcase", ""))?;
    let mut popup = TrayFlyout::new()?;
    let mut osd = ScreenOsd::new(MonitorTarget::Primary, ScreenAlign::Top, (0., 64.))?;
    let mut floating = FloatingWidget::new((area.left + monitor.px(64.), area.top + monitor.px(120.)), true, 12.)?;
    let mut bar = DockedBar::attach_taskbar(DockEdge::Left, (84., 0.))?;
    let mut level = 72;
    let mut panel = flyout(&t, level);
    let display = |t: &ThemeTokens, level: u8| {
        flyout_shell(t)
            .width(Length::Fixed(228.))
            .child(
                Text::new(t, format!("音量    {level}%"))
                    .style(t.typography.subtitle)
                    .node(),
            )
            .child(progress_bar(t, level as f32 / 100., t.colors.accent))
    };
    let readout = |t: &ThemeTokens, level: u8| {
        Text::new(t, format!("VOL  {level:>3}%"))
            .font(t, FontRole::Mono)
            .style(t.typography.mono)
            .weight(t.typography.semibold)
            .color(t.colors.on_inverse)
            .node()
            .padding(t.metrics.spacing.md, t.metrics.spacing.xxs)
            .background(t.colors.inverse_surface)
            .radius(t.metrics.radius.sm)
            .on_click(FLASH)
    };
    floating.present(&widget(&t))?;
    bar.present(&readout(&t, level))?;
    osd.flash(&display(&t, level), Duration::from_millis(1800))?;
    let fallback = ScreenRect::from_origin(
        (area.right - monitor.px(100.), area.bottom),
        (monitor.px(24.), monitor.px(24.)),
    );
    popup.grace_ms = 1800;
    popup.show_at(&panel, tray.icon_rect().unwrap_or(fallback))?;
    popup.grace_ms = 240;
    Ok(move || {
        let mut flash = false;
        while let Ok(event) = events.try_recv() {
            popup.on_tray_event(event, &tray, &panel)?;
            match event {
                TrayEvent::PrimaryClick => flash = true,
                TrayEvent::ContextMenu => return Ok(false),
                _ => {},
            }
        }
        for event in floating.poll()?.into_iter().chain(popup.poll()?).chain(bar.poll()?) {
            match event {
                WidgetEvent::Action(EXIT) => return Ok(false),
                WidgetEvent::Action(FLASH) | WidgetEvent::ContextMenu { .. } => flash = true,
                _ => {},
            }
        }
        osd.poll()?;
        if flash {
            level = if level >= 96 { 24 } else { level + 8 };
            panel = flyout(&t, level);
            popup.update(&panel)?;
            bar.present(&readout(&t, level))?;
            osd.flash(&display(&t, level), Duration::from_millis(1400))?;
        }
        Ok(floating.is_visible())
    })
}
