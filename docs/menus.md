# 菜单、浮层与提示

## Dropdown 操作菜单

`ui::dropdown()` 接受菜单数据，点击后通过 `on_select` 返回动作 ID。触发器文案由调用方设置，同一动作可以重复执行。需要持续展示选中值时可使用 `ui::native_select()` 的选择器接口。

```rust
use nsh_components::{core::prelude::*, ui::{self, DropdownItem}};

fn actions() -> impl IntoElement {
    let last = signal(SharedString::from("尚未选择"));
    view()
        .child(
            ui::dropdown()
                .label("更多")
                .native_trigger(true)
                .items(vec![
                    DropdownItem::new("copy", "复制链接"),
                    DropdownItem::new("remove", "移除").destructive(true),
                ])
                .on_select(move |id: &SharedString| last.set(id.clone())),
        )
        .child(text(move || last.get()))
}
```

`DropdownItem` 沿用 `nsh_base::MenuButtonItem`。每个动作要有唯一且非空的 ID。用 `section` 原地分组，用 `submenu` 嵌套子菜单。勾选项通过 `.checked(bool)` 表示当前状态。分组或子菜单可设置 `.single_selection(true)`，由宿主管理该组的单选值。用 `.items(move || ...)` 绑定最新状态。取消、禁用项和分组标题不派发动作。

`.native_trigger(true)` 使用主色文字与双箭头，`.trigger_arrow(false)` 隐藏箭头。也可通过 `.trigger(...)` 提供自己的内容，保留 `.label(...)` 作为原生按钮的无障碍名称。菜单渲染方式由 `.native(...)` 单独控制。

| 平台 | 默认行为 |
| --- | --- |
| iOS | 使用 NativeSelect 的原生 UIButton 展开 UIMenu，先结束窗口编辑。支持 SF Symbols 的 `.icon(...)` 和副标题。iOS 16 起固定从上往下的条目顺序。 |
| Android | 使用 PopupWindow。无子菜单且无 SVG 的普通勾选分组复用 NativeSelect 的主题色指示器。层级菜单和含 SVG 的菜单由 NSH MenuButton 处理，沿用系统菜单配色。 |
| 桌面、Web、移动端 `.native(false)` | 使用 Basic DropdownMenu。支持 `.placement(...)`、`.align(...)`、`.max_height(px(280.))`、`.check_start(true)` 和 `.close_on_check(false)`。普通操作的 `.subtitle(...)` 显示在右侧，可作快捷键提示。 |

Android 和 Basic 可使用 `.svg(ui::IconName::Download.markup())`。原生菜单的位置、关闭时机和动画遵循系统。快捷键文案不注册按键事件。

## 示例与回归

- `gallery::page("dropdown")` 位于「原生扩展与自定义组件」，展示两种触发器、原生项目菜单、分组、单选与多选、40 项滚动菜单、弹出方向、勾选位置和禁用状态。
- `gallery::page("dropdown-menu")` 保留官方组合式 `ui::dropdown_menu()` 示例，适合逐项构造菜单内容。
- `context-menu` 演示右键和长按，`popover` 演示编辑宽度，`tooltip` 演示悬停提示。

运行 `cargo test --locked --features gallery --test menus --test catalog` 检查目录、动作回传、同名禁用项、自定义触发器和连续勾选。系统菜单的布局、手势与软键盘需要另在对应平台验证。
