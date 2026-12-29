use nyui::prelude::*;

use crate::app::Gallery;

impl Gallery {
    pub(crate) fn form(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let disabled = !self.editable;
        let controls = super::row()
            .child(
                Toggle::switch("editable", "允许编辑")
                    .inline_label(true)
                    .checked(self.editable)
                    .on_change(cx.listener(|this, &editable, _, cx| {
                        this.editable = editable;
                        cx.notify();
                    })),
            )
            .child(
                Toggle::checkbox("all-items", "全选")
                    .inline_label(true)
                    .state(self.check)
                    .disabled(disabled)
                    .on_change(cx.listener(|this, &checked, _, cx| {
                        this.check = if checked {
                            CheckboxState::Checked
                        } else {
                            CheckboxState::Unchecked
                        };
                        cx.notify();
                    })),
            )
            .child(
                Button::new("restore-mixed")
                    .size(ButtonSize::Small)
                    .variant(ButtonVariant::Ghost)
                    .label("恢复半选")
                    .disabled(disabled || self.check == CheckboxState::Indeterminate)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.check = CheckboxState::Indeterminate;
                        cx.notify();
                    })),
            );
        let name = self.name.read(cx).value();
        let invalid = name.trim().is_empty();
        let count = div()
            .text_size(theme.typography.caption.size)
            .text_color(theme.colors.text_muted)
            .child(format!("{} 字", name.chars().count()));
        let input = TextInput::new(&self.name)
            .leading_icon(IconName::Folder)
            .trailing(count)
            .invalid(invalid)
            .disabled(disabled);
        let title = FormField::new("名称", input)
            .label_width(px(120.))
            .when(invalid, |field| field.error("请填写工作区名称"));
        let notes = FormField::new("备注", TextArea::new(&self.notes).height(px(96.)).disabled(disabled))
            .stacked()
            .help("按 Enter 换行。");
        let editor = CodeEditor::new(&mut self.code, "示例代码", cx)
            .height(px(168.))
            .disabled(disabled);
        super::column()
            .child(super::section("开关与复选框", &theme).child(controls))
            .child(super::section("文本与校验", &theme).child(title).child(notes))
            .child(super::section("代码编辑器", &theme).child(editor))
    }
}
