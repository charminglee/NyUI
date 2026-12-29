use std::borrow::Borrow;
use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::components::{Button, IconSource, popup_menu_separator, popup_menu_surface};
use crate::gpui::assets::IconName;
use crate::gpui::base::actions::{Cancel, Confirm, SelectDown, SelectUp};
use crate::gpui::base::{self, Popover};
use crate::gpui::prelude::FluentBuilder as _;
use crate::gpui::{
    AccessibleAction,
    Anchor,
    AnyElement,
    App,
    Axis,
    Bounds,
    Context,
    ElementId,
    FocusHandle,
    Global,
    InteractiveElement as _,
    IntoElement,
    MouseButton,
    ParentElement as _,
    Pixels,
    RenderOnce,
    Role,
    ScrollHandle,
    SharedString,
    StatefulInteractiveElement as _,
    Styled as _,
    TestSupportExt as _,
    WeakEntity,
    Window,
    WindowId,
    anchored,
    canvas,
    deferred,
    div,
    point,
    px,
};
use crate::i18n::strings;
use crate::motion::{PresencePhase, PresenceSample, presence_pair};
use crate::theme::ThemeManager;

type Change<T> = Box<dyn Fn(&T, &mut Window, &mut App)>;

enum Selection<T> {
    Single(T, Change<T>),
    Multiple(Vec<T>, Change<[T]>),
}

impl<T: PartialEq> Selection<T> {
    fn contains(&self, value: &T) -> bool {
        match self {
            Self::Single(current, _) => current == value,
            Self::Multiple(current, _) => current.contains(value),
        }
    }
}

pub struct SelectOption<T> {
    id:    ElementId,
    label: SharedString,
    value: Option<T>,
    icon:  Option<IconSource>,
}

pub struct SelectMenu<T> {
    id:             ElementId,
    title:          Option<SharedString>,
    min_width:      Pixels,
    max_height:     Option<Pixels>,
    radio:          bool,
    clearable:      bool,
    close_on_clear: bool,
    selection:      Selection<T>,
    options:        Vec<SelectOption<T>>,
}

impl<T> SelectMenu<T> {
    pub fn single(
        id: impl Into<ElementId>,
        selected: T,
        on_change: impl Fn(&T, &mut Window, &mut App)+'static,
    ) -> Self {
        Self::new(id.into(), Selection::Single(selected, Box::new(on_change)))
    }

    pub fn multiple(
        id: impl Into<ElementId>,
        selected: Vec<T>,
        on_change: impl Fn(&[T], &mut Window, &mut App)+'static,
    ) -> Self {
        Self::new(id.into(), Selection::Multiple(selected, Box::new(on_change)))
    }

    fn new(id: ElementId, selection: Selection<T>) -> Self {
        Self {
            id,
            title: None,
            min_width: px(144.),
            max_height: None,
            radio: false,
            clearable: false,
            close_on_clear: false,
            selection,
            options: Vec::new(),
        }
    }

    pub fn title(mut self, label: impl Into<SharedString>) -> Self {
        self.title = Some(label.into());
        self
    }

    pub fn min_width(mut self, width: Pixels) -> Self {
        self.min_width = width;
        self
    }

    pub fn max_height(mut self, height: Pixels) -> Self {
        self.max_height = Some(height);
        self
    }

    /// 用圆点标识单选菜单的当前项。
    pub fn radio(mut self) -> Self {
        self.radio = true;
        self
    }

    /// 多选菜单提供清空入口。单选允许空值时，可用 Option<T> 添加空值选项。
    pub fn clearable(mut self) -> Self {
        self.clearable = true;
        self
    }

    pub fn close_on_clear(mut self, close: bool) -> Self {
        self.close_on_clear = close;
        self
    }

    pub fn option(mut self, id: impl Into<ElementId>, label: impl Into<SharedString>, value: T) -> Self {
        self.options.push(SelectOption {
            id:    id.into(),
            label: label.into(),
            icon:  None,
            value: Some(value),
        });
        self
    }

    pub fn option_with_icon(
        mut self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: T,
        icon: impl Into<IconSource>,
    ) -> Self {
        self.options.push(SelectOption {
            id:    id.into(),
            label: label.into(),
            icon:  Some(icon.into()),
            value: Some(value),
        });
        self
    }
}

