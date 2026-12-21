# NativeList 分组列表

入口为 `ui::native_list(model, basic, on_action)`。在有高度约束的父布局中使用，列表自己滚动。iOS 在 basic 为 false 时使用 UIKit 的 UICollectionView List 和 UICollectionViewDiffableDataSource，默认 insetGrouped，plain 切换为通栏。Android、桌面及显式 basic 使用 NSH 滚动容器。共享版支持编辑方形标记，SF Symbols 只用于 UIKit。

```rust
use nsh_components::{core::prelude::*, ui::*};

fn settings() -> impl IntoElement {
    let model = signal(ListModel::default().section(
        ListSection::new("general", "通用")
            .row(ListRow::new("sync", "自动同步").switch(true)),
    ));
    native_list(model, false, move |id, action| {
        if let ListAction::Switch(next) = action {
            model.update(|m| m.row_mut(id).unwrap().kind = ListKind::Switch(next));
        }
    })
}
```

## 下拉刷新与触摸反馈

原有 `native_list` 保留系统默认触摸行为，默认不开启刷新。需要下拉刷新时，使用 `native_list_with_options` 并提供异步任务。下面用计数模拟数据更新。

```rust
use nsh_components::{core::prelude::*, ui::*};
use std::time::Duration;

fn updates() -> impl IntoElement {
    let model = signal(ListModel::default().section(
        ListSection::new("status", "同步").row(ListRow::new("count", "刷新次数").value("0")),
    ));
    let count = signal(0u32);
    let options = NativeListOptions::default()
        .on_refresh(move || async move {
            timer(Duration::from_secs(1)).await;
            count.update(|n| *n += 1);
            model.update(|m| {
                if let Some(row) = m.row_mut("count") {
                    row.value = count.get_untracked().to_string();
                }
            });
        });
    native_list_with_options(model, false, options, |_, _| {})
}
```

iOS 原生列表使用 `UIRefreshControl`，共享列表使用 NSH Scroll 的刷新事件与指示器。回调中应等待实际加载完成，任务返回后组件自动结束刷新。编辑、禁用和已有任务运行期间不发起新请求。列表卸载时，NSH 会取消所属作用域的任务。

`delays_content_touches` 接受布尔值或响应式绑定。iOS 默认开启延迟，直接起手滚动时可避免行高亮。原生列表确认普通点按后短暂保留系统选中态，再由 UIKit 淡出，快速松手也有反馈。关闭延迟会让按下反馈更早出现，起手拖动也可能短暂高亮。此选项不控制松手后的淡出时长。Gallery 在「选项 → 延迟触摸反馈」中切换，默认开启。长按「别名」标题测试行菜单，「工作区名称」保留无菜单对照，输入区域仍可使用系统文本菜单。

## 事件与状态

iOS 最低支持 15.0。列表使用系统的 `UICollectionLayoutListConfiguration` 和 `UICollectionViewListCell`。编辑时，可选行使用 `UICellAccessoryMultiselect`。从选择圈单指拖动或在行上双指拖动可跨分组选择，从已选行开始可连续取消。禁用行及 `.selectable(false)` 行没有选择圈。拖选由 UIKit 处理，宿主按每个 `ListAction::Select(bool)` 更新 `selected` 中的行 ID。只改变选中集合时不重载列表。

分组 ID 和行 ID 分别在列表中唯一。重复 ID 在渲染前触发断言。重排时只改变数组顺序。删除行时，宿主同时从 selected 移除其 ID 并清理对应 opened。回调按当前模型校验 ID、禁用、编辑状态和可选项。普通行的菜单按行、分组、列表的顺序取首个定义，传空切片可禁用继承。Input、Picker、Dropdown 和 Wheel 仅使用行上显式配置的 `.menu(...)`。编辑状态下只发送 Select，不触发导航或嵌入控件。

输入行的标题可长按打开行菜单，iOS 原生输入区保留系统文本编辑操作。单行和多行输入框获焦或键盘升高时，原生列表会按需滚动，让输入行显示在键盘上方。下拖可交互式收起键盘。

Picker 和 Dropdown 轻点整行打开选项，分别发送 `Choose` 和 `Dropdown`。配置了行菜单时，长按触发独立的 `Menu`，iOS 17.4 起轻点仍使用原生按钮菜单，iOS 15 到 17.3 轻点使用系统操作表。

开关行默认开启触觉反馈，使用 `.switch_haptics(false)` 关闭。iOS 点击行标题时使用轻触反馈，直接拨动原生 UISwitch 时由系统处理触感与滑块动画。只更新受控值或触觉设置时保留原开关。

普通行点击后取消高亮。收到 Open 时由宿主决定是否推入详情页，接受时设置 opened 为行 ID，拒绝时保持 None。示例在 nav_stack 中条件挂载带 key 的 nav_page，并在 on_dismiss 和自定义返回按钮中清空 opened。UIKit 子控制器通过自身响应链寻找所属页面，跟随返回转场取消选中，侧滑中止时按原 ID 恢复。卸载先断开事件桥再脱离父控制器。

## 验证

运行 `cargo test --features gallery --test lists`，检查稳定 ID、多选、禁用、菜单覆盖、过期事件及无头示例导航。运行 `cargo +nightly check --features gallery --target aarch64-apple-ios-sim` 检查 iOS 编译。

设备验收仍需检查侧滑取消后再次返回、Sheet 内推入、键盘与滚动、重复挂载、系统字体、暗色及控件复用。示例覆盖颜色面板、主题菜单、操作菜单和滚轮选择。共享列表按普通分组布局渲染，适用于设置页。
