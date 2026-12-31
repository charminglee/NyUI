use nyui::gpui::{AnyElement, Div, Pixels, Point};
use nyui::motion::set_reduce_motion_preference;
use nyui::prelude::*;
use nyui::theme::ResolvedTheme;

const STORIES: [(&str, &str, IconName); 9] = [
    ("主题概览", "Foundation", IconName::Palette),
    ("操作按钮", "Button", IconName::MousePointerClick),
    ("表单与输入", "Form", IconName::TextCursorInput),
    ("选择与菜单", "Select & Menu", IconName::ListFilter),
    ("反馈与浮层", "Feedback", IconName::Bell),
    ("分栏布局", "Split", IconName::Columns2),
    ("导航与高亮", "Navigation", IconName::Waypoints),
    ("动效", "Motion", IconName::Activity),
    ("设置组合", "Settings", IconName::Settings2),
];

const DENSITIES: [(Density, &str); 3] = [
    (Density::Compact, "紧凑"),
    (Density::Normal, "标准"),
    (Density::Comfortable, "宽松"),
];

#[derive(Default, Clone, Copy)]
pub(crate) struct Look {
    pub(crate) dark:    bool,
    pub(crate) teal:    bool,
    pub(crate) density: Density,
}

impl Look {
    pub(crate) fn id(self) -> ThemeId {
        format!(
            "{}-{}-{:?}",
            if self.dark { "dark" } else { "light" },
            if self.teal { "teal" } else { "red" },
            self.density
        )
        .into()
    }
}

pub(crate) fn config() -> UiConfig {
    let mut registry = ThemeRegistry::default();
    for (density, _) in DENSITIES {
        for dark in [false, true] {
            for teal in [false, true] {
                let id = Look { dark, teal, density }.id();
                let builder = if dark {
                    ThemeBuilder::dark(id)
                } else {
                    ThemeBuilder::light(id)
                };
                let builder = if teal { builder.accent(rgb(0x087C68)) } else { builder };
                registry
                    .register(builder.density(density).build())
                    .expect("画廊主题无效");
            }
        }
    }
    UiConfig::new(registry, Look::default().id())
}

pub(crate) struct Gallery {
    pub(crate) look:          Look,
    pub(crate) story:         usize,
    pub(crate) name:          Entity<InputState>,
    pub(crate) notes:         Entity<TextareaState>,
    pub(crate) code:          CodeDocument,
    pub(crate) editable:      bool,
    pub(crate) check:         CheckboxState,
    pub(crate) bookmarked:    bool,
    pub(crate) clicks:        usize,
    pub(crate) choice:        usize,
    pub(crate) options:       Vec<usize>,
    pub(crate) menu:          Option<(Point<Pixels>, bool)>,
    pub(crate) nav:           usize,
    pub(crate) ripple:        Option<Ripple>,
    pub(crate) active_motion: bool,
    pub(crate) volume:        Entity<SliderState>,
    pub(crate) scale:         Entity<NumberSliderState>,
    pub(crate) mode:          usize,
    pub(crate) progress:      usize,
    #[cfg(windows)]
    pub(crate) lite_demo:     Option<gpui::Task<()>>,
    pub(crate) sheet_open:    bool,
    pub(crate) sheet_tab:     usize,
    pub(crate) label_color:   u32,
    pub(crate) recorder:      gpui::FocusHandle,
    pub(crate) shortcut:      Option<String>,
}

