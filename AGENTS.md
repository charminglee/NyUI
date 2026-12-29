# NyUI

- 通过 nyui::gpui 访问 GPUI。复用 gpui-base 的交互、焦点、输入和动效，保持 gpui-component 关闭。
- 组件从主题读取语义色和度量，使用稳定且可组合的 ID。除标题栏控制按钮外不添加悬浮提示。
- Gallery 首帧烟测使用 `$env:NYUI_GALLERY_SMOKE='1'` 后运行 `cargo run -p nyui-gallery --locked`。
