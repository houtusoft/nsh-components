# 展示组件

这 11 个页面使用共享 Rust Builder，iOS、Android、macOS、Windows 和 Linux 使用同一套布局。组件从当前 NSH 界面读取主题，不需要注册原生控件。示例页需要 gallery 功能，可通过 `gallery::page("badge")` 单独挂载。

| 页面 | ui 入口 | 参考场景 |
| --- | --- | --- |
| alert | alert | 行内提示、五种语义色、刷新、重试、关闭和恢复、自定义加载指示器 |
| avatar | avatar | 沿用 AvatarElement 的图片加载、回退插槽与名称，支持文字、图标、重叠和在线状态 |
| badge | badge、badge_mark、badge_dot | 保留锚点，四角定位数量、文字、图标或状态点。隐藏时仅移除角标 |
| card | card | 依次追加标题、正文、操作区，示例展示并排、横向和背景图布局 |
| chip | chip | 四种样式，按顺序追加图标、状态点、文字和尾部内容 |
| icon | icon | DisplayIcon 的内联 SVG 使用 currentColor，可指定尺寸和颜色 |
| separator | separator、vertical_separator | 水平和垂直分隔，分别覆盖高度和宽度可调整粗细 |
| surface | surface | SurfaceLevel 提供默认、次级、第三级和透明背景 |
| text | text、typography | 保留上游 text，TextKind 提供标题、正文和代码的字号、字重及行高 |
| link | link | LinkElement 保留 href、on_press、disabled 与键盘激活 |
| close-button | close_button、close_button_with | 默认关闭图标和可访问名称，可替换为返回或清除等操作 |

`DisplayTone` 通过 primary、foreground 和 destructive 读取强调、中性和危险色。success 与 warning 优先使用宿主同名颜色令牌，未定义时使用内置明暗色。自定义强调色需同时提供 primary_foreground。主题读取应放在样式绑定闭包中。

```rust
use nsh_components::{core::prelude::*, ui};

pub fn member() -> impl IntoElement {
    ui::badge(
        ui::avatar().name("林青").fallback(ui::text("LQ")),
        ui::badge_dot(ui::BadgeCorner::BottomRight, ui::DisplayTone::Success)
            .right(px(0.)).bottom(px(0.)).label("在线"),
    )
}
```

示例的头像和卡片沿用参考页的 HeroUI CDN 地址。图片加载需要网络，头像加载失败显示回退内容，背景图片卡片保留深色底。外部网址由宿主的 openUrl 权限与系统处理。示例中调用的触感反馈仅在平台支持时生效。

## 验证

`cargo test --features gallery --test display` 覆盖公开类型、11 页挂载、提示和卡片操作、隐藏角标后继续计数、链接和关闭按钮。NSH Headless 在 macOS、Windows、Linux 环境参数下验证 Tab、Enter、空格、禁用链接和 320 点窄屏滚动至角标页末项。实际窗口、屏幕阅读器、网络图片、外部浏览器、系统触感反馈及移动设备需另行验证。
