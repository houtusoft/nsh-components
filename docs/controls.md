# 开关、滑块与按钮

共享版通过 `ui::switch()`、`ui::slider()`、`ui::button()` 返回带样式的 NSH Builder。需要无样式版本时使用 `base`。开关由调用方保存布尔值，`ui::switch().size(ui::Size::Sm)` 可改变尺寸。滑块接受 `SliderValue::Single` 和 `SliderValue::Range`，支持受控值、初始值、键盘调节和结束回调。按钮加载期间同时设置 `busy` 和 `disabled`。

| 公开入口 | iOS | Android | 桌面 |
| --- | --- | --- | --- |
| system_switch、system_switch_with_style、system_switch_with_haptics | UISwitch | android.widget.Switch | 共享开关 |
| system_slider、system_slider_with_haptics | UISlider | SeekBar | 共享滑块 |
| system_button、system_button_with_size | UIButton | android.widget.Button | 共享按钮 |

Android 的 `system_switch` 默认使用 `AndroidSwitchStyle::Capsule`，白色滑块配胶囊轨道。`ui::system_switch_with_style("同步", move || enabled.get(), false, ui::AndroidSwitchStyle::Compact, move |next| enabled.set(next))` 使用较窄的轨道，开启时主色覆盖整个轨道。两种外观都由 android.widget.Switch 处理滑动和状态切换。拖动、回弹和程序切换时，轨道颜色按系统滑块的实际位置在灰色与主题主色间插值。iOS 与桌面忽略此参数。

iOS 点击原生开关旁的标签时默认提供一次选择触感，直接拨动 UISwitch 时通常由系统提供反馈。调用 `ui::system_switch_with_haptics("同步", move || enabled.get(), false, ui::AndroidSwitchStyle::default(), false, move |on| enabled.set(on))` 可关闭 iOS 标签、旧机型开关和 Android 开关及标签的附加反馈。禁用的开关和标签均不响应。

### 手动触感

在 NSH 组件的事件回调中使用 `nsh_components::haptics`，也可通过 `ui::haptics` 访问。所有入口都会自动应用下方的旧机型策略。Android 通过 NSH 请求系统反馈，桌面端不执行震动。

| 方法 | 用途 |
| --- | --- |
| `haptics::button()` | 普通点击，与 `ui::button_with_haptics(true)` 一致 |
| `haptics::selection()` | 开关、选项切换或单次刻度反馈 |
| `haptics::impact(haptics::HapticImpact::Light)` | 指定力度，可选 Light、Medium、Heavy、Soft、Rigid |
| `haptics::success()`、`warning()`、`error()` | 三种通知，与原生 Toast 同步 |
| `haptics::play(feedback)` | 传入已有的 NSH `Haptic` 值 |
| `haptics::slider()` | 创建默认档距为 1 的滑块反馈记录 |

普通按钮默认关闭触感。需要在业务判断通过后再震动，或使用原生按钮时，可以手动调用。已开启自动反馈的组件不要再对同一次操作手动触发。

```rust
use nsh_components::{haptics, ui};

let submit = ui::button()
    .on_press(|_: &_| haptics::button())
    .child("确认");
let native = ui::system_button("确认", ui::SystemButtonStyle::Standard, false, haptics::button);
```

`ui::slider()` 已经分档限流。自定义控件应在构建时为每个滑块创建一次记录，在数值变化回调里调用 `tick(value)`，结束或取消时调用 `reset()`。单值传 `f64`，区间可传 `(f64, f64)` 或 `SliderValue`。首次变化立即反馈，之后跨档且间隔至少 50 毫秒才反馈。限流不会延迟数值更新。下面演示手动接入时关闭内置触感，档距设为 5。

```rust
use nsh_components::{haptics, ui};

let ticks = haptics::SliderFeedback::new(ui::SliderHaptics::Interval(5.));
let end = ticks.clone();
let slider = ui::slider_with_haptics(ui::SliderHaptics::Off)
    .on_change(move |v: &ui::SliderValue| ticks.tick(*v))
    .on_change_end(move |_: &ui::SliderValue| end.reset());
```

### 旧款 iPhone 的触感

