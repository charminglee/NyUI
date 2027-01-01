# NyUI

面向 Windows 10 和 11 的 Rust 桌面界面组件库与轻量窗口套件。

桌面端基于 GPUI（`gpui-kit` / `gpui-base`）构建，提供统一的主题引擎、过渡动效、窗口级浮层管理、20+ 语义化组件与可选的 Windows 桌面外壳能力；轻量端 `nyui-lite` 不依赖 GPUI，使用 Direct2D 软件目标、DirectWrite 与分层 Win32 窗口驱动托盘浮窗、屏幕 OSD 与贴靠栏等常驻微件，两者共享同一套设计令牌 `nyui-tokens`。

## 核心特性

- **统一 GPUI 入口与内置图标**：通过 `nyui::gpui` 统一导出 GPUI，内置 Lucide 图标集，并支持用 `CompositeAssets::with_custom` 按需叠加业务资源。
- **动态主题与平滑换肤**：内置亮色/深色主题与对比度自适应主色计算，支持多主题注册、三种布局密度（`Compact` / `Normal` / `Comfortable`）、业务扩展令牌 `ThemeExtension` 以及跨窗口平滑过渡动画（自动遵循系统减少动画设置）。
- **窗口级浮层与组合组件**：通过 `NyOverlayPlugin` 为每个窗口维护独立的弹窗栈、确认框与右下角通知栈，配合抽屉、上下文菜单与输入保护遮罩，关闭窗口即自动回收状态与计时任务。
- **原生交互增强**：默认启用鼠标侧键导航，自动协调浮层关闭、快捷键录制拦截与 WebView2 优先转发；可选 `windows-shell` 特性提供单实例唤醒、窗口位置恢复、系统托盘与无边框透明标题栏。
- **无 GPUI 的轻量窗口套件**：常驻进程可单独依赖 `nyui-lite` 或 `nyui-win32`，无需链接 GPUI 即可复用共享色板与度量，开箱提供托盘浮窗、屏幕 OSD、悬浮组件和任务栏贴靠栏。
- **零重编布局调试**：设置环境变量 `NYUI_DEBUG_LAYOUT=1` 即可在桌面窗口与轻量窗口中绘制 1 物理像素矩形布局线框。

## 工作区结构

```mermaid
flowchart LR
    tokens[nyui-tokens]
    win32[nyui-win32]
    nyui[nyui]
    lite[nyui-lite]
    gallery[nyui-gallery]

    tokens --> nyui
    tokens --> lite
    win32 -. "windows-shell" .-> nyui
    win32 --> lite
    nyui --> gallery
    lite --> gallery
```

| Crate | 路径 | 说明 |
| --- | --- | --- |
| `nyui` | [`crates/nyui`](crates/nyui) | 核心桌面 UI 库，包含 GPUI 适配层、主题/动效系统、浮层插件、组件库、国际化文案与可选 Windows 桌面外壳 |
| `nyui-tokens` | [`crates/nyui-tokens`](crates/nyui-tokens) | 共享设计令牌（色板、语法高亮色、字体排印、间距/圆角/密度度量与阴影），默认零外部依赖，可选 `serde` |
| `nyui-lite` | [`crates/nyui-lite`](crates/nyui-lite) | 无 GPUI 依赖的 Windows 轻量窗口渲染与布局引擎，基于 Direct2D 软件目标、DirectWrite 与 WIC |
| `nyui-win32` | [`crates/nyui-win32`](crates/nyui-win32) | Windows 原生外壳基础层（Per-Monitor V2 DPI、单实例互斥与唤醒、系统托盘、分层窗口 `WindowSurface`） |
| `nyui-gallery` | [`crates/nyui-gallery`](crates/nyui-gallery) | 交互式组件画廊，覆盖 9 个组件与主题演示页，支持实时切换主题/密度/动效与首帧烟测 |

## 快速开始

### 环境要求

- **操作系统**：Windows 10 / Windows 11
- **Rust 工具链**：支持 Rust 2024 Edition 与 Cargo Resolver 3（Rust 1.85+）；运行代码格式检查需安装 `nightly` 工具链

### 添加依赖

桌面应用只需依赖 `nyui`（可通过工作区路径或 Git 引入）：

```toml
[dependencies]
nyui = { path = "../NyUI/crates/nyui" }
# 如需单实例、托盘、透明标题栏、窗口位置持久化：
# nyui = { path = "../NyUI/crates/nyui", features = ["windows-shell", "serde"] }
```

