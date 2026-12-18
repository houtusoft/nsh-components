# 进度与加载反馈

从 `nsh_components::ui` 调用下列构造器。示例页需要 `gallery`，组件本身默认可用。

| 页面 | 公开入口 | 行为 |
| --- | --- | --- |
| progress | `progress().value(...)`、`progress_percent(value, max)`、`indeterminate_progress()` | 复用 NSH Progress 的百分比与无障碍语义。上限无效或值为 NaN 时返回 0，未知进度的滑块往返移动。 |
| skeleton | `skeleton(SkeletonAnimation::Shimmer)` | 返回可设置宽高与圆角的 View。另有 Pulse 和 None。用 dynamic 切换占位与真实内容。 |
| spinner | `spinner()`、`spinner_with(size, color)` | 默认 24 pt，使用主题主色。用 label 描述任务，停止加载时从 dynamic 中移除。 |
| glass-effect | `glass_effect(GlassEffect::Regular, true)`、`ios_glass_available()` | NSH View 可继续设置圆角、染色和子元素。Clear 使用清透材质，None 去掉材质。 |

进度、骨架和旋转动画遵循系统减弱动态效果设置。滑块与扫光的定时器在所属作用域销毁时取消。示例使用同一份响应式状态更新进度标签和颜色。

iOS 通过 UIKit 类查询检测 UIGlassEffect，由 NSH 处理系统材质和交互。示例的工具栏按钮另用系统按钮入口。其他平台及旧版 iOS 使用主题卡片和边框。七种预览与设置列表独立布局，桌面编辑模式直接显示工具栏，移动端根据键盘高度显示。组合容器展示独立按钮间距，未使用 UIKit 融合容器。浅深色与过渡控制针对表面颜色，未实现 UIKit 材质之间的插值或单独覆盖系统界面外观。

运行 `cargo test --features gallery --test feedback` 检查进度、占位、暂停恢复和工具栏切换。无界面测试不覆盖真实动画帧、键盘避让、原生材质、窄屏布局和设备上的触摸反馈。
