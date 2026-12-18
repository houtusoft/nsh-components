# 选择与调色

六个页面共用 Rust 和 NSH Builder，默认可用。嵌入示例需开启 gallery。iOS、Android 和桌面共用布局及状态，触感交给宿主的 Haptic::Selection。界面不写入宿主主题。

| key | ui 入口 | 交互 |
| --- | --- | --- |
| checkbox | checkbox | 订阅、禁用、错误、圆形指示器 |
| radio-group | radio_group、radio | 方向键移动并选择，纵向、横向和尾部指示器 |
| toggle | toggle | 粗体、收藏、图标、尺寸、禁用 |
| toggle-group | toggle_group、ChoiceMode | 方向键只移动焦点，空格或回车切换。支持多选、必选、连接及分离布局 |
| tag-group | tag_group、tag | 分类、尺寸、多选校验、移除与重置 |
| color-picker | color_picker、color_area、color_slider、color_swatch、hue_panel | 同页共享颜色，支持拖动、输入和色样选择 |

布尔构造器接收读取当前值的闭包，事件提交候选值。由调用方在 on_change 中决定是否回写。避免另外调用 checked 或 pressed 覆盖初始绑定，以保持样式与可访问性状态一致。

```rust
use nsh_components::{core::prelude::*, ui};

fn subscription() -> impl IntoElement {
    let selected = signal(false);
    ui::checkbox(move || selected.get())
        .on_change(move |next: &bool| selected.set(*next))
        .child(text("接收产品更新"))
}
```

ChoiceMode::Single 允许清空，Required 保留最后一项，Multiple 保持激活顺序。标签删除和空状态由宿主维护。颜色预览使用 NSH 的 HSB 表示 HSV，透明度由 Alpha 通道控制。12 个示例色阶从当前背景到主色在 Oklab 中插值。色相环和二维色相面板通过指针操作，键盘用户可用同页通道控件或颜色输入框修改同一颜色。

运行 `cargo test --features gallery --test choices` 验证状态切换、禁用、校验与颜色选择。Headless 环境不等同于实际系统窗口，触感、移动设备手势、系统读屏及真实桌面外观仍需实机检查。
