# nsh-components

面向 [NSH](https://github.com/longbridge/nsh)（0.10.1）的跨平台 Rust 组件库，定位为 [nsh-longbridge](https://github.com/longbridge/nsh-longbridge) 的薄封装与移动端原生扩展层：

- **样式与动效底座**：完整接入 `nsh-longbridge` 的全部 56 个标准组件（`Button`、`Dialog`、`Sheet`、`Select`、`DataTable`、`Command`、`Tree`、`Toaster`、`ResizablePanelGroup`、`Stepper` 等），沿用其语义令牌、交互动效与设计规范，不重复造轮子。
- **核心原生与扩展能力**：在 `nsh-longbridge` 之外提供 6 项专属组件/预设，以及移动端原生控件扩展：
  - `NativeList`：iOS `UITableViewController` 分组列表（支持分组标题菜单、导航高亮联动、编辑多选、上下文菜单、Switch/Picker/Input 与 **ColorPicker 颜色行**），Android/桌面使用遵循 `nsh-longbridge` 风格的分段分组实现。
  - `NativeDialog`：直接暴露 NSH 底层 `nsh_base::alert_dialog()`（iOS `UIAlertController` / Android `AlertDialog` 与 ActionSheet）。
  - `GlassEffect`：封装 iOS 26 液态玻璃（`UIGlassEffect`）能力检测与低版本卡片降级。
  - `ColorPicker`：基于 `nsh_base::color_picker` 与 `nsh-longbridge` 主题令牌构建，支持与 `NativeList` 颜色行无缝联动。
  - `Link`：基于 `nsh_base::link()` 的轻量主题超链接。
  - `SearchField`：基于 `nsh-longbridge::InputGroup` 的搜索框预设函数。
  - 移动端原生扩展：`system_button`（含 iOS 26 Glass / ProminentGlass）、`system_switch`、`system_slider`、`native_select`（iOS Dropdown/Wheel/Sheet、Android Dropdown/Dialog，桌面自动回退 `nsh-longbridge::Select`）、`NativeSheet` / `native_sheet()`（iOS 原生 `PageSheet`/`FormSheet`，非 iOS 自动回退通用 `nsh-longbridge::Sheet`），以及预留用于后续对标 Burnt 的原生 Toast 接口（`native_toast_banner`）。

启用 `gallery` 后，通过 `gallery::home()` 挂载基于 NSH 原生 `nav_stack` + `NativeList` 构建的 63 项组件目录（含调试首页、组件总览、主题切换与关于页），或用 `gallery::page("native-list")` 单独嵌入单页。主题支持 9 个预设和自定义 RGB 主色，使用 `theme::from_seed(0x2563eb).over(&base)` 保留宿主其他令牌。各平台验证情况见[进度与验收](docs/status.md)。TSX 接口留待 Rust API 稳定后统一设计。

## 运行示例

[Gallery 示例应用](examples/gallery/src/lib.rs) 使用自有 Xcode 和 Gradle 工程，通过相对路径依赖主库，启用 `gallery` 和 `full`。可嵌入的[示例页面](src/gallery/mod.rs) 随主库发布，应用及原生工程只保留在仓库内。

准备 Rust nightly、NSH CLI 0.10.1、支持模板 3 和 native 协议 2 的 [nsh-build](https://github.com/houtusoft/nsh-build) 及平台 SDK。在仓库根目录检查环境，再选择目标平台运行：

```sh
nsh-build --project-root examples/gallery doctor
nsh-build --project-root examples/gallery dev ios
nsh-build --project-root examples/gallery dev android
```

在列表中选择设备，确认后会编译、安装并启动 Debug 应用。按 `q` 取消。iPhone 真机可在 `examples/gallery/platform/ios/Local.xcconfig` 中设置 `DEVELOPMENT_TEAM = 你的团队ID`，该文件由 Git 忽略。签名与桌面运行方式见[开发指南](docs/development.md)。

## 在 Rust 应用中使用

假设应用根目录与本仓库目录相邻，在现有 NSH 应用的 `Cargo.toml` 依赖表中添加：

```toml
[dependencies]
nsh-components = { path = "../nsh-components" }
```

通过 `nsh_components::longbridge`、`nsh_components::base` 和 `nsh_components::core` 访问上游 API；通过 `nsh_components::ui` 统一使用全部 `nsh-longbridge` 组件以及本库提供的原生/扩展能力；`theme` 沿用 NSH 的全局/作用域主题设置，无需强制 Provider。

```rust
use nsh_components::{core::prelude::*, theme::theme, ui};

pub fn greeting() -> impl IntoElement {
    view()
        .gap_3()
        .child(text("你好，NSH").text_color(move || theme().primary))
        .child(ui::button().child("开始使用"))
}
```

要嵌入示例首页，给同一依赖加上 `features = ["gallery"]`，然后在已有页面里渲染 `nsh_components::gallery::home()`。

若业务 App 支持应用内独立切换深浅色，且希望移动端冷启动与屏幕旋转不闪白（宿主只需按平台规范保留自身静态启动屏底色配置，无需改动任何 Swift/ObjC/Java/Kotlin 入口代码），可直接调用纯 Rust 启动外观 API 与跨平台根窗口壳：

```rust
use nsh_components::{core::prelude::*, theme, ui};

#[native_module("my-app")]
fn native(registry: &mut Registry) {
    theme::install_launch_appearance(theme::LaunchAppearanceOptions::default());
    registry.register::<App>();
}

#[component]
pub fn App() -> impl IntoElement {
    ui::app_window("main", "My App", || {
        // 切换深浅色时调用 `theme::set_appearance(theme::Appearance::Dark)` 即可同步移动端启动外观
        view().flex_1()
    })
}
```

### NativeList 分组标题菜单

`ListSection::header_menu` 在标题右侧显示单选菜单。iOS 原生列表使用 UIKit 的 `UIButton` 和 `UIMenu`，共享列表使用 `DropdownMenu`。分组的 `.menu()` 仍用于行长按菜单，两者可以同时设置。

```rust
use nsh_components::ui::{ListRow, ListSection};

let workspace = ListSection::new("workspace", "工作区")
    .header_menu("排序方式", &["默认顺序", "成员优先"], "默认顺序")
    .row(ListRow::new("nav", "导航").navigation())
    .row(ListRow::new("members", "成员").navigation());
```

选择后，`native_list` 的回调收到分组 ID 和 `ListAction::HeaderMenu(选项文本)`。调用方更新该分组的 `header_menu.selected` 和行顺序。行 ID 保持不变，编辑选中状态随行保留。空选项列表隐藏菜单，禁用列表时菜单也会禁用。当前支持单选菜单，尚不支持在原生表头嵌入任意 NSH 视图。

| Cargo feature | 作用 |
| --- | --- |
| 默认 | 导出全部 `nsh-longbridge` 组件与移动端原生扩展，关闭示例模块 |
| `gallery` | 编译可嵌入的 63 项组件示例目录与页面 |
| `full` | 开启下列 7 项上游能力，独立于 `gallery` |
| `editor`、`rich-editor`、`term`、`plot`、`highlight`、`emoji-picker`、`math` | 按需转发至 `nsh-base` |

只发布一个库包。可选示例源码随库分发，默认不编译。独立应用和协作工具不进入库包。

## 开发

- [项目结构](docs/structure.md) 介绍模块职责、依赖方向和发布范围。
- [开发指南](docs/development.md) 提供构建命令、测试方法和新增组件的步骤。
- [进度与验收](docs/status.md) 区分已经能用的入口、平台验证结果与后续组件任务。
- [完整设计](docs/superpowers/specs/2026-12-17-nsh-components-design.md) 记录主题、组件范围、原生适配和 TSX 路线。
- [协作规范](AGENTS.md) 和 [设计与计划索引](docs/superpowers/README.md) 供维护者查阅。

## 许可

[MIT](LICENSE)。仓库内的 Superpowers-ZH 使用[独立的 MIT 许可](.agents/skills/LICENSE.superpowers-zh)。