type Trigger = Box<dyn FnOnce(Button, bool, &mut Window, &mut App) -> AnyElement>;

#[derive(IntoElement)]
pub struct Select<T: Clone+PartialEq+'static> {
    button:  Button,
    name:    SharedString,
    anchor:  Anchor,
    focus:   Option<FocusHandle>,
    trigger: Option<Trigger>,
    menu:    Option<SelectMenu<T>>,
}

impl<T: Clone+PartialEq+'static> Select<T> {
    pub fn new(button: Button, a11y_name: impl Into<SharedString>) -> Self {
        Self {
            button,
            name: a11y_name.into(),
            anchor: Anchor::TopLeft,
            focus: None,
            trigger: None,
            menu: None,
        }
    }

    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }

    pub fn focus_handle(mut self, handle: impl Borrow<FocusHandle>) -> Self {
        self.focus = Some(handle.borrow().clone());
        self
    }

    pub fn trigger_with<E: IntoElement>(
        mut self,
        build: impl FnOnce(Button, bool, &mut Window, &mut App) -> E+'static,
    ) -> Self {
        self.trigger = Some(Box::new(move |button, open, window, cx| {
            build(button, open, window, cx).into_any_element()
        }));
        self
    }

    pub fn menu(mut self, menu: SelectMenu<T>) -> Self {
        self.menu = Some(menu);
        self
    }
}

struct SelectState {
    open:           bool,
    trigger:        FocusHandle,
    list:           FocusHandle,
    trigger_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    bounds:         Rc<Cell<Option<Bounds<Pixels>>>>,
}

#[derive(Default)]
struct MountedSelects(HashMap<WindowId, WeakEntity<SelectState>>);

impl Global for MountedSelects {}

/// 包括退场中的菜单，便于宿主在整个遮挡期间避让原生子窗口。
pub fn has_mounted_select(window_id: WindowId, cx: &App) -> bool {
    cx.try_global::<MountedSelects>()
        .and_then(|menus| menus.0.get(&window_id))
        .and_then(WeakEntity::upgrade)
        .is_some()
}

pub fn dismiss_select(window: &mut Window, cx: &mut App) -> bool {
    let Some(state) = cx
        .try_global::<MountedSelects>()
        .and_then(|menus| menus.0.get(&window.window_handle().window_id()))
        .and_then(WeakEntity::upgrade)
    else {
        return false;
    };
    state.update(cx, |state, cx| state.set_open(false, window, cx))
}

impl SelectState {
    fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.open == open {
            return false;
        }
        self.open = open;
        if open {
            let state = cx.weak_entity();
            let menus = &mut cx.default_global::<MountedSelects>().0;
            menus.retain(|_, item| item.upgrade().is_some());
            menus.insert(window.window_handle().window_id(), state);
        }
        window.refresh();
        true
    }
}

