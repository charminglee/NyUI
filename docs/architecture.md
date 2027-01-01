# NyUI 架构与接入

NyUI 面向 Windows 10 和 11。库通过 `nyui::gpui` 统一导出 GPUI，默认使用 `gpui-kit 0.13.0`、`gpui-pre 0.3.16`、`gpui-base` 和 Lucide 图标。业务包依赖 `nyui` 即可。启用 `gpui-fast` 时，业务包与其他 GPUI 扩展也需选用同一内核。

## 启动与窗口

[最小示例](../examples/minimal_app.rs) 展示主题选择、文本输入和弹窗。给应用传入 `CompositeAssets::builtin()` 或 `CompositeAssets::with_custom(source)`。自定义资源返回 `Ok(None)` 时查找内置图标，读取错误会传给调用方。

在创建第一个窗口前调用 `nyui::init(config, cx)`。它初始化 GPUI、应用减少动画偏好、安装主题与文案，然后注册窗口插件。重复调用会保留现有设置。启动后用 `set_strings` 替换文案，用 `ThemeManager::switch_to` 切换主题。

通过 `open_window` 打开的窗口由 GPUI Base 的 `Root` 包装。每个窗口都有独立的 `NyOverlayPlugin`，关闭窗口后，插件持有的弹窗、通知与计时任务随窗口一起释放。

## 布局线框

在启动程序的 PowerShell 窗口中设置 `$env:NYUI_DEBUG_LAYOUT = "1"`。桌面和轻量窗口在进程首次构建界面时读取一次，只有值恰好为 `1` 时才开启。Debug 和 Release 均可用，切换时重新启动程序即可，无需重新编译。

```powershell
$env:NYUI_DEBUG_LAYOUT = "1"
try { cargo run --locked -p nyui-gallery } finally { Remove-Item Env:NYUI_DEBUG_LAYOUT }
```

线框沿元素的矩形布局边界绘制，宽度为一个物理像素，不占用布局空间，也不接收输入。桌面端通过 `nyui::prelude` 或 `nyui::gpui` 提供的 `ParentElement` 和 `deferred` 接入。自定义容器若需要实现 GPUI 原生接口，可实现 `nyui::gpui::raw::ParentElement`，NyUI 会自动为它提供上述构建方法。直接在第三方库内部创建的子元素、WebView 内的网页内容和画布内的绘图指令不会单独描边。轻量窗口按每个可见的 `Node` 绘制。

## 鼠标侧键导航

`nyui` 默认启用 `mouse-navigation`，可用 `default-features = false` 关闭。通过 `nyui::prelude::*` 引入组件。在窗口根布局的第一个子项挂载一次 `MouseNavigation`，让侧栏点击和历史回放共用切页逻辑。参见 [Gallery 主窗口](../crates/nyui-gallery/src/app.rs)。

```rust
div().size_full()
    .child(MouseNavigation::new(
        "pages",
        self.page.clone(),
        cx.listener(|this, page, window, cx| this.show_page(page.clone(), window, cx)),
    ))
    .child(content)
```

- 每个窗口按稳定 ID 保存渲染过的页面，卸载后历史随之释放。页面值可包含子页和选中项。切页回调应更新当前页并调用 `cx.notify()`。重复选择当前页保留前进记录，返回后进入新页会清空前进记录。可用 `.available(|page, cx| ...)` 过滤失效目标。
- 侧键在按下时触发一次。下拉框、弹窗和抽屉打开时，返回只请求关闭顶层，前进不切页。聚焦的 `KeyRecorder` 在录制区内优先接收侧键。已有历史栈的应用可在相同位置挂载 `on_mouse_navigation`，回调直接接收 `&gpui::NavigationDirection`。自管浮层也可在其内容之前挂载此监听器拦截侧键。
- 同一帧内可能切换多次时，可像 ModStudio 一样持有 `NavigationHistory<T>`，在每次切换和回放前用 `record` 记录当前位置。在 `on_mouse_navigation` 回调中调用 `navigate(*direction, |page| ...)`，按需跳过已失效的目标。
- ModStudio 的原生 WebView2 子窗口自行接收侧键。如果宿主把侧键转发给 GPUI，将 `webview_navigation` 放在网页同尺寸容器的最后，并随网页一起显隐。命中可见网页时只调用对应的网页回调，即使网页已到历史边界也不会切换应用页。

以下示例使用宿主持有的 `Entity<gpui_webview::WebView>`。NyUI 本身不依赖 WebView 运行库。

```rust
div().relative().size_full()
    .child(webview.clone())
    .child(webview_navigation(move |direction, _, cx| {
        let result = webview.update(cx, |web, _| match direction {
            gpui::NavigationDirection::Back => web.back(),
            gpui::NavigationDirection::Forward => web.forward(),
        });
        if let Err(error) = result {
            eprintln!("网页导航失败：{error}");
        }
    }))
```

## 弹窗与通知