运行 iOS 15 的 iPhone 6s、6s Plus 和第一代 SE 通过 AudioToolbox 尝试播放短反馈。iPhone 7 和 7 Plus 即使运行 iOS 15 也保留 UIKit 的反馈。其他机型、模拟器和无法识别的设备沿用原路径。检测结果在进程内缓存。

- 选择、轻触和柔和反馈使用 `1519`，包括开关、滑块、开启触感的按钮与选项卡。旧机型的系统滑块跨档后至少间隔 50 毫秒才再次反馈，数值更新不受限。
- 中等、重、刚性反馈与通用通知使用 `1520`。iPhone 6s Plus 上的 Basic 和原生 Toast 单独使用轻档 `1519`，其余两款旧机型的 Toast 保留 `1520`。这两个系统 ID 没有公开的兼容性保证，设备可能没有响应，尤其是第一代 SE。
- 组件原有的关闭选项仍然生效。直接调用上游 NSH 的触感接口时沿用上游行为。库通过 `package.metadata.nsh.ios.linkerArgs` 为 Xcode 声明 AudioToolbox。

### 控件交互

移动端 `ui::toggle_group()` 对单选、多选和取消选择的变更请求提供一次触感。使用 `ui::toggle_group_with_haptics(false)` 关闭，仍可照常绑定 `.on_change(...)`。

Android 两种外观的系统开关默认使用系统选择触感，遵循设备的触觉反馈设置。点击开关、拖动切换或点击标签时反馈一次。初始化和程序回写不会触发反馈。

系统开关与滑块接收读取当前值的闭包及变更回调。即使宿主拒绝新值，事件序号也会触发原生属性回写。Android 只处理用户发出的进度事件，布尔值回写期间屏蔽同步监听通知。iOS 在卸载时移除 UIAction，Android 释放 NSH Proxy。

系统滑块为 0 到 100 的横向单值控件，步长为 0 表示连续，Android 精度为 0.01。区间、竖向或需要结束回调时使用共享滑块。系统按钮在 iOS 默认（`Standard`）使用无背景纯文字 `plainButtonConfiguration`，另提供实心 `Filled`；`Glass` 与 `ProminentGlass` 仅在 iOS 26 及以上生效，iOS 26 以下 `Glass` 默认回退为纯文字、`ProminentGlass` 回退为 `Filled`。可选 SF Symbol 仅在 UIKit 上显示。原生控件的标签、禁用参数和按钮配置在创建时传入。

移动端 `system_slider` 默认开启 `SliderHaptics::Auto`。连续滑块的触感档距为 1，步进滑块使用步长且档距至少为 1。只有用户操作使数值跨档时才触发，一次变化跨过多档也只触发一次。外部设值不会触发。iOS 使用 Selection，Android 14 起使用 SEGMENT_FREQUENT_TICK，旧版使用 CLOCK_TICK。实际震感受设备和系统设置影响。

例如 `ui::system_slider_with_haptics("音量", move || volume.get(), 5., false, ui::SliderHaptics::Interval(10.), move |v| volume.set(v))` 每次调节 5，每跨 10 反馈一次。传入 `SliderHaptics::Off` 可关闭组件附加的反馈。

共享控件沿用上游 Builder，iOS 和 Android 默认调用系统选择触感。开关在用户触发变更时反馈，滑块在一次操作的首次值变化时反馈，之后按数值分档，默认档距为 1。同一次拖动中相邻反馈至少间隔 50 毫秒，跨过多档只反馈一次。区间两端都有效。程序设值不会触发，桌面端不附加触感。

```rust
let silent_switch = ui::switch_with_haptics(false);
let silent_slider = ui::slider_with_haptics(ui::SliderHaptics::Off);
let stepped = ui::slider_with_haptics(ui::SliderHaptics::Interval(5.)).step(1.);
```

Android 的 `system_button` 由 `android.widget.Button` 处理点击、焦点和禁用。所有样式均使用主题主色胶囊、主色前景文字和圆角水波纹，自定义尺寸使用 `system_button_with_size`。

启用 gallery 后可通过 `gallery::page("switch")`、`gallery::page("slider")` 和 `gallery::page("button")` 打开示例。运行 `cargo test --features gallery --test controls --test switch` 验证开关状态联动、拒绝写入、禁用、音量预设、键盘调节和保存计时。移动目标编译检查无法验证手势、原生外观、触感、屏幕阅读器或退出重进，需要另行在设备验收。
