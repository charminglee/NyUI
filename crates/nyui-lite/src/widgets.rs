use nyui_tokens::{Color, ThemeTokens};

use crate::ui::{Align, Length, Node, Rect, Text};

pub fn flyout_shell(t: &ThemeTokens) -> Node {
    let m = t.metrics;
    Node::column()
        .background(t.colors.surface)
        .border(m.border, t.colors.border)
        .radius(m.radius.lg)
        .padding(m.padding, m.padding)
        .gap(m.spacing.md)
        .shadows(t.elevation.overlay_shadow)
}

pub fn card(t: &ThemeTokens) -> Node {
    let m = t.metrics;
    Node::column()
        .background(t.colors.canvas)
        .radius(m.radius.md)
        .border(m.border, t.colors.rule)
        .gap(m.spacing.sm)
        .padding(m.spacing.lg, m.spacing.lg)
}

pub fn well(t: &ThemeTokens) -> Node {
    let m = t.metrics;
    Node::container()
        .background(t.colors.surface_muted)
        .radius(m.radius.sm)
        .border(m.border, t.colors.rule)
        .align(Align::Center, Align::Center)
        .padding(m.spacing.xs, m.spacing.xs)
}

pub fn pill(t: &ThemeTokens, text: impl Into<String>) -> Node {
    let m = t.metrics;
    Text::new(t, text)
        .style(t.typography.caption)
        .weight(t.typography.medium)
        .align(Align::Center, Align::Center)
        .node()
        .height(Length::Fixed(t.typography.caption.line_height + m.spacing.sm))
        .padding(m.spacing.md, 0.)
        .background(t.colors.surface_muted)
        .radius(m.radius.full)
        .border(m.border, t.colors.border)
}

pub fn badge(t: &ThemeTokens, text: impl Into<String>, color: Color) -> Node {
    let m = t.metrics;
    Text::new(t, text)
        .style(t.typography.hint)
        .weight(t.typography.semibold)
        .color(color)
        .align(Align::Center, Align::Center)
        .node()
        .padding(m.spacing.sm, m.spacing.xxs)
        .background(color.opacity(0.12))
        .radius(m.radius.sm)
}

pub fn progress_bar(t: &ThemeTokens, ratio: f32, color: Color) -> Node {
    let ratio = if ratio.is_finite() { ratio.clamp(0., 1.) } else { 0. };
    let m = t.metrics;
    let mut track = Node::row()
        .width(Length::Fill(1.))
        .height(Length::Fixed(m.spacing.xs))
        .background(t.colors.control_track)
        .radius(m.radius.full);
    if ratio > 0. {
        track = track.child(
            Node::container()
                .width(Length::Fill(ratio))
                .height(Length::Fill(1.))
                .background(color)
                .radius(m.radius.full),
        );
    }
    if ratio < 1. {
        track = track.child(Node::container().width(Length::Fill(1. - ratio)));
    }
    track
}

pub fn battery_glyph(level: u8, charging: bool, color: Color) -> Node {
    Node::canvas(22., 12., |p| {
        p.stroke_rounded_rect(Rect::new(0.7, 0.7, 17.8, 10.6), 2.6, color, 1.3);
        p.fill_rounded_rect(Rect::new(19.6, 3.8, 1.9, 4.4), 0.8, color);
        if level > 0 {
            p.fill_rounded_rect(
                Rect::new(2.65, 2.85, (level.min(100) as f32 * 0.138).max(1.8), 6.3),
                1.,
                color,
            );
        }
        if charging {
            let ink = if level >= 55 && u32::from(color.r) * 3 + u32::from(color.g) * 6 + u32::from(color.b) > 1200 {
                Color::rgb(0x101216)
            } else {
                Color::rgb(0xFFFFFF)
            };
            p.polygon(
                &[(10.4, 1.7), (7.1, 6.6), (9., 6.6), (8.6, 10.4), (12., 5.3), (10., 5.3)],
                ink,
            );
        }
    })
}

pub fn divider_h(t: &ThemeTokens) -> Node {
    Node::container()
        .width(Length::Fill(1.))
        .height(Length::Fixed(t.metrics.border))
        .background(t.colors.rule)
}

pub fn divider_v(t: &ThemeTokens) -> Node {
    Node::container()
        .width(Length::Fixed(t.metrics.border))
        .height(Length::Fill(1.))
        .background(t.colors.rule)
}