- 用 `open_dialog(window, cx, build)` 打开或替换顶层弹窗，用 `push_dialog(window, cx, build)` 保留下层并叠加新弹窗。`close_dialog(window, cx)` 只关闭顶层，退场结束后焦点返回上一层。用 `confirm(id, title, message, window, cx, on_confirm)` 请求确认，取消、替换和程序主动关闭均不会执行确认回调。
- 已有业务浮层管理的宿主可以用 `Dialog::into_panel()` 只构建面板，宽度跟随父容器。按绘制顺序添加浮层后，调用 `guard_layers(root, exiting)`，传入最上层是否正在退场。退场结束前，遮罩会拦截指针和滚轮事件，包括延迟绘制的菜单。键盘输入在捕获阶段拦截。
- 用 `show_toast` 将通知送入当前窗口右下角的 `ToastStack`。构建器会重复调用，ID 应保持稳定。相同 ID 会替换原通知并重新计时，不触发旧通知的关闭回调。不同 ID 的通知共用一个栈，鼠标悬停、键盘焦点进入通知栈或插件弹窗打开时暂停计时。
- `Toast::duration(None)` 让通知常驻。点击通知、触发操作按钮、超时或调用 `dismiss_toast(id, window, cx)` 都会启动退场。`has_toast(id, window, cx)` 在卸载前返回真，`on_dismiss` 在卸载后调用一次。需要固定在页面内的通知仍可直接挂载 `Toast`。

```rust
use nyui::prelude::*;

show_toast(window, cx, || {
    Toast::new("save", ToastKind::Success, "文件已保存")
});
```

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
- `ColorPicker` 用 `0xRRGGBB` 色板呈现受控单选，非法文本与自定义色可以暂不选中预设。输入框的格式校验由宿主保留。`Tabs` 提供水平或垂直标签，方向键在可用标签间移动焦点，激活后再提交选择。
- `KeyRecorder` 仅在传入的 `FocusHandle` 获得焦点时报告键盘、修饰键、鼠标和滚轮输入。按住重复事件会被过滤，Esc 发出 `RecorderEvent::Stop`。宿主负责在失焦或停用时结束录制并补齐按键释放，不在库内保存输入。
- `Badge` 和 `StatusDot` 从主题取得文字、边框和状态色。为状态点提供可读标签，避免只用颜色区分状态。
- `Sheet` 由宿主控制开关。作为窗口根布局的最后一个子项保持挂载，以相同 ID 传入关闭状态，让退场动画、输入保护和焦点归还执行完毕。画廊的「反馈与浮层 → 工作区抽屉」演示这些组件的配合。

## Windows 桌面外壳

在 Windows 上给 `nyui` 启用 `windows-shell` 后，可从 `nyui::windows_shell` 引入以下模块。可额外启用 `serde` 来序列化 `SavedPlacement`。后台进程和命令行可以单独依赖 [nyui-win32](../crates/nyui-win32)，复用同一份单实例与托盘实现，无需链接 GPUI 或启动异步运行时。

- [instance](../crates/nyui-win32/src/instance.rs) 以命名互斥锁区分会话。主实例要保留 `InstanceGuard`，已有实例时调用 `wake_existing`。优先唤醒托盘消息窗，找不到时按应用标题恢复可见窗口。
- [placement](../crates/nyui/src/windows_shell/placement.rs) 从 `capture` 取得相对工作区的逻辑位置与普通外框尺寸。用 `plan_restore` 的显示器和普通窗口边界创建窗口，窗口创建回调中调用 `apply_after_open`，待尺寸落稳后恢复最大化。按客户区保存尺寸的旧应用可选 `with_client_size()`，并继续自行保存客户区宽高。
- [tray](../crates/nyui/src/windows_shell/tray.rs) 由消息线程持有 `TrayHandle`，以异步通道接收单击、右键、悬停、唤醒和资源管理器重建事件。图标恢复失败时自动重试。弹出菜单先以 `popup_menu_options` 隐藏创建，在窗口更新回调中取得 `TrayWindow`，回调返回后立即调用 `show_popup_menu`，让 Win32 尺寸变更能同步送达 GPUI。
- [titlebar](../crates/nyui/src/windows_shell/titlebar.rs) 提供透明标题栏、拖动区、额外操作和系统按钮。标准关闭按钮的回调返回 `false` 可拦截关闭。系统关闭请求需另行注册 `on_window_should_close`，两个入口都要执行应用所需的保存逻辑。

## 0.2.0 轻量窗口

桌面程序继续依赖 `nyui`。常驻进程可以只依赖 [nyui-lite](../crates/nyui-lite)，通过 `nyui_lite::tokens` 和 `nyui_lite::win32` 使用共享主题和原生窗口。单独编译这个包不会引入 GPUI。布局、绘制和命中示例见 [四窗口演示](../examples/lite_showcase/demo.rs)。Gallery 的「反馈与浮层」页面也能启动演示，沿用打开时的桌面主题。

