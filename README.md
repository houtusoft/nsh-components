# nsh-components

面向 [NSH](https://github.com/longbridge/nsh) 的跨平台 Rust 组件库。目标是让同一份 Rust 页面在 iOS 使用合适的 UIKit 控件，在 Android 和桌面上保持一致的组件语义，并让应用随时可以直接调用 NSH 原有 API。

**当前阶段为可构建的工程骨架。** 已提供 NSH 原始 API 入口、主题访问、少量透传构造函数，以及一个展示主题绑定和点击计数的可嵌入首页。完整样式、原生控件、主色生成和 50 个参考示例仍在规划中。可选 TSX API 安排在 Rust 组件及跨平台测试稳定之后。

## 运行示例

两个独立应用使用同一份 [Gallery](src/gallery/mod.rs)，通过相对路径依赖主库，均启用 `gallery` 和 `full`。应用标识不同，可分别安装对照。以下命令在仓库根目录执行。

| 示例 | 适用场景 | 构建方式 |
| --- | --- | --- |
| [examples/owned](examples/owned/src/lib.rs) | 真机选择、原生工程集成、IDE 调试 | [nsh_build](https://github.com/luoluoqixi/nsh_build) 和随应用维护的 Xcode、Gradle 工程 |
| [examples/standalone](examples/standalone/src/lib.rs) | 验证普通 Rust 应用只引入库即可使用 | 官方 NSH CLI，目录里没有 platform |

### 自有原生工程

准备 Rust nightly、NSH CLI 0.9.0、支持模板 3 和 native 协议 2 的 nsh_build 及平台 SDK。工程已初始化。

```sh
nsh_build --project-root examples/owned doctor
nsh_build --project-root examples/owned dev ios
```

在列表中选择 iPhone 或模拟器，确认后会编译、安装并启动 Debug 应用。按 `q` 取消。真机需要本机签名配置，详见[开发指南](docs/development.md)。Android 使用 `nsh_build --project-root examples/owned dev android`。

### 无自有原生工程

无需安装 nsh_build。任选一条命令生成应用描述、在桌面运行或在 iOS 模拟器运行。

```sh
(cd examples/standalone && nsh build)
(cd examples/standalone && nsh run)
(cd examples/standalone && nsh run --target ios)
```

NSH 0.9.0 的 iOS 运行命令只选择模拟器。需要选择 iPhone 真机时可以使用 owned，也可运行 `nsh_build --project-root examples/standalone dev ios --managed`。两套示例都不进入主库发布包。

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
