# Select 单选

在 NSH 组件作用域内创建受控值。选项用唯一的字符串 ID 标识，回调只提交用户选择的不同值。宿主可以忽略请求，或通过更新 Signal 写入值。设为 None 清空并显示占位文字。程序回写不发出选择事件。

```rust
use nsh_components::{core::prelude::*, ui};

pub fn appearance() -> impl IntoElement {
    let selected = signal(None::<SharedString>);
    ui::native_select(vec![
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

通过 resolved() 获取当前编译目标采用的模式。unsupported_reason() 说明显式请求的模式为何回退。iOS 的 `Auto` 和 `Dropdown` 默认用右对齐的 UIKit 文本按钮，菜单锚定尾部箭头。iOS 26 展开时由 UIKit 隐藏触发器，取消或选择后恢复。`trigger(element)` 可自定义内容，原生菜单会将自定义触发器作为预览。移动端 `native_trigger(true)` 优先使用带背景的系统按钮。桌面端沿用共享触发器。

`NativeSelect` 支持轻点和长按触发器。iOS 下拉菜单由 UIButton 处理按住和滑动选取，Wheel 和 Sheet 在长按时打开面板。Android 的 PopupMenu 与 Dialog 也可长按打开。Basic 和共享 Sheet 在手指移出容差范围、触摸取消或多指操作时放弃长按。展开本身不提交值。Gallery 的标准 Select 和嵌套弹窗也接入了共享长按处理。直接使用上游 `ui::select()` 时保留其原有行为。

连续相同 group 的条目在共享面板中归组。Android 原生菜单和对话框将组名并入标签，iOS Sheet 使用副标题。Wheel 只显示选项文字，点完成才提交。Wheel 与 Android Dialog 过滤禁用项，其余模式保留不可选的条目。全部禁用或空列表时触发器不可用。

启用 gallery 后打开 gallery::page("select")。示例涵盖标准选择器、自动模式、Sheet、Wheel、空值、分组及禁用状态。桌面通过 Tab 聚焦 Basic，方向键选项移动，Enter 提交，Esc 取消。运行 `cargo test --features gallery --test selection` 验证示例初值、回退、共享 Sheet 点击和三个桌面环境下的键盘交互。移动端还需核验原生菜单定位、滚轮取消、按返回键、切换主题及关闭页面后再次进入。
