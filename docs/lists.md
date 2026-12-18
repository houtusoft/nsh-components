# NativeList 分组列表

入口为 `ui::native_list(model, basic, on_action)`。在有高度约束的父布局中使用，列表自己滚动。iOS 在 basic 为 false 时使用 UIKit 的 UITableViewController 和 UITableViewDiffableDataSource，默认 insetGrouped，plain 切换为通栏。Android、桌面及显式 basic 使用 NSH 滚动容器。共享版支持编辑方形标记，SF Symbols 只用于 UIKit。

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

## 事件与状态

分组 ID 和行 ID 分别在列表中唯一。重复 ID 在渲染前触发断言。重排时只改变数组顺序。删除行时，宿主同时从 selected 移除其 ID 并清理对应 opened。回调按当前模型校验 ID、禁用、编辑状态和可选项。菜单按行、分组、列表的顺序取首个定义，传空切片可禁用继承。选择器使用独立的 Choose 事件。编辑状态下只发送 Select，不触发导航或嵌入控件。

普通行点击后取消高亮。收到 Open 时由宿主决定是否推入详情页，接受时设置 opened 为行 ID，拒绝时保持 None。示例在 nav_stack 中条件挂载带 key 的 nav_page，并在 on_dismiss 和自定义返回按钮中清空 opened。UIKit 子控制器通过自身响应链寻找所属页面，跟随返回转场取消选中，侧滑中止时按原 ID 恢复。卸载先断开事件桥再脱离父控制器。

## 验证

运行 `cargo test --features gallery --test lists`，检查稳定 ID、多选、禁用、菜单覆盖、过期事件及无头示例导航。运行 `cargo +nightly check --features gallery --target aarch64-apple-ios-sim` 检查 iOS 编译。

设备验收仍需检查侧滑取消后再次返回、Sheet 内推入、键盘与滚动、重复挂载、系统字体、暗色及控件复用。示例用菜单切换强调色和主题选项，没有完整移植参考页的颜色面板、平台专用滚轮、下拉刷新、全部外观和嵌套菜单。共享列表按普通分组布局渲染，适用于设置页。