impl<T: Clone+PartialEq+'static> RenderOnce for Select<T> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.button.id().clone();
        let state = window.use_keyed_state((id.clone(), "select"), cx, |_, cx| SelectState {
            open:           false,
            trigger:        cx.focus_handle(),
            list:           cx.focus_handle(),
            trigger_bounds: Rc::default(),
            bounds:         Rc::default(),
        });
        let disabled = self.button.is_disabled() || self.menu.is_none();
        if disabled && state.read(cx).open {
            state.update(cx, |state, _| state.open = false);
        }
        let open = state.read(cx).open;
        let focus = self.focus.unwrap_or_else(|| state.read(cx).trigger.clone());
        let list = state.read(cx).list.clone();
        let theme = ThemeManager::current(cx);
        let presence = presence_pair((id.clone(), "open"), open, theme.motion.popover.clone(), window, cx);
        let window_id = window.window_handle().window_id();
        if (disabled || !presence.should_render())
            && cx
                .try_global::<MountedSelects>()
                .and_then(|menus| menus.0.get(&window_id))
                == Some(&state.downgrade())
        {
            cx.global_mut::<MountedSelects>().0.remove(&window_id);
            window.defer(cx, |window, _| window.refresh());
        }
        let button = self.button.into_trigger();
        let trigger = match self.trigger {
            Some(build) => build(button, open, window, cx),
            None => button
                .toggled(open)
                .child(
                    div()
                        .debug_selector(|| format!("{id}-arrow"))
                        .size(theme.metrics.icon_size)
                        .flex_shrink_0()
                        .child(
                            IconSource::from(
                                if open {
                                    IconName::ChevronUp
                                } else {
                                    IconName::ChevronDown
                                },
                            )
                            .render(theme.metrics.icon_size, theme.colors.text_muted),
                        ),
                )
                .into_any_element(),
        };
        let select = base::Select::new((id.clone(), "combobox"))
            .accessibility_label(self.name.clone())
            .disabled(disabled)
            .focus_handle(&focus)
            .open(open)
            .child(trigger);
        let Some(mut menu) = self.menu.filter(|_| !disabled) else {
            return select.into_any_element();
        };
        let value = menu
            .options
            .iter()
            .filter(|row| row.value.as_ref().is_some_and(|v| menu.selection.contains(v)))
            .map(|row| row.label.as_ref())
            .collect::<Vec<&str>>()
            .join("、");
        let keyboard = state.clone();
        let select = select
            .accessibility_value(value)
            .on_open_change(move |open, window, cx| {
                keyboard.update(cx, |s, cx| s.set_open(open, window, cx));
            });
        let viewport = window.viewport_size();
        let trigger_bounds = state.read(cx).trigger_bounds.clone();
        let mut anchor = self.anchor;
        let m = &theme.metrics;
        let row_height = (m.control_height - m.spacing.xxs * 2.).max(m.control_height_sm);
        if let Some(bounds) = trigger_bounds.get()
            && !matches!(anchor, Anchor::LeftCenter | Anchor::RightCenter)
        {
            let above = bounds.top();
            let below = viewport.height - bounds.bottom();
            let title = if menu.title.is_some() {
                theme.typography.label.line_height + m.spacing.xl
            } else {
                px(0.)
            };
            let reserved = m.spacing.md + m.spacing.xs + (m.spacing.xs + m.border) * 2. + title;
            let max_height = (above.max(below) - reserved).max(px(0.));
            let available = menu.max_height.unwrap_or(max_height).min(max_height);
            menu.max_height = Some(available);
            let clear = if menu.clearable {
                row_height + m.spacing.md + m.border
            } else {
                px(0.)
            };
            let desired = (row_height * menu.options.len() as f32 + clear).min(available) + reserved;
            let prefer_down = matches!(anchor, Anchor::TopLeft | Anchor::TopCenter | Anchor::TopRight);
            if (prefer_down && below < desired && above > below) || (!prefer_down && above < desired && below > above) {
                anchor = anchor.other_side_along(Axis::Vertical);
            }
        }
        let align = trigger_bounds.get().map_or_else(Default::default, |bounds| {
            let corner = bounds.corner(anchor.other_side_along(Axis::Vertical));
            corner.map(|value| value.round() - value)
        });
        let trigger = div()
            .on_mouse_down(MouseButton::Left, move |_, window, cx| focus.focus(window, cx))
            .child(select)
            .child(
                canvas(
                    move |bounds, window, cx| {
                        if open && trigger_bounds.get() != Some(bounds) {
                            window.defer(cx, |window, _| window.refresh());
                        }
                        trigger_bounds.set(Some(bounds));
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            )
            .when(presence.should_render(), |el| {
                let shield = div()
                    .w(viewport.width)
                    .h(viewport.height)
                    .occlude()
                    .capture_any_mouse_down(|_, window, cx| {
                        window.prevent_default();
                        cx.stop_propagation();
                        dismiss_select(window, cx);
                    })
                    .capture_any_mouse_up(|_, window, cx| {
                        window.prevent_default();
                        cx.stop_propagation();
                    })
                    .on_scroll(|_, _, cx| cx.stop_propagation());
                el.child(
                    deferred(anchored().position(point(px(0.), px(0.))).child(shield))
                        .with_priority(base::POPUP_PRIORITY - 1),
                )
            });
        let bounds = state.read(cx).bounds.clone();
        Popover::new((id, "popover"))
            .anchor(anchor)
            .offset(theme.metrics.spacing.xs)
            .when(!open, |popup| {
                popup.when_some(bounds.get(), |popup, rect| popup.boundary(rect))
            })
            .on_position(move |position, _| {
                if open {
                    bounds.set(Some(position.bounds));
                }
            })
            .overlay_closable(false)
            .track_focus(&list)
            .open(presence.should_render())
            .on_open_change(move |&open, window, cx| {
                state.update(cx, |s, cx| s.set_open(open, window, cx));
            })
            .trigger_with(move |_, _, _| trigger.into_any_element())
            .content(move |_, window, cx| {
                div()
                    .relative()
                    .left(align.x)
                    .top(align.y)
                    .child(menu.render_list(self.name, list, row_height, presence, window, cx))
            })
            .into_any_element()
    }
}

