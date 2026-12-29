use gpui_kit::App;
use gpui_kit::base::{Theme, ThemeAppearance};

use crate::theme::{ResolvedTheme, ThemeMode};

pub(crate) fn sync(theme: &ResolvedTheme, update_layout: bool, cx: &mut App) {
    let base = Theme::global_mut(cx);
    let t = &mut base.tokens;
    if update_layout {
        base.appearance = match theme.mode {
            ThemeMode::Light => ThemeAppearance::Light,
            ThemeMode::Dark => ThemeAppearance::Dark,
        };
        t.radius = theme.metrics.radius;
        t.spacing = theme.metrics.spacing;
        let ty = &theme.typography;
        t.typography.sans = ty.family.clone();
        t.typography.mono = ty.mono_family.clone();
        t.typography.xs = ty.caption;
        t.typography.sm = ty.label;
        t.typography.md = ty.body;
        t.typography.lg = ty.subtitle;
        t.typography.xl = ty.heading;
        t.typography.mono_md = ty.mono;
    }
    let c = theme.colors;
    t.colors.background = c.canvas;
    t.colors.surface = c.surface;
    t.colors.foreground = c.text;
    t.colors.surface_foreground = c.text;
    t.colors.primary = c.accent;
    t.colors.primary_foreground = c.on_accent;
    t.colors.secondary = c.control_track;
    t.colors.secondary_foreground = c.text;
    t.colors.muted = c.surface_muted;
    t.colors.muted_foreground = c.text_muted;
    t.colors.accent = c.highlight;
    t.colors.accent_foreground = c.on_highlight;
    t.colors.destructive = c.danger;
    t.colors.destructive_foreground = c.on_danger;
    t.colors.border = c.border;
    t.colors.input = c.input_border;
    t.colors.ring = c.focus;
    t.colors.selection = c.selection;
    let shadows = &theme.elevation.overlay_shadow;
    shadows[..1].clone_into(&mut t.shadow.sm);
    shadows[1..].clone_into(&mut t.shadow.md);
    shadows.as_slice().clone_into(&mut t.shadow.lg);
    base.resizable.handle = Some(c.rule);
    base.resizable.active_handle = Some(c.accent);
    let styles = base
        .scrollbar
        .styles()
        .clone()
        .thumb(|s| s.bg(c.text_muted.opacity(0.45)))
        .thumb_hover(|s| s.bg(c.text_muted.opacity(0.72)))
        .thumb_active(|s| s.bg(c.text_muted));
    base.scrollbar = base.scrollbar.clone().with_styles(styles);
}
