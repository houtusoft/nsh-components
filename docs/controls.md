# 开关、滑块与按钮

共享版通过 `ui::switch()`、`ui::slider()`、`ui::button()` 返回带样式的 NSH Builder。需要无样式版本时使用 `base`。开关由调用方保存布尔值，`switch_sized(ControlSize::Small)` 可改变尺寸。滑块接受 `SliderValue::Single` 和 `SliderValue::Range`，支持受控值、初始值、键盘调节和结束回调。按钮加载期间同时设置 `busy` 和 `disabled`。

| 公开入口 | iOS | Android | 桌面 |
| --- | --- | --- | --- |
| system_switch、system_switch_with_style | UISwitch | android.widget.Switch | 共享开关 |
| system_slider | UISlider | SeekBar | 共享滑块 |
| system_button、system_button_with_size | UIButton | android.widget.Button | 共享按钮 |

Android 的 `system_switch` 默认使用 `AndroidSwitchStyle::Capsule`，白色滑块配胶囊轨道。`ui::system_switch_with_style("同步", move || enabled.get(), false, ui::AndroidSwitchStyle::Compact, move |next| enabled.set(next))` 使用较窄的轨道，开启时主色覆盖整个轨道。两种外观都由 android.widget.Switch 处理滑动和状态切换。iOS 与桌面忽略此参数。

系统开关与滑块接收读取当前值的闭包及变更回调。即使宿主拒绝新值，事件序号也会触发原生属性回写。Android 只处理用户发出的进度事件，布尔值回写期间屏蔽同步监听通知。iOS 在卸载时移除 UIAction，Android 释放 NSH Proxy。

系统滑块为 0 到 100 的横向单值控件，步长为 0 表示连续，Android 精度为 0.01。区间、竖向或需要结束回调时使用共享滑块。系统按钮在 iOS 默认（`Standard`）使用无背景纯文字 `plainButtonConfiguration`，另提供实心 `Filled`；`Glass` 与 `ProminentGlass` 仅在 iOS 26 及以上生效，iOS 26 以下 `Glass` 默认回退为纯文字、`ProminentGlass` 回退为 `Filled`。可选 SF Symbol 仅在 UIKit 上显示。原生控件的标签、禁用参数和按钮配置在创建时传入。没有额外注入触感反馈。

启用 gallery 后可通过 `gallery::page("switch")`、`gallery::page("slider")` 和 `gallery::page("button")` 打开示例。运行 `cargo test --features gallery --test controls --test switch` 验证开关状态联动、拒绝写入、禁用、音量预设、键盘调节和保存计时。移动目标编译检查无法验证手势、原生外观、触感、屏幕阅读器或退出重进，需要另行在设备验收。
