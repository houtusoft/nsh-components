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
| Basic | NSH 触发器和可拖动 Sheet | NSH 触发器和可拖动 Sheet | NSH Select |
| Dropdown | UIButton + UIMenu | PopupWindow | Basic |
| Sheet | UIKit PageSheet 分组列表 | NSH Sheet | NSH Sheet |
| CustomSheet | NSH Sheet | NSH Sheet | NSH Sheet |
| Wheel | PageSheet 中的 UIPickerView | Basic | Basic |
| Dialog | Basic | AlertDialog 单选列表 | Basic |

通过 resolved() 获取当前编译目标采用的模式。unsupported_reason() 说明显式请求的模式为何回退。iOS 的 `Auto` 和 `Dropdown` 默认使用带边框的触发器，菜单锚定尾部箭头。iOS 26 展开时由 UIKit 隐藏触发器，取消或选择后恢复。`trigger(element)` 可自定义内容，原生菜单会将自定义触发器作为预览。`native_trigger(true)` 使用无底色的文字和双箭头，`trigger_arrow(false)` 可以隐藏箭头。iOS 原生模式由 UIButton 绘制，Android 原生菜单用透明按钮承接手势并定位，内容由 NSH 排版。Basic 在 `native_trigger(true)` 时沿用共享 Select 的无边框变体。默认带边框的 Basic 和搜索触发器与其他普通触发器共用 `theme().background`，跟随明暗外观更新。

`NativeSelect` 支持轻点和长按触发器。iOS 下拉菜单由 UIButton 处理按住和滑动选取，Wheel 和 Sheet 在长按时打开面板。Android 的 PopupWindow 与 Dialog 也可长按打开。Basic 和共享 Sheet 在手指移出容差范围、触摸取消或多指操作时放弃长按。展开本身不提交值。Gallery 的标准 Select 和嵌套弹窗也接入了共享长按处理。直接使用上游 `ui::select()` 时保留其原有行为。

## 色点、分组与弹出位置

- `swatch(value, rgb)` 按选项 ID 绑定 24 位 RGB 值。展开列表和收起后的默认触发器都显示色点，未配置的选项保留纯文字。NativeList 的 `ListRow::swatch` 使用对应选项文字作键。
- 连续同名的组共用标题。iOS 滚轮显示文字和色点，过滤禁用项，点「完成」才提交。其他模式将禁用项留在原位置。全部禁用或空列表时触发器不可用。
- Android 的原生下拉菜单使用 PopupWindow 和可滚动的系统视图。Dialog 使用 AlertDialog，默认把 `placeholder` 显示为标题。使用 `.dialog_title(false)` 可单独隐藏标题，保留触发器的占位文案，独立于 `.sheet_title(...)`。单选项用浅主色背景标识，操作菜单没有选中态。原生 Select、Dropdown 和列表长按菜单的可用项使用独立遮罩显示系统按压水波纹。Android Basic 菜单也采用背景标记，Sheet 以右侧主题色对勾指示当前值。展开期间触发器变淡，选值和取消后恢复。直接调用上游 `ui::select()` 时沿用其样式。
- `dropdown_align(nsh_core::overlay::Align::Center)` 可改为居中，也可选 `Start` 或 `End`。Android 独立原生菜单默认居中，列表内的选择器和分组标题仍对齐尾端。iOS 原生菜单和桌面回退默认对齐尾端，移动端 Basic 使用底部面板，不使用锚点对齐。UIKit 决定最终菜单位置。`dropdown_edge_offset(px(8.))` 设置原生首尾锚点向内偏移量。Android 的 `android_dropdown_width(px(248.))` 指定原生下拉菜单宽度，默认 208 dp，受窗口宽度限制。

## Basic 搜索与清除

`native_select(items).mode(SelectMode::Basic)` 保留上游触发器和桌面端键盘交互。iOS 与 Android 上长按或轻点打开带抓手的共享面板，向下拖动抓手或点遮罩取消，长列表打开时会让当前选项可见。直接使用 `ui::select()` 仍沿用上游弹层。

```rust
let selected = signal(None::<SharedString>);
ui::native_select(items)
    .mode(ui::SelectMode::Basic)
    .searchable(true)
    .on_clear(move || selected.set(None))
    .bind(move || selected.get(), move |id| selected.set(Some(id)))
```

`searchable(true)` 适用于 Basic 和共享 Sheet，按标题和 `keywords` 筛选，保留匹配项所在的分组和禁用状态。关闭面板后清空搜索词。`on_clear` 启用 Basic 触发器的清除按钮，清除选值由宿主处理。搜索框内的清除按钮只清空搜索词。

## Sheet 高度与分组

`SelectMode::Sheet` 在 iOS 使用原生面板，其他平台使用 NSH Base。`SelectMode::CustomSheet` 在 iOS 也使用共享面板。点选后立即提交并关闭，点遮罩或下滑取消。滚轮保留独立的取消和完成按钮。

```rust
let select = ui::native_select(items)
    .mode(ui::SelectMode::Sheet)
    .native_trigger(true)
    .sheet_title(false)
    .sheet_group_titles(false)
    .sheet_max_fraction(0.5);
```

- Sheet 和 CustomSheet 默认用 placeholder 作主标题，使用 `.sheet_title(false)` 可隐藏。移动端 Basic 默认只显示抓手和可选搜索框。共享面板的滚动区域延伸到屏幕底部，安全区留白随最后一行滚动。隐藏分组标题后仍按相邻同组的选项拆分卡片。每行按 48 pt、组间距 14 pt、可见分组标题 28 pt 估算。长列表滚动，短列表按内容收紧。
- `sheet_max_fraction` 接受大于 0 且不超过 1 的比例，默认可用高度的一半。`sheet_max_height(px(260.))` 改用固定上限，两者以最后一次有效设置为准。上限包含抓手和主标题，不含底部安全区，至少为交互保留一行。旧版固定上限只计算共享面板的滚动区。
- iOS 原生 Sheet 和 Wheel 使用系统外圆角，Wheel 的取消和完成按钮跟随应用主色。iOS 16 起使用自定义停靠高度，根据实际表格内容和导航栏高度校正，短列表不显示滚动条。`sheet_expandable(true)` 额外提供系统大档，可从初始高度继续上拉。iOS 15 仅提供系统中档和可选大档。需要在该版本精确限高时可选 CustomSheet。

启用 gallery 后打开 `gallery::page("select")`。示例覆盖搜索、清除、空值和禁用状态，并用同一个受控颜色对照各平台的普通触发器、NativeTrigger、分组菜单、Sheet、Wheel 和 Dialog。桌面通过 Tab 聚焦 Basic，方向键移动，Enter 提交，Esc 取消。运行 `cargo test --features gallery --test selection` 验证示例初值、模式回退、共享 Sheet 和桌面键盘交互。
