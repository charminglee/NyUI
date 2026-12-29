# NyUI 架构与接入

NyUI 面向 Windows 10 和 11。库通过 `nyui::gpui` 统一导出 GPUI，默认使用 `gpui-kit 0.13.0`、`gpui-pre 0.3.16`、`gpui-base` 和 Lucide 图标。业务包依赖 `nyui` 即可。启用 `gpui-fast` 时，业务包与其他 GPUI 扩展也需选用同一内核。

## 启动与窗口

[最小示例](../examples/minimal_app.rs) 展示主题选择、文本输入和弹窗。给应用传入 `CompositeAssets::builtin()` 或 `CompositeAssets::with_custom(source)`。自定义资源返回 `Ok(None)` 时查找内置图标，读取错误会传给调用方。

在创建第一个窗口前调用 `nyui::init(config, cx)`。它初始化 GPUI、应用减少动画偏好、安装主题与文案，然后注册窗口插件。重复调用会保留现有设置。启动后用 `set_strings` 替换文案，用 `ThemeManager::switch_to` 切换主题。

通过 `open_window` 打开的窗口由 GPUI Base 的 `Root` 包装。每个窗口持有独立的 `NyOverlayPlugin` 和 `ToastManager`。用 `open_dialog(window, cx, build)` 打开自定义弹窗，用 `confirm(id, title, message, window, cx, on_confirm)` 确认操作。同一窗口只保留一个模态弹窗，替换或取消不会触发原确认回调。关闭时焦点返回之前的控件。数据版本变更时可用 `close_dialog(window, cx)` 作废旧确认。通知仍由视图挂载。

## 主题与动效

`UiConfig::default()` 注册 `light` 与 `dark`。单主题使用 `UiConfig::with_theme`。多主题先用 `ThemeRegistry::register` 逐个校验，再以 `UiConfig::new(registry, initial)` 指定启动主题。

```rust
use nyui::prelude::*;

let theme = ThemeBuilder::light("teal")
    .accent(rgb(0x087C68))
    .radius(px(7.))
    .density(Density::Compact)
    .build();
let config = UiConfig::with_theme(theme);
```

- 内置主色为亮色 `#CE3E35`、深色 `#E05A50`。主色文字优先使用白色，若对比度低于 4.5∶1 则选深色，必要时选纯黑。深色暖红配 `#181B20`。调用 `.accent()` 会重算关联色，精调值应放在后续的 `.colors()` 中。
- `ThemeManager::current(cx)` 返回当前帧的只读快照，`target(cx)` 返回正在切入的目标标识。切换中途改向从已显示的快照出发。默认时长为 480 毫秒，可通过 `.motion()` 调整。减少动画、零时长和没有可见窗口时直接应用目标。
- 由一个可见窗口驱动过渡，关闭或隐藏时交给其他可见窗口。每帧同步颜色、阴影、滚动条与分栏手柄。字体、圆角和间距在换肤边界同步。
- 业务字段通过 `ThemeExtension` 扩展。同型数据调用扩展的 `blend`，单侧存在的数据在过渡中点切换。显隐动画使用 GPUI Base 的 `Presence`。默认入场和退场共用曲线，时长不同，便于中途反向时保持连续。
- 组件交互交给 GPUI Base。组件 ID 在同一父级内应唯一，内部元素从它派生子 ID。输入状态和 `CodeDocument` 应随视图保存。高亮范围按 UTF-8 字节计，编辑后由装饰集合追踪。旋转图标使用 SVG，位图按原图展示。

## 组合控件

- `Card` 提供容器，`Section` 增加标题和可选操作区。用 `SettingRow` 并排放置说明与控件，内容超出可用高度时，把页面置于有明确高度的 `ScrollArea` 中。
- `Segmented` 由调用方保存选中值。用 `options` 提供名称和值，用 `on_change` 处理切换。可使用方向键在可用项间移动。
- `Slider` 接受 GPUI Base 的 `Entity<SliderState>`。`NumberSliderState::new` 接受单值滑块，复用其范围、步长和 `ValueMapping`。输入非法值时 `value(cx)` 返回 `None`，按回车发出 `Invalid`，失焦回滚。用 `Change` 预览，`Release` 或 `PressEnter` 提交。外部读回用 `set_value` 同步，不会再次提交。
- 外设中心通过 `../NyUI/crates/nyui` 接入。两个仓库应并排放置。运行 `cargo test --workspace --locked` 验证各自工作区，外设中心交互测试通过隔离通道检查指令。真实鼠标读回、板载写入和灯效显示需单独验收。

## 验证

在工作区根目录执行以下命令。Gallery 单独启用 `test-support`，以便隐藏窗口下读回 D3D11 图像。烟测会等待窗口尺寸生效，拒绝过小或纯色的帧。

```powershell
cargo test --workspace --locked
cargo +nightly fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo run --locked --example minimal_app
cargo run --locked -p nyui-gallery
$env:NYUI_GALLERY_SMOKE = '1'
try { cargo run --locked -p nyui-gallery } finally { Remove-Item Env:NYUI_GALLERY_SMOKE }
```

`windows-shell` 当前仅预留依赖与特性开关。单实例、窗口位置、托盘、无边框标题栏以及 ModStudio 的迁移属于后续阶段。