struct Cursor {
    active: usize,
    scroll: ScrollHandle,
}

impl Cursor {
    fn move_to(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.active != index {
            self.active = index;
            self.scroll.scroll_to_item(index);
            cx.notify();
        }
    }
}

impl<T: Clone+PartialEq+'static> SelectMenu<T> {
    fn select(&self, index: usize, window: &mut Window, cx: &mut App) {
        let Some(row) = self.options.get(index) else {
            return;
        };
        match &self.selection {
            Selection::Single(_, change) => {
                dismiss_select(window, cx);
                if let Some(value) = &row.value {
                    change(value, window, cx);
                }
            },
            Selection::Multiple(current, change) => {
                let Some(value) = &row.value else {
                    if self.close_on_clear {
                        dismiss_select(window, cx);
                    }
                    return change(&[], window, cx);
                };
                let mut next = current.clone();
                if current.contains(value) {
                    next.retain(|v| v != value);
                } else {
                    next.push(value.clone());
                }
                change(&next, window, cx);
            },
        }
    }

    fn render_list(
        mut self,
        name: SharedString,
        focus: FocusHandle,
        row_height: Pixels,
        presence: PresenceSample,
        window: &mut Window,
        cx: &mut App,
    ) -> crate::gpui::Div {
        let theme = ThemeManager::current(cx);
        let c = &theme.colors;
        let m = &theme.metrics;
        let ty = &theme.typography;
        let multiple = matches!(self.selection, Selection::Multiple(..));
        let radio = self.radio && !multiple;
        let exiting = presence.phase == PresencePhase::Exiting;
        if multiple && self.clearable {
            self.options.insert(
                0,
                SelectOption {
                    id:    (self.id.clone(), "clear").into(),
                    label: strings(cx).clear.clone(),
                    value: None,
                    icon:  None,
                },
            );
        }
        let count = self.options.len();
        let cursor = window.use_keyed_state((self.id.clone(), "cursor"), cx, |_, _| {
            let active = self
                .options
                .iter()
                .position(|row| row.value.as_ref().is_some_and(|v| self.selection.contains(v)))
                .unwrap_or(0);
            let scroll = ScrollHandle::new();
            scroll.scroll_to_item(active);
            Cursor { active, scroll }
        });
        let active = cursor.read(cx).active.min(count.saturating_sub(1));
        let viewport = window.viewport_size();
        let title_height = if self.title.is_some() {
            ty.label.line_height + m.spacing.xl
        } else {
            px(0.)
        };
        let available = viewport.height - title_height - (m.spacing.lg + m.border) * 2.;
        let width = (viewport.width - m.spacing.md * 2.).max(px(0.));
        let height = available.min(self.max_height.unwrap_or(available)).max(px(0.));
        let menu = Rc::new(self);
        let mut list = div()
            .debug_selector(|| format!("{}-options", menu.id))
            .id((menu.id.clone(), "options"))
            .test_support()
            .role(Role::ListBox)
            .aria_label(menu.title.clone().unwrap_or(name))
            .when(multiple, |list| {
                list.a11y_synthetic_children(|builder| builder.parent_node().set_multiselectable())
            })
            .track_focus(&focus)
            .key_context("Select")
            .flex()
            .flex_col()
            .max_h(height)
            .overflow_y_scroll()
            .track_scroll(&cursor.read(cx).scroll)
            .on_action(|_: &Cancel, window, cx| {
                cx.stop_propagation();
                dismiss_select(window, cx);
            })
            .when(count > 0 && !exiting, |list| {
                let up = cursor.clone();
                let down = cursor.clone();
                let ends = cursor.clone();
                let keyboard = menu.clone();
                list.on_action(move |_: &SelectDown, _, cx| {
                    down.update(cx, |s, cx| s.move_to((active + 1) % count, cx));
                })
                .on_action(move |_: &SelectUp, _, cx| {
                    up.update(cx, |s, cx| s.move_to((active + count - 1) % count, cx));
                })
                .on_key_down(move |event, _, cx| {
                    let index = match event.keystroke.key.as_str() {
                        "home" => 0,
                        "end" => count - 1,
                        _ => return,
                    };
                    cx.stop_propagation();
                    ends.update(cx, |s, cx| s.move_to(index, cx));
                })
                .on_action(move |_: &Confirm, window, cx| keyboard.select(active, window, cx))
            });
        for (index, row) in menu.options.iter().enumerate() {
            let selected = row.value.as_ref().is_some_and(|v| menu.selection.contains(v));
            let mouse = menu.clone();
            let accessible = menu.clone();
            let hover = cursor.clone();
            let fg = if index == active { c.on_highlight } else { c.text };
            let item = div()
                .debug_selector(|| row.id.to_string())
                .id(row.id.clone())
                .test_support()
                .role(Role::ListBoxOption)
                .aria_label(row.label.clone())
                .aria_selected(selected)
                .when(index == active, |row| row.aria_active_descendant().bg(c.highlight))
                .flex()
                .gap(m.spacing.md)
                .mx(m.spacing.xs)
                .px(m.spacing.md)
                .h(row_height)
                .rounded(m.radius.sm)
                .items_center()
                .flex_shrink_0()
                .text_color(fg)
                .text_size(ty.label.size)
                .line_height(ty.label.line_height)
                .when(!exiting, |item| {
                    item.cursor_pointer()
                        .on_mouse_move(move |_, _, cx| hover.update(cx, |s, cx| s.move_to(index, cx)))
                        .on_click(move |_, window, cx| {
                            cx.stop_propagation();
                            mouse.select(index, window, cx);
                        })
                        .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                            accessible.select(index, window, cx)
                        })
                })
                .when_some(row.icon.as_ref(), |el, icon| {
                    el.child(
                        div()
                            .debug_selector(|| format!("{}-icon", row.id))
                            .size(m.icon_size)
                            .flex_shrink_0()
                            .child(icon.render(m.icon_size, fg)),
                    )
                })
                .child(
                    div()
                        .debug_selector(|| format!("{}-label", row.id))
                        .min_w_0()
                        .flex_grow(1.)
                        .truncate()
                        .child(row.label.clone()),
                )
                .child(
                    div()
                        .size(m.check_size)
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .when(selected && !radio, |slot| {
                            slot.debug_selector(|| format!("{}-check", row.id))
                                .child(IconSource::from(IconName::Check).render(m.check_size, c.accent))
                        })
                        .when(selected && radio, |slot| {
                            slot.child(
                                div()
                                    .debug_selector(|| format!("{}-dot", row.id))
                                    .size(m.check_size * 0.5)
                                    .rounded_full()
                                    .bg(fg),
                            )
                        }),
                );
            list = if row.value.is_none() {
                list.child(div().flex_shrink_0().child(item).child(popup_menu_separator(c)))
            } else {
                list.child(item)
            };
        }
        let content = div()
            .when_some(menu.title.clone(), |el, title| {
                el.child(
                    div()
                        .debug_selector(|| format!("{}-menu-title", menu.id))
                        .px(m.spacing.lg)
                        .py(m.spacing.xxs)
                        .text_size(ty.label.size)
                        .line_height(ty.label.line_height)
                        .text_color(c.text_muted)
                        .child(title),
                )
                .child(popup_menu_separator(c))
            })
            .child(list);
        let inset = (if exiting { m.spacing.xs } else { m.spacing.md }) * (1. - presence.progress);
        let min_width = (menu.min_width - inset).clamp(px(0.), width);
        popup_menu_surface(&theme, min_width, presence.progress, exiting, content)
            .max_w(width)
            .when(exiting, |el| {
                el.capture_key_down(|_, window, cx| {
                    window.prevent_default();
                    cx.stop_propagation();
                })
            })
    }
}
