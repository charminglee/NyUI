use std::borrow::Borrow;
use std::rc::Rc;

use crate::components::{Button, IconSource, popup_menu_separator, popup_menu_surface};
use crate::gpui::assets::IconName;
use crate::gpui::base::actions::{Confirm, SelectDown, SelectUp};
use crate::gpui::base::{self, Popover, PopoverState};
use crate::gpui::prelude::FluentBuilder as _;
use crate::gpui::{
    AccessibleAction,
    Anchor,
    AnyElement,
    App,
    Context,
    ElementId,
    Entity,
    FocusHandle,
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
    Window,
    div,
    px,
};
use crate::i18n::strings;
use crate::motion::presence_pair;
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
    id:         ElementId,
    title:      Option<SharedString>,
    min_width:  Pixels,
    max_height: Option<Pixels>,
    clearable:  bool,
    selection:  Selection<T>,
    options:    Vec<SelectOption<T>>,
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
            clearable: false,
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

    /// 多选菜单提供清空入口。单选允许空值时，可用 Option<T> 添加空值选项。
    pub fn clearable(mut self) -> Self {
        self.clearable = true;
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
    open:    bool,
    trigger: FocusHandle,
    list:    FocusHandle,
}

impl SelectState {
    fn set_open(&mut self, open: bool, cx: &mut Context<Self>) {
        if self.open != open {
            self.open = open;
            cx.notify();
        }
    }
}

impl<T: Clone+PartialEq+'static> RenderOnce for Select<T> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.button.id().clone();
        let state = window.use_keyed_state((id.clone(), "select"), cx, |_, cx| SelectState {
            open:    false,
            trigger: cx.focus_handle(),
            list:    cx.focus_handle(),
        });
        let disabled = self.button.is_disabled() || self.menu.is_none();
        if disabled && state.read(cx).open {
            state.update(cx, |state, _| state.open = false);
        }
        let open = state.read(cx).open;
        let focus = self.focus.unwrap_or_else(|| state.read(cx).trigger.clone());
        let list = state.read(cx).list.clone();
        let theme = ThemeManager::current(cx);
        let button = self.button.into_trigger();
        let trigger = match self.trigger {
            Some(build) => build(button, open, window, cx),
            None => button
                .toggled(open)
                .child(
                    IconSource::from(
                        if open {
                            IconName::ChevronUp
                        } else {
                            IconName::ChevronDown
                        },
                    )
                    .render(theme.metrics.icon_size, theme.colors.text_muted),
                )
                .into_any_element(),
        };
        let select = base::Select::new((id.clone(), "combobox"))
            .accessibility_label(self.name.clone())
            .disabled(disabled)
            .focus_handle(&focus)
            .open(open)
            .child(trigger);
        let Some(menu) = self.menu.filter(|_| !disabled) else {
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
            .on_open_change(move |open, _, cx| keyboard.update(cx, |s, cx| s.set_open(open, cx)));
        let trigger = div()
            .on_mouse_down(MouseButton::Left, move |_, window, cx| focus.focus(window, cx))
            .child(select);
        Popover::new((id, "popover"))
            .anchor(self.anchor)
            .offset(theme.metrics.spacing.xs)
            .overlay_closable(false)
            .track_focus(&list)
            .open(open)
            .on_open_change(move |&open, _, cx| state.update(cx, |s, cx| s.set_open(open, cx)))
            .trigger_with(move |_, _, _| trigger.into_any_element())
            .content(move |_, window, cx| menu.render_list(self.name, list, window, cx))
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
    fn select(&self, index: usize, popover: &Entity<PopoverState>, window: &mut Window, cx: &mut App) {
        let Some(row) = self.options.get(index) else {
            return;
        };
        match &self.selection {
            Selection::Single(_, change) => {
                popover.update(cx, |state, cx| state.dismiss(window, cx));
                if let Some(value) = &row.value {
                    change(value, window, cx);
                }
            },
            Selection::Multiple(current, change) => {
                let Some(value) = &row.value else {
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
        window: &mut Window,
        cx: &mut Context<PopoverState>,
    ) -> crate::gpui::Div {
        let theme = ThemeManager::current(cx);
        let c = &theme.colors;
        let m = &theme.metrics;
        let ty = &theme.typography;
        let multiple = matches!(self.selection, Selection::Multiple(..));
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
            .when(count > 0, |list| {
                let up = cursor.clone();
                let down = cursor.clone();
                let keyboard = menu.clone();
                let popover = cx.entity();
                list.on_action(move |_: &SelectDown, _, cx| {
                    down.update(cx, |s, cx| s.move_to((active + 1) % count, cx));
                })
                .on_action(move |_: &SelectUp, _, cx| {
                    up.update(cx, |s, cx| s.move_to((active + count - 1) % count, cx));
                })
                .on_action(move |_: &Confirm, window, cx| keyboard.select(active, &popover, window, cx))
            });
        for (index, row) in menu.options.iter().enumerate() {
            let selected = row.value.as_ref().is_some_and(|v| menu.selection.contains(v));
            let mouse = menu.clone();
            let popover = cx.entity();
            let accessible = menu.clone();
            let owner = popover.clone();
            let hover = cursor.clone();
            let fg = if index == active { c.on_highlight } else { c.text };
            list = list.child(
                div()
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
                    .h(m.control_height_sm)
                    .rounded(m.radius.sm)
                    .items_center()
                    .flex_shrink_0()
                    .cursor_pointer()
                    .text_color(fg)
                    .text_size(ty.label.size)
                    .line_height(ty.label.line_height)
                    .on_mouse_move(move |_, _, cx| hover.update(cx, |s, cx| s.move_to(index, cx)))
                    .on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        mouse.select(index, &popover, window, cx);
                    })
                    .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                        accessible.select(index, &owner, window, cx)
                    })
                    .when_some(row.icon.as_ref(), |el, icon| el.child(icon.render(m.icon_size, fg)))
                    .child(div().min_w_0().flex_1().truncate().child(row.label.clone()))
                    .when(selected, |row| {
                        row.child(IconSource::from(IconName::Check).render(m.icon_size, c.accent))
                    }),
            );
        }
        let content = div()
            .when_some(menu.title.clone(), |el, title| {
                el.child(
                    div()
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
        let progress = presence_pair(
            (menu.id.clone(), "open"),
            true,
            theme.motion.popover.clone(),
            window,
            cx,
        );
        // 基座按应用内打开顺序判断嵌套。选项没有子弹窗，直接在所在窗口处理外部点击。
        let popover = cx.entity();
        popup_menu_surface(&theme, menu.min_width.min(width), progress.progress, false, content)
            .max_w(width)
            .on_mouse_down_out(move |_, window, cx| {
                popover.update(cx, |state, cx| state.dismiss(window, cx));
            })
    }
}