- [nyui-tokens](../crates/nyui-tokens) 集中定义配色、字号、密度、尺寸和阴影。默认只使用标准库，可启用 `serde`。用 `ThemeTokens::new(id, mode)` 建立主题，调用 `apply_accent` 后再精调色板。桌面端通过 `ThemeBuilder::from_tokens(&tokens)` 导入，或用 `ThemeDefinition::to_tokens()` 导出。导出颜色量化为 8 位 RGBA，桌面动效与业务扩展留在桌面端。
- [布局](../crates/nyui-lite/src/layout.rs) 使用 DIP。用 `Node::row()`、`column()`、`wrap()` 或 `overlay()` 组合子项。`Length::Fill(weight)` 按权重分配剩余空间。`Length::FillLine { min_width }` 在流式布局中占满当前行余量，空间不足时另起一行。给可点击项分配稳定的 `ActionId`，嵌套区域按绘制顺序从上往下命中。图片通过 `load_image` 预解码，释放时调用 `remove_image`。
- 创建首个窗口前调用 `dpi::enable_per_monitor_v2()`，或在应用清单中指定 DPI 感知。屏幕矩形、移动事件和右键菜单坐标均使用物理像素，窗口位置按内容边界计算。底层 `WindowSurface` 接受自顶向下、预乘透明度的 BGRA 帧。
- 在同一个消息线程创建、分发消息、调用各预设的 `poll()` 并释放窗口。消息循环见 [独立入口](../examples/lite_showcase.rs)。显示期间由 Win32 定时器唤醒淡出和悬停检测。跟踪任务栏时为消息等待设置有限超时，保证宿主销毁后仍能查找新窗口。
- `TrayFlyout::show_at` 接收 `tray.icon_rect()?`。数据更新调用 `update`。使用 `on_tray_event` 转发托盘事件时，右键菜单关闭后调用 `set_menu_open(false)`。`ScreenOsd::flash` 重置显示时长并复用已有帧。`FloatingWidget` 只允许从 `drag_handle(true)` 区域拖动，通过 `WidgetEvent::Moved` 保存位置。
- `DockedBar::attach_taskbar` 默认使用独立窗口贴靠。`attach` 的最后一个参数为真时启用分层子窗口，宿主与当前线程的 DPI 感知需要一致，应用清单需[声明 Windows 8 或更新版本兼容性](https://learn.microsoft.com/en-us/windows/win32/winmsg/using-windows#using-layered-windows)。没有可嵌入的宿主时可选择贴靠模式。

[渲染器](../crates/nyui-lite/src/render/mod.rs) 使用 DirectWrite、WIC 和 [Direct2D 软件目标](https://learn.microsoft.com/en-us/windows/win32/api/d2d1/ne-d2d1-d2d1_render_target_type)。轻量包不直接创建 D3D11 设备。实测 Windows 在创建软件目标时仍可能加载 `d3d11.dll` 和 `dxgi.dll`。进程内存受字体、缩放、阴影留白、位图尺寸和窗口数量影响。下列计时只统计预热后交替更新两份浮窗内容的布局、绘制和像素读回，排除原生窗口提交与系统合成。

```powershell
cargo run -p nyui-lite --no-default-features --release --locked --example lite_showcase
cargo run -p nyui-lite --no-default-features --release --locked --example lite_showcase -- --smoke
cargo run -p nyui-lite --no-default-features --release --locked --example lite_showcase -- --bench
```

## 业务接入

将应用仓库与 NyUI 并排放置，两个应用工作区都通过 `../NyUI/crates/nyui` 引用本库。在各自的仓库根目录运行 `cargo test --workspace --locked`。

- Periph 通过隔离通道检查设备指令。真实鼠标读回、板载写入和灯效显示需单独验收。
- ModStudio 使用 `CompositeAssets::with_custom` 加载产品资源，用 `ThemeBuilder` 注册 NTE 和 SP。两套产品主题将换肤时长设为 500 毫秒，业务令牌和分类配色由 `ModStudioThemeExt` 承载。主窗口通过 `show_toast` 显示状态与重试按钮，通过 `Dialog::into_panel()` 和 `guard_layers` 将弹窗接入原有的业务浮层顺序。WebView2 的显隐和焦点仍由应用协调。

## 验证

在工作区根目录执行以下命令。Gallery 单独启用 `test-support`，以便隐藏窗口下读回 D3D11 图像。烟测会等待窗口尺寸生效，拒绝过小或纯色的帧。

```powershell
cargo test --workspace --locked
cargo test --workspace --locked --features windows-shell,serde
cargo +nightly fmt --all --check
cargo clippy --workspace --all-targets --locked --features windows-shell,serde -- -D warnings
cargo run --locked --example minimal_app
cargo run --locked -p nyui-gallery
$env:NYUI_GALLERY_SMOKE = '1'
try { cargo run --locked -p nyui-gallery } finally { Remove-Item Env:NYUI_GALLERY_SMOKE }
```