仅需轻量常驻浮窗的后台进程可直接依赖 `nyui-lite`（不会引入 GPUI）：

```toml
[dependencies]
nyui-lite = { path = "../NyUI/crates/nyui-lite" }
```

#### `nyui` Cargo Features

| Feature | 默认启用 | 说明 |
| --- | :---: | --- |
| `mouse-navigation` | 是 | 启用鼠标侧键导航（`MouseNavigation`、`NavigationHistory`、`webview_navigation`） |
| `windows-shell` | 否 | 启用 Windows 桌面外壳模块 `nyui::windows_shell`（单实例、窗口位置恢复、托盘、标题栏） |
| `serde` | 否 | 为 `SavedPlacement` 及 `nyui-tokens` 令牌结构启用序列化与反序列化 |
| `gpui-fast` | 否 | 启用底层 `gpui-kit/gpui-fast` 内核 |
| `test-support` | 否 | 透传 `gpui-kit/test-support`，用于无头或隐藏窗口验证 |

> [!IMPORTANT]
> 请始终通过 `nyui::gpui`（或 `nyui::prelude::*`）访问 GPUI，而不是在业务包中直接混用不同版本的 GPUI。若启用 `gpui-fast`，业务包及其他 GPUI 扩展也需选用同一内核。

### 最小桌面应用

完整代码见 [`examples/minimal_app.rs`](examples/minimal_app.rs)。在创建首个窗口前调用 `nyui::init`，再通过 `open_window` 打开由 `Root` 与 `NyOverlayPlugin` 接管的窗口：

```rust
use nyui::prelude::*;

struct Demo {
    name: Entity<InputState>,
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = ThemeManager::current(cx);
        let target = ThemeManager::target(cx);
        let label = if target == "dark".into() { "深色" } else { "亮色" };

        let menu = SelectMenu::single("themes", target, |id, _, cx| {
            ThemeManager::switch_to(id, cx).unwrap();
        })
        .option("day", "亮色", "light".into())
        .option("night", "深色", "dark".into());

        let open = Button::new("open")
            .label("预览")
            .on_click(cx.listener(|this, _, window, cx| {
                let name = this.name.clone();
                open_dialog(window, cx, move |_, cx| {
                    Dialog::new("preview", "工作区名称")
                        .body(name.read(cx).value())
                        .action(
                            Button::new("ok")
                                .label("确定")
                                .on_click(|_, window, cx| close_dialog(window, cx)),
                        )
                });
            }));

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
    }
}

fn main() {
    gpui::application().with_assets(CompositeAssets::builtin()).run(|cx| {
        init(UiConfig::default(), cx).unwrap();
        open_window(WindowOptions::default(), cx, |window, cx| {
            cx.new(|cx| Demo {
                name: cx.new(|cx| InputState::new(window, cx).placeholder("工作区名称")),
            })
        })
        .detach_and_log_err(cx);
    });
}
```

### 自定义主题与令牌共享

使用 `ThemeBuilder` 定义品牌主题、圆角与密度，并可通过 `ThemeDefinition::to_tokens()` / `ThemeBuilder::from_tokens(&tokens)` 在桌面窗口和 `nyui-lite` 之间同步主题令牌：

```rust
use nyui::prelude::*;

let theme = ThemeBuilder::light("teal")
    .accent(rgb(0x087C68))
    .radius(px(7.))
    .density(Density::Compact)
    .build();
let config = UiConfig::with_theme(theme);
```

## 组件与能力概览

### 桌面组件（`nyui`）

| 分类 | 组件 / API |
| --- | --- |
| 布局与容器 | `Card`、`Section`、`SettingRow`、`Divider`、`EmptyState`、`ScrollArea`、`SplitPane` |
| 导航与结构 | `NavList`、`NavigationItem`、`Tabs`、`Segmented`、`MouseNavigation`、`NavigationHistory`、`webview_navigation` |
| 按钮与输入 | `Button`、`Toggle`（开关 / 复选框）、`TextInput`、`TextArea`、`FormField`、`CodeEditor` / `CodeDocument`、`Slider`、`NumberSlider`、`Select` / `SelectMenu`、`ColorPicker`、`KeyRecorder` |
| 反馈与浮层 | `Dialog`（`open_dialog` / `push_dialog` / `confirm`）、`Sheet`、`Toast`（`show_toast` / `dismiss_toast`）、`InlineNotice`、`ProgressBar`、`Badge`、`StatusDot`、`ContextMenu`、`HighlightEffect`、`Ripple`、`guard_layers` |
| Windows 桌面外壳 | `windows_shell::instance`（单实例与唤醒）、`placement`（位置捕获与跨屏恢复）、`tray`（系统托盘与隐藏弹出菜单）、`titlebar`（透明无边框标题栏） |

