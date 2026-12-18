# Select 单选

在 NSH 组件作用域内创建受控值。选项用唯一的字符串 ID 标识，回调只提交用户选择的不同值。宿主可以忽略请求，或通过更新 Signal 写入值。设为 None 清空并显示占位文字。程序回写不发出选择事件。

```rust
use nsh_components::{core::prelude::*, ui};

pub fn appearance() -> impl IntoElement {
    let selected = signal(None::<SharedString>);
    ui::select(vec![
        ui::SelectItem::new("light", "浅色").group("主题"),
        ui::SelectItem::new("dark", "深色").group("主题"),
    ])
    .mode(ui::SelectMode::Auto)
    .placeholder("选择主题")
    .native_trigger(true)
    .bind(move || selected.get(), move |id| selected.set(Some(id)))
}
```

| SelectMode | iOS | Android | 桌面 |
| --- | --- | --- | --- |
| Auto | Dropdown | Dropdown | Basic |
| Basic | NSH Select | NSH Select | NSH Select |
| Dropdown | UIButton + UIMenu | PopupMenu | Basic |
| Sheet | UIKit PageSheet 分组列表 | NSH Sheet | NSH Sheet |
| Wheel | PageSheet 中的 UIPickerView | Basic | Basic |
| Dialog | Basic | AlertDialog 单选列表 | Basic |

通过 resolved() 获取当前编译目标采用的模式。unsupported_reason() 说明显式请求的模式为何回退。触发器独立于弹出方式，默认显示共享样式，trigger(element) 可指定内容，外层处理点击。移动端 native_trigger(true) 优先显示系统按钮。桌面保留共享触发器。

连续相同 group 的条目在共享面板中归组。Android 原生菜单和对话框将组名并入标签，iOS Sheet 使用副标题。Wheel 只显示选项文字，点完成才提交。Wheel 与 Android Dialog 过滤禁用项，其余模式保留不可选的条目。全部禁用或空列表时触发器不可用。

启用 gallery 后打开 gallery::page("select")。六组示例涵盖自定义色块、系统按钮、共享和原生弹层、空值、分组及禁用状态。桌面通过 Tab 聚焦 Basic，方向键选项移动，Enter 提交，Esc 取消。运行 `cargo test --features gallery --test selection` 验证示例初值、回退、共享 Sheet 点击和三个桌面环境下的键盘交互。移动端还需核验原生菜单定位、滚轮取消、按返回键、切换主题及关闭页面后再次进入。
