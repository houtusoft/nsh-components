# nsh-components

面向 [NSH](https://github.com/longbridge/nsh) 的跨平台 Rust 组件库。目标是让同一份 Rust 页面在 iOS 使用合适的 UIKit 控件，在 Android 和桌面上保持一致的组件语义，并让应用随时可以直接调用 NSH 原有 API。

**当前阶段为可构建的工程骨架。** 已提供 NSH 原始 API 入口、主题访问、少量透传构造函数，以及一个展示主题绑定和点击计数的可嵌入首页。完整样式、原生控件、主色生成和 50 个参考示例仍在规划中。可选 TSX API 安排在 Rust 组件及跨平台测试稳定之后。

## 运行示例

[Gallery 示例应用](examples/gallery/src/lib.rs) 使用自有 Xcode 和 Gradle 工程，通过相对路径依赖主库，启用 `gallery` 和 `full`。可嵌入的[示例页面](src/gallery/mod.rs) 随主库发布，应用及原生工程只保留在仓库内。

准备 Rust nightly、NSH CLI 0.9.0、支持模板 3 和 native 协议 2 的 [nsh_build](https://github.com/luoluoqixi/nsh_build) 及平台 SDK。在仓库根目录检查环境，再选择目标平台运行。

```sh
nsh_build --project-root examples/gallery doctor
nsh_build --project-root examples/gallery dev ios
nsh_build --project-root examples/gallery dev android
```

在列表中选择设备，确认后会编译、安装并启动 Debug 应用。按 `q` 取消。iPhone 真机可在 `examples/gallery/platform/ios/Local.xcconfig` 中设置 `DEVELOPMENT_TEAM = 你的团队ID`，该文件由 Git 忽略。签名与桌面运行方式见[开发指南](docs/development.md)。

## 在 Rust 应用中使用

假设应用根目录与本仓库目录相邻，且应用的 Cargo.toml 位于应用根目录，在现有 NSH 应用的依赖表中添加一行，路径以该清单为基准。

```toml
[dependencies]
nsh-components = { path = "../nsh-components" }
```

通过 `nsh_components::base` 和 `nsh_components::core` 访问当前构建启用的上游 API。`ui` 目前导出 `button`、`text`、`view`，`theme` 沿用 NSH 的主题设置。组件在 NSH 界面上下文中读取宿主主题，无需额外 Provider。

```rust
use nsh_components::{core::prelude::*, theme::theme, ui};

pub fn greeting() -> impl IntoElement {
    ui::text("你好，NSH").text_color(move || theme().primary)
}
```

要嵌入示例首页，给同一依赖加上 `features = ["gallery"]`，然后在已有页面里渲染 `nsh_components::gallery::home()`。

| Cargo feature | 作用 |
| --- | --- |
| 默认 | 保留基础 API，关闭示例模块 |
| `gallery` | 编译可嵌入的示例内容 |
| `full` | 开启下列 7 项上游能力，独立于 gallery |
| `editor`、`rich-editor`、`term`、`plot`、`highlight`、`emoji-picker`、`math` | 按需转发至 nsh-base |

只发布一个库包。可选示例源码随库分发，默认不编译。独立应用和协作工具不进入库包。

## 开发

- [项目结构](docs/structure.md) 介绍模块职责、依赖方向和发布范围。
- [开发指南](docs/development.md) 提供构建命令、测试方法和新增组件的步骤。
- [进度与验收](docs/status.md) 区分已经能用的入口、平台验证结果与后续组件任务。
- [完整设计](docs/superpowers/specs/2026-12-17-nsh-components-design.md) 记录主题、组件范围、原生适配和 TSX 路线。
- [协作规范](AGENTS.md) 和 [设计与计划索引](docs/superpowers/README.md) 供维护者查阅。

## 许可

[MIT](LICENSE)。仓库内的 Superpowers-ZH 使用[独立的 MIT 许可](.agents/skills/LICENSE.superpowers-zh)。