### 轻量窗口（`nyui-lite`）

- **声明式 DIP 布局与绘制**：提供 `Node::row()`、`column()`、`wrap()`、`overlay()`、`canvas()` 与 `Text`，支持 `Length::Fill(weight)`、`Length::FillLine { min_width }`、悬停/按下态样式、图片预解码与自定义绘图指令。
- **内置常用微件原语**：`flyout_shell`、`card`、`well`、`pill`、`badge`、`progress_bar`、`battery_glyph`、`divider_h`、`divider_v`。
- **四种开箱即用窗口预设**：
  - `TrayFlyout`：锚定系统托盘图标的悬停/弹出面板，带悬停桥接宽限期与托盘事件协同。
  - `ScreenOsd`：点击穿透的屏幕提示浮层，支持自动隐藏与淡出动画。
  - `FloatingWidget`：支持拖拽手柄、屏幕边缘吸附与位置回报的桌面悬浮窗。
  - `DockedBar`：贴靠任务栏或指定宿主窗口边缘的信息栏，支持独立贴靠或分层子窗口嵌入模式。

## 运行示例与调试

以下命令行示例均在 PowerShell (`pwsh`) 下运行。

### 桌面示例与组件画廊

```powershell
# 运行最小应用示例
cargo run --locked --example minimal_app

# 运行交互式组件画廊（包含 9 个主题与组件页，并可一键启动轻量四窗口演示）
cargo run --locked -p nyui-gallery
```

### 轻量窗口演示与基准测试

```powershell
# 启动四窗口演示（托盘浮窗、屏幕 OSD、悬浮微件、任务栏贴靠栏）
cargo run -p nyui-lite --no-default-features --release --locked --example lite_showcase

# 轻量四窗口烟测
cargo run -p nyui-lite --no-default-features --release --locked --example lite_showcase -- --smoke

# 布局、绘制与像素读回基准计时（96 / 120 DPI）
cargo run -p nyui-lite --no-default-features --release --locked --example lite_showcase -- --bench
```

### 布局线框调试

```powershell
$env:NYUI_DEBUG_LAYOUT = "1"
try { cargo run --locked -p nyui-gallery } finally { Remove-Item Env:NYUI_DEBUG_LAYOUT }
```

> [!TIP]
> `NYUI_DEBUG_LAYOUT=1` 同时作用于桌面端（`nyui`）和轻量窗口（`nyui-lite`），Debug 与 Release 构建均可直接使用，修改环境变量后重启程序即可生效，无需重新编译。

## 验证与测试

在工作区根目录运行以下命令完成单元测试、代码风格、Clippy 与画廊首帧烟测：

```powershell
# 默认特性与全特性单元测试
cargo test --workspace --locked
cargo test --workspace --locked --features windows-shell,serde

# 格式与静态检查
cargo +nightly fmt --all --check
cargo clippy --workspace --all-targets --locked --features windows-shell,serde -- -D warnings

# Gallery 首帧渲染烟测
$env:NYUI_GALLERY_SMOKE = "1"
try { cargo run --locked -p nyui-gallery } finally { Remove-Item Env:NYUI_GALLERY_SMOKE }
```

> [!NOTE]
> `nyui-gallery` 启用了 `test-support` 特性，运行首帧烟测时会在隐藏窗口下读回 D3D11 渲染帧并校验窗口尺寸与非纯色输出。

## 延伸阅读

- [架构与接入指南](docs/architecture.md) — 启动流程、鼠标侧键与 WebView2 接入、弹窗栈与通知策略、主题过渡细节、Windows 桌面外壳与 `nyui-lite` 渲染原理的完整说明
- [最小桌面示例](examples/minimal_app.rs) — 主题切换、表单输入与弹窗的最简用法
- [轻量四窗口演示](examples/lite_showcase.rs) — Win32 消息循环集成与四大预设演示（布局代码见 [`examples/lite_showcase/demo.rs`](examples/lite_showcase/demo.rs)）
- [组件画廊源码](crates/nyui-gallery/src/app.rs) — 全量组件、主题与交互组合参考
