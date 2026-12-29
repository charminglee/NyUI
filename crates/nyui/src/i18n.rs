use gpui_kit::{App, Global, SharedString};

#[derive(Clone)]
pub struct UiStrings {
    pub loading:       SharedString,
    pub clear:         SharedString,
    pub confirm:       SharedString,
    pub cancel:        SharedString,
    pub minimize:      SharedString,
    pub maximize:      SharedString,
    pub restore:       SharedString,
    pub close:         SharedString,
    pub record_input:  SharedString,
    pub progress_aria: fn(&str, Option<f32>) -> SharedString,
}

impl Default for UiStrings {
    fn default() -> Self {
        Self {
            loading:       "处理中…".into(),
            clear:         "清除".into(),
            confirm:       "确定".into(),
            cancel:        "取消".into(),
            minimize:      "最小化".into(),
            maximize:      "最大化".into(),
            restore:       "还原".into(),
            close:         "关闭".into(),
            record_input:  "录制输入".into(),
            progress_aria: |label, value| match value {
                Some(value) => format!("{label}，{:.0}%", value * 100.).into(),
                None => format!("{label}，进行中").into(),
            },
        }
    }
}

impl Global for UiStrings {}

pub fn strings(cx: &App) -> &UiStrings {
    cx.global::<UiStrings>()
}

pub fn set_strings(strings: UiStrings, cx: &mut App) {
    cx.set_global(strings);
    cx.refresh_windows();
}