impl Gallery {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let name = cx.new(|cx| InputState::new(window, cx).placeholder("工作区名称"));
        cx.subscribe(&name, |_, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        })
        .detach();
        let mut code = CodeDocument::new(window, cx);
        let source = "// NyUI\nlet theme = ThemeBuilder::light(\"day\")\n    .radius(px(7.0))\n    .build();";
        code.input().update(cx, |state, cx| state.set_value(source, window, cx));
        code.set_highlights(
            [
                ("// NyUI", SyntaxKind::Comment),
                ("let", SyntaxKind::Keyword),
                ("theme", SyntaxKind::Property),
                ("\"day\"", SyntaxKind::String),
                ("radius", SyntaxKind::Function),
                ("7.0", SyntaxKind::Number),
            ]
            .map(|(word, kind)| {
                let start = source.find(word).unwrap();
                (start..start + word.len(), kind)
            }),
        );
        Self {
            look: Look::default(),
            story: 0,
            name,
            notes: cx.new(|cx| TextareaState::new(window, cx).placeholder("补充说明")),
            code,
            editable: true,
            check: CheckboxState::Indeterminate,
            bookmarked: false,
            clicks: 0,
            choice: 0,
            options: vec![0, 1],
            menu: None,
            nav: 0,
            ripple: None,
            active_motion: false,
            volume: cx.new(|_| SliderState::new().min(0.).max(100.).step(1.).default_value(65.)),
            scale: cx.new(|cx| {
                NumberSliderState::new(
                    SliderState::new()
                        .min(100.)
                        .max(35000.)
                        .step(1.)
                        .mapping(ValueMapping::Logarithmic)
                        .default_value(800.),
                    window,
                    cx,
                )
            }),
            mode: 0,
            progress: 3,
            #[cfg(windows)]
            lite_demo: None,
            sheet_open: false,
            sheet_tab: 0,
            label_color: 0x087C68,
            recorder: cx.focus_handle(),
            shortcut: None,
        }
    }

    fn apply(&self, cx: &mut Context<Self>) {
        ThemeManager::switch_to(&self.look.id(), cx).expect("画廊主题未注册");
        cx.notify();
    }

    fn select_story(&mut self, story: usize, cx: &mut Context<Self>) {
        self.story = story;
        self.menu = None;
        cx.notify();
    }

    fn sidebar(&self, theme: &ResolvedTheme, cx: &Context<Self>) -> Div {
        let c = theme.colors;
        let ty = &theme.typography;
        let items = STORIES.into_iter().enumerate().map(|(index, (title, key, icon))| {
            NavigationItem::new(key, title)
                .icon(icon)
                .on_select(cx.listener(move |this, _, _, cx| this.select_story(index, cx)))
        });
        div()
            .w(px(210.))
            .h_full()
            .flex_shrink_0()
            .bg(c.surface)
            .border_r_1()
            .border_color(c.rule)
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .px(px(24.))
                    .h(px(80.))
                    .flex_shrink_0()
                    .child(
                        div()
                            .size(px(34.))
                            .rounded(theme.metrics.radius.md)
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(c.accent)
                            .child(IconSource::from(IconName::Layers).render(px(21.), c.on_accent)),
                    )
                    .child(div().font_weight(ty.bold).text_size(px(22.)).child("NyUI")),
            )
            .child(
                div()
                    .px(px(25.))
                    .py(px(12.))
                    .text_size(ty.caption.size)
                    .text_color(c.text_muted)
                    .child("组件画廊"),
            )
            .child(
                div()
                    .id("chapters")
                    .overflow_y_scroll()
                    .flex_1()
                    .min_h_0()
                    .px(px(12.))
                    .child(
                        NavList::new("stories")
                            .active_key(Some(STORIES[self.story].1.into()))
                            .items(items),
                    ),
            )
            .child(
                div()
                    .m(px(24.))
                    .text_size(ty.caption.size)
                    .text_color(c.text_muted)
                    .font_family(ty.mono_family.clone())
                    .child(concat!("NyUI  /  v", env!("CARGO_PKG_VERSION"))),
            )
    }

    fn toolbar(&self, t: &ResolvedTheme, cx: &Context<Self>) -> Div {
        let mut density_menu = SelectMenu::single(
            "densities",
            self.look.density,
            cx.listener(|this, &density, _, cx| {
                this.look.density = density;
                this.apply(cx);
            }),
        );
        for (density, label) in DENSITIES {
            density_menu = density_menu.option(label, label, density);
        }
        let density = DENSITIES.iter().find(|(d, _)| *d == self.look.density).unwrap().1;
        div()
            .h(px(64.))
            .px(px(28.))
            .flex()
            .gap(px(12.))
            .items_center()
            .flex_shrink_0()
            .bg(t.colors.surface)
            .border_b_1()
            .border_color(t.colors.rule)
            .child(
                div()
                    .text_color(t.colors.text_muted)
                    .text_size(t.typography.label.size)
                    .child("主色"),
            )
            .children(
                [(false, "暖红", 0xCE3E35), (true, "青绿", 0x087C68)].map(|(teal, label, color)| {
                    Button::new(label)
                        .size(ButtonSize::Small)
                        .toggled(self.look.teal == teal)
                        .child(div().size(px(10.)).rounded_full().bg(rgb(color)))
                        .label(label)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.look.teal = teal;
                            this.apply(cx);
                        }))
                }),
            )
            .child(div().flex_1())
            .child(
                Select::new(
                    Button::new("density")
                        .label(density)
                        .size(ButtonSize::Small)
                        .icon(IconName::SlidersHorizontal),
                    "界面密度",
                )
                .menu(density_menu),
            )
            .child(
                Button::new("night")
                    .size(ButtonSize::Small)
                    .variant(ButtonVariant::Ghost)
                    .icon(if self.look.dark { IconName::Sun } else { IconName::Moon })
                    .label(if self.look.dark { "亮色" } else { "深色" })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.look.dark = !this.look.dark;
                        this.apply(cx);
                    })),
            )
            .child(div().h(px(18.)).w(px(1.)).bg(t.colors.rule))
            .child(
                Toggle::switch("reduce", "减少动画")
                    .checked(cx.reduce_motion())
                    .inline_label(true)
                    .on_change(cx.listener(|this, &value, _, cx| {
                        set_reduce_motion_preference(
                            if value {
                                ReduceMotionPreference::Reduce
                            } else {
                                ReduceMotionPreference::Allow
                            },
                            cx,
                        );
                        this.apply(cx);
                    })),
            )
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let c = theme.colors;
        let ty = &theme.typography;
        let (title, key, _) = STORIES[self.story];
        let content: AnyElement = match self.story {
            0 => self.foundation(cx).into_any_element(),
            1 => self.button(cx).into_any_element(),
            2 => self.form(cx).into_any_element(),
            3 => self.select(cx).into_any_element(),
            4 => self.feedback(cx).into_any_element(),
            5 => self.split(window, cx).into_any_element(),
            6 => self.navigation(window, cx).into_any_element(),
            7 => self.motion(window, cx).into_any_element(),
            _ => self.settings(cx).into_any_element(),
        };
        let body = ScrollArea::new(("story", self.story)).flex_1().child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(20.))
                .p(px(28.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(14.))
                        .child(
                            div()
                                .text_size(ty.heading.size)
                                .line_height(ty.heading.line_height)
                                .font_weight(ty.bold)
                                .child(title),
                        )
                        .child(
                            div()
                                .text_color(c.text_muted)
                                .font_family(ty.mono_family.clone())
                                .child(key),
                        ),
                )
                .child(content),
        );
        div()
            .size_full()
            .relative()
            .flex()
            .bg(c.canvas)
            .text_color(c.text)
            .font_family(ty.family.clone())
            .text_size(ty.body.size)
            .line_height(ty.body.line_height)
            .child(MouseNavigation::new(
                "story-history",
                self.story,
                cx.listener(|this, &story, _, cx| this.select_story(story, cx)),
            ))
            .child(self.sidebar(&theme, cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(self.toolbar(&theme, cx))
                    .child(body),
            )
            .child(self.workspace_sheet(window, cx))
    }
}
