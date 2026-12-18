# 菜单、浮层与提示

组件沿用 NSH Builder 和响应式主题。业务应用直接使用 `nsh_components::ui`，示例需要开启 `gallery`。各页的状态随页面创建和释放。

| 示例 key | 入口 | 操作与平台 |
| --- | --- | --- |
| context-menu | `ui::context_menu()` | 移动端传非空 `items` 走系统菜单，桌面和共享模式用 `child`。右键或长按定位到触点。居中锚点示例用受控 Dropdown 接收长按、右键和点击。 |
| dropdown | `ui::dropdown()`、`ui::native_dropdown()` | 共享菜单支持四个方向、子菜单、禁用项、分区、单选、多选和左右勾选。40 项示例使用 280 点高的 MenuList，End 后按 Enter 选择最后一项。原生入口使用 NSH MenuButton。 |
| menubar | `ui::menubar()` | 窗口内横向 Toolbar 组合 Dropdown。Tab 进入，左右键换标题，上下键展开，Escape 关闭。第二组优先向上展开。 |
| popover | `ui::popover()` | 弹出后编辑名称，结果实时反映到标题。点外部或按 Escape 关闭。 |
| tooltip | `ui::tooltip()` | 用触发器的 `.tooltip(...)` 挂载。桌面示例延时 200 ms，macOS 跟随鼠标，Windows 和 Linux 也支持键盘焦点。移动端示例只显示按钮。 |

## 原生边界

iOS 由 NSH 的 UIContextMenuInteraction 处理长按，UIButton 与 UIMenu 处理点击。Android 由 NSH 的系统弹窗处理，锚点由平台决定。桌面 MenuButton 调用平台弹出菜单。无需额外平台注册。原生条目使用 `ui::MenuButtonItem` 描述，选择时回传稳定 ID。iOS 系统上下文菜单不能通过设置 open 主动展开。样式、位置、图标与系统反馈服从平台，示例没有另外注入触觉反馈。共享菜单由 `ui::menu_item()`、`ui::menu_separator()` 和 `nsh_components::base::submenu()` 组成，快捷键文案仅作提示。

## 回归

运行 `cargo test --features gallery --test menus`。无窗口测试检查选择、取消、悬停、键盘和长列表末项、名称编辑、手机环境共享菜单长按、原生上下文菜单的挂载命令与模拟选择事件。纯键盘操作可在取消后直接按下键再次展开。无窗口环境中，鼠标点击首个标题再悬停切换标题后，按 Escape 再按下键未能直接重新展开当前标题。用 Tab 进入菜单栏后可继续键盘操作。

原生挂载命令和模拟回调不能证明真实系统弹窗的外观、转场、焦点或触觉反馈。还需在设备上验证侧边触点避让、子菜单、取消、卸载后再打开、长标签和大字体下的滚动，以及软键盘出现时的可用空间。
