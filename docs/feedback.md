# 进度与加载反馈

从 `nsh_components::ui` 调用下列构造器。示例页需要 `gallery`，组件本身默认可用。

| 页面 | 公开入口 | 行为 |
| --- | --- | --- |
| progress | `progress().value(...)`、`progress_percent(value, max)`、`indeterminate_progress()` | 复用 NSH Progress 的百分比与无障碍语义。上限无效或值为 NaN 时返回 0，未知进度的滑块往返移动。 |
| skeleton | `skeleton(SkeletonAnimation::Shimmer)` | 返回可设置宽高与圆角的 View。另有 Pulse 和 None。用 dynamic 切换占位与真实内容。 |
| spinner | `spinner()`、`spinner_with(size, color)` | 默认 24 pt，使用主题主色。用 label 描述任务，停止加载时从 dynamic 中移除。 |
| glass-effect | `glass_effect(GlassEffect::Regular, true)`、`ios_glass_available()` | NSH View 可继续设置圆角、染色和子元素。Clear 使用清透材质，None 去掉材质。 |

进度、骨架和旋转动画遵循系统减弱动态效果设置。滑块与扫光的定时器在所属作用域销毁时取消。示例使用同一份响应式状态更新进度标签和颜色。

iOS 通过 UIKit 类查询检测 UIGlassEffect，由 NSH 处理系统材质和交互。示例的工具栏按钮另用系统按钮入口。其他平台及旧版 iOS 使用主题卡片和边框。

在 Gallery 的 GlassEffect 页面切换到「搜索」，底部玻璃栏中的 `ui::search_field` 按标题、说明和标签过滤下方色卡。软键盘弹出时，搜索框右侧显示独立的圆形玻璃按钮。点它或按搜索键会收起键盘，保留查询和筛选结果。点框内的清除按钮可恢复全部色卡。搜索栏与滚动内容同级，使用 NSH 的 `mb_keyboard_plus(px(8.))` 跟随键盘。额外内边距只补足超出键盘高度的底部安全区。

切换到「键盘」后，点上方的输入框，底部工具栏随软键盘出现，可查看字符数、清空文字或收起键盘。工具栏使用键盘高度定位。如果系统在动画开始时报告高度归零，示例按系统动画时长的 85% 延后隐藏。重新弹起会取消上一次的隐藏任务。没有软键盘高度时不常驻工具栏。

运行 `cargo test --features gallery --test feedback` 检查进度、占位、暂停恢复、工具栏切换、搜索过滤和键盘高度变化。原生动画、材质和触摸手势另在移动设备或模拟器上检查。
