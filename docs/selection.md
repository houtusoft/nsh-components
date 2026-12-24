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
    .swatch("light", 0xf8fafc)
    .swatch("dark", 0x0f172a)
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
| Dropdown | UIButton + UIMenu | PopupWindow | Basic |
| Sheet | UIKit PageSheet 分组列表 | NSH Sheet | NSH Sheet |
| CustomSheet | NSH Sheet | NSH Sheet | NSH Sheet |
| Wheel | PageSheet 中的 UIPickerView | Basic | Basic |
| Dialog | Basic | AlertDialog 单选列表 | Basic |

通过 resolved() 获取当前编译目标采用的模式。unsupported_reason() 说明显式请求的模式为何回退。iOS 的 `Auto` 和 `Dropdown` 默认用右对齐的 UIKit 文本按钮，菜单锚定尾部箭头。iOS 26 展开时由 UIKit 隐藏触发器，取消或选择后恢复。`trigger(element)` 可自定义内容，原生菜单会将自定义触发器作为预览。移动端 `native_trigger(true)` 优先使用带背景的系统按钮。桌面端沿用共享触发器。

`NativeSelect` 支持轻点和长按触发器。iOS 下拉菜单由 UIButton 处理按住和滑动选取，Wheel 和 Sheet 在长按时打开面板。Android 的 PopupWindow 与 Dialog 也可长按打开。Basic 和共享 Sheet 在手指移出容差范围、触摸取消或多指操作时放弃长按。展开本身不提交值。Gallery 的标准 Select 和嵌套弹窗也接入了共享长按处理。直接使用上游 `ui::select()` 时保留其原有行为。

## 色点、分组与弹出位置

- `swatch(value, rgb)` 按选项 ID 绑定 24 位 RGB 值。展开列表和收起后的默认触发器都显示色点，未配置的选项保留纯文字。NativeList 的 `ListRow::swatch` 使用对应选项文字作键。
- 连续同名的组共用标题。iOS 滚轮显示文字和色点，过滤禁用项，点「完成」才提交。其他模式将禁用项留在原位置。全部禁用或空列表时触发器不可用。
- Android 的原生下拉菜单使用 PopupWindow 和可滚动的系统视图。Dialog 使用 AlertDialog。单选项用浅主色背景标识，操作菜单没有选中态。原生 Select、Dropdown 和列表长按菜单的可用项使用独立遮罩显示系统按压水波纹。Basic 和共享 Sheet 在 Android 上也采用背景标记。展开期间触发器变淡，选值和取消后恢复。直接调用上游 `ui::select()` 时沿用其样式。
- `dropdown_align(nsh_core::overlay::Align::Center)` 可改为居中，也可选 `Start` 或 `End`。Android 独立原生菜单默认居中，列表内的选择器和分组标题仍对齐尾端。iOS 原生菜单和桌面回退默认对齐尾端，移动端显式选用 Basic 时保留起始对齐。UIKit 决定最终菜单位置。`dropdown_edge_offset(px(8.))` 设置原生首尾锚点向内偏移量。Android 的 `android_dropdown_width(px(248.))` 指定原生下拉菜单宽度，默认 208 dp，受窗口宽度限制。
- `SelectMode::CustomSheet` 在 iOS 也使用共享面板。`sheet_max_height(px(260.))` 设置共享面板的选项滚动区上限，默认 360 pt。枚举穷举匹配需增加 `CustomSheet` 分支。

启用 gallery 后打开 `gallery::page("select")`。示例覆盖搜索、清除、空值和禁用状态，并用同一个受控颜色对照各平台的默认触发器、系统按钮、分组菜单、Sheet、Wheel 和 Dialog。桌面通过 Tab 聚焦 Basic，方向键移动，Enter 提交，Esc 取消。运行 `cargo test --features gallery --test selection` 验证示例初值、模式回退、共享 Sheet 和桌面键盘交互。
