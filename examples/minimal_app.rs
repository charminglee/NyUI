use nyui::prelude::*;

struct Demo {
    name:    Entity<InputState>,
    preview: bool,
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let target = ThemeManager::target(cx);
        let label = if target == "dark".into() { "深色" } else { "亮色" };
        let menu = SelectMenu::single("themes", target, |id, _, cx| ThemeManager::switch_to(id, cx).unwrap())
            .option("day", "亮色", "light".into())
            .option("night", "深色", "dark".into());
        let preview = |value| {
            cx.listener(move |this, _, _, cx| {
                this.preview = value;
                cx.notify();
            })
        };
        let open = Button::new("open").label("预览").on_click(preview(true));
        let ok = Button::new("ok").label("确定").on_click(preview(false));
        let close = cx.listener(|this, _: &(), _, cx| {
            this.preview = false;
            cx.notify();
        });
        let dialog = Dialog::new("preview", "工作区名称")
            .body(self.name.read(cx).value())
            .action(ok)
            .on_dismiss(move |w, cx| close(&(), w, cx));
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(16.))
            .p(px(24.))
            .bg(theme.colors.canvas)
            .text_color(theme.colors.text)
            .font_family(theme.typography.family.clone())
            .child(Select::new(Button::new("theme").label(label), "主题").menu(menu))
            .child(FormField::new("名称", TextInput::new(&self.name)))
            .child(open)
            .when(self.preview, |el| el.child(dialog))
    }
}

fn main() {
    gpui::application().with_assets(CompositeAssets::builtin()).run(|cx| {
        init(UiConfig::default(), cx).unwrap();
        open_window(WindowOptions::default(), cx, |window, cx| {
            cx.new(|cx| Demo {
                name:    cx.new(|cx| InputState::new(window, cx).placeholder("工作区名称")),
                preview: false,
            })
        })
        .detach_and_log_err(cx);
    });
}
