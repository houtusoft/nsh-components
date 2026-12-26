# NativeList 分组列表

入口为 `ui::native_list(model, basic, on_action)`。在有高度约束的父布局中使用，列表自己滚动。iOS 在 basic 为 false 时使用 UIKit 的 UICollectionView List 和 UICollectionViewDiffableDataSource，默认 insetGrouped，plain 切换为通栏。Android、桌面及显式 basic 使用 NSH 滚动容器。Basic 版使用 NSH ItemGroup、Item 和 ItemContent，支持编辑方形标记。UIKit 使用 SF Symbols。Basic 将部分常用符号映射到 NSH Icon。若全组都指定了符号但无法全部映射，整组省略图标以对齐标题。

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

## Gallery 操作入口

示例顶部「选项」使用 [Dropdown](menus.md) 的文字和双箭头触发器。Android 的复选框跟随应用主色。开关按显示、交互和限制分组，Basic 专属项只在 Basic 模式出现。即使禁用了列表，仍能从顶部菜单恢复。

「选项 → 行震动」默认开启，仅作用于示例。移动端点击普通行、导航、编辑多选或执行行菜单操作时反馈一次。单行与多行输入框获焦时不震动，选择器、尾部菜单和取色器在打开时反馈，连续输入、选值和调色不重复触发。开关行沿用 `switch_haptics`，旧款 iPhone 的附加反馈也受此设置控制。业务列表不会自动给其他行添加震动。

「外观与同步」分组右侧的「取色方式」选择自动、Sheet 或浮窗，遵循列表的原生控件偏好。Android 取色面板可以拖动标题下滑关闭，等同取消。色区、色相和亮度滑块独立响应拖动，点「完成」才提交草稿。底部「添加末行」和「删除末行」直接修改动态行，删除时同步移除编辑选中记录。

## Basic 列表与原生控件

列表布局与行内控件独立配置。Basic 列表默认优先使用可用的移动端原生控件，可通过 `NativeListOptions::native_controls` 传入布尔值或响应式绑定。移动端 Gallery 在 Basic 模式下提供「选项 → 优先原生控件」。切换时保留模型中的输入值、选择值和开关状态。

| 控件 | iOS 原生优先 | Android 原生优先 | 关闭原生优先或桌面端 |
| --- | --- | --- | --- |
| 长按行菜单 | UIContextMenuInteraction | PopupWindow | Android 使用 NSH ContextMenu 识别长按并打开居中的 DropdownMenu，其他平台使用 NSH ContextMenu |
| Switch | UISwitch | android.widget.Switch | NSH Switch |
| Picker、Dropdown、分组标题菜单 | UIButton 菜单，旧系统轻点正文时使用系统选择面板 | PopupWindow | NSH 菜单 |
| Wheel | UIPickerView | PopupWindow | NSH 单选菜单 |

Android 的行菜单按整行宽度居中，即使触摸的是「别名」或「工作区备注」的标题。右侧选择器仍贴着触发器末端展开。分组标题菜单展开时触发器变淡。Basic 行首图标使用主题主色，尾部箭头保留次要色。示例中的编辑、全选和取色 Sheet 的取消、完成只在 iOS 使用系统按钮。

`ListRow::new("accent", "主题色").picker(&["海洋", "森林"], "海洋").swatch("海洋", 0x2563eb).swatch("森林", 0x059669)` 在选项和当前值旁显示色点。Wheel 也支持色点。Android 系统开关行可用 `.android_switch_style(ui::AndroidSwitchStyle::Compact)` 选择紧凑外观。直接构造完整 `ListRow` 时需补上 `swatches` 和 `android_switch_style`，两者均可用 `Default::default()`。

iOS 的 Basic 系统菜单使用整行作为长按预览，标题、输入值和尾部配件一起抬起。输入行使用 NSH 的平台输入框。显式配置行菜单后，长按左侧标题或说明打开行菜单，右侧输入区保留系统文本编辑手势。

`ListModel::color_presentation` 同时控制 UIKit 和 Basic 列表。`ListColorPresentation::Auto` 在 Android 与 iOS 默认用 Sheet，在桌面用浮窗。显式选择 `Sheet` 或 `Popover` 可覆盖默认值。浮窗靠触发器尾端对齐，空间不足时自动避让。Sheet 点完成才提交，浮窗即时回传。

Picker、Dropdown 和 Wheel 行可轻点整行，也可长按右侧的值或箭头展开。配置了行菜单时，长按正文打开行菜单。分组标题右侧的选择器同样支持轻点和长按。下拉菜单展开时，当前行内容变为 60% 不透明度，取消、选值或关闭后恢复。iOS 26 由系统隐藏和恢复右侧按钮。Basic 在 iOS 15 到 17.3 轻点正文时使用选择面板，直接操作按钮仍使用系统菜单。

Basic 单行和双行内容均垂直居中。编辑时保留输入框占用的行高。普通单选行的对勾为 22 pt，编辑选择圈使用独立尺寸。

Basic 分割线默认从上一行的标题起笔，右侧留 16 pt。普通行左侧留 16 pt，显示图标时增加 40 pt，编辑模式下显示选择标记时再增加 32 pt。线宽以 0.5 pt 为目标，四舍五入到物理像素且至少为 1 像素，1 倍和 2 倍屏为 1 像素，3 倍屏为 2 像素。颜色取主题 `muted_foreground` 的 30% 不透明度。

通过 `separator_inset_left` 和 `separator_inset_right` 可分别指定距分组边缘的距离，接受 `px(...)`、信号或闭包。显式指定左侧距离后不再追加图标与选择标记的宽度。未设置的一侧保留默认规则，零或负值表示贴边。UIKit 原生列表沿用系统分割线。Gallery 的「Basic → 选项 → 分割线右侧贴边」可直接对照右端位置。

```rust
use nsh_components::{core::prelude::*, ui::*};

fn basic_settings(model: Signal<ListModel>, prefer_native: Signal<bool>,
                  on_action: impl Fn(&str, ListAction) + Copy + 'static) -> impl IntoElement {
    let options = NativeListOptions::default()
        .native_controls(prefer_native)
        .separator_inset_left(px(16.))
        .separator_inset_right(px(0.));
    native_list_with_options(model, true, options, on_action)
}
```

## 图标和独立操作菜单

```rust
ListRow::new("favorites", "最爱的歌曲")
    .subtitle("48 首歌")
    .glyph("♥", 0xf43f69)
    .trailing_menu("⋯", &["播放全部", "分享歌单", "编辑歌单"])
```

Basic 列表按下正文时高亮覆盖整行，包括尾部按钮下方。普通操作行的正文发出 `ListAction::Press`，尾部按钮单独打开菜单，选项发出 `ListAction::Dropdown`。长按正文仍可使用行菜单，进入编辑时隐藏尾部操作。`glyph` 接受短字符图标和 RGB 色值，优先于 `symbol`。彩色 emoji 可能采用系统颜色。这里不支持任意视图和图片封面。

`ListSection::header_menu_arrow(false)` 隐藏分区菜单箭头。`ListRow::dialog_picker` 在启用原生控件的 Android 上显示单选对话框，可叠加 `swatch`。默认使用行名作为标题，追加 `.dialog_title(false)` 可隐藏弹窗标题，列表仍显示行名。完整填写 `ListRow` 结构体时请补上 `dialog_title: true` 或使用 `..Default::default()`。其他平台及关闭原生控件时使用普通 Picker，统一通过 `ListAction::Choose` 提交。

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

iOS 原生列表使用 `UIRefreshControl`，Basic 列表用 NSH Scroll 的下拉进度控制自定义指示器。两者都跟随主题主色。回调中应等待实际加载完成，任务返回后组件自动结束刷新。编辑、禁用和已有任务运行期间不发起新请求。Basic 进入编辑或禁用时移除刷新监听与指示器，保留滚动偏移。恢复可用时重新挂载，已启动的任务继续运行。列表卸载时，NSH 会取消所属作用域的任务。

`delays_content_touches` 接受布尔值或响应式绑定。iOS 默认开启延迟，直接起手滚动时可避免行高亮。原生列表确认普通点按后短暂保留系统选中态，再由 UIKit 淡出，快速松手也有反馈。关闭延迟会让按下反馈更早出现，起手拖动也可能短暂高亮。此选项不控制松手后的淡出时长。Android 导航行打开 Sheet 等未写入 `opened` 的内容时，确认轻点后保留 65 ms 高亮再淡出 160 ms。Gallery 在「选项 → 延迟触摸反馈」中切换，默认开启。长按「别名」标题测试行菜单，「工作区名称」保留无菜单对照，输入区域仍可使用系统文本菜单。

## 事件与状态

iOS 最低支持 15.0。列表使用系统的 `UICollectionLayoutListConfiguration` 和 `UICollectionViewListCell`。编辑时，可选行使用 `UICellAccessoryMultiselect`。从选择圈单指拖动或在行上双指拖动可跨分组选择，从已选行开始可连续取消。禁用行及 `.selectable(false)` 行没有选择圈。拖选由 UIKit 处理，宿主按每个 `ListAction::Select(bool)` 更新 `selected` 中的行 ID。只改变选中集合时不重载列表。

分组 ID 和行 ID 分别在列表中唯一。重复 ID 在渲染前触发断言。重排时只改变数组顺序。删除行时，宿主同时从 selected 移除其 ID 并清理对应 opened。回调按当前模型校验 ID、禁用、编辑状态和可选项。普通行的菜单按行、分组、列表的顺序取首个定义，传空切片可禁用继承。Input、Picker、Dropdown 和 Wheel 仅使用行上显式配置的 `.menu(...)`。编辑状态下只发送 Select，不触发导航或嵌入控件。

输入行的标题可长按打开行菜单，iOS 原生输入区保留系统文本编辑操作。单行和多行输入框获焦或键盘升高时，原生列表会按需滚动，让输入行显示在键盘上方。下拖可交互式收起键盘。

Picker 和 Dropdown 轻点整行打开选项，分别发送 `Choose` 和 `Dropdown`。配置行菜单后，长按正文触发独立的 `Menu`，长按右侧按钮打开选项。iOS 17.4 起轻点正文使用原生按钮菜单，iOS 15 到 17.3 轻点正文使用系统操作表。

开关行默认开启触觉反馈，使用 `.switch_haptics(false)` 关闭。移动端此设置同时控制点按整行、直接切换共享开关和直接切换 Android 原生开关的反馈。iOS 点击行标题时使用轻触反馈，直接拨动原生 UISwitch 时由系统处理触感与滑块动画。[旧款 iPhone](controls.md#旧款-iphone-的触感) 在原生和 Basic 列表中直接拨动开关时也会按行设置补一次短反馈。只更新受控值或触觉设置时保留原开关。

Basic 在普通模式下确认轻点后，行背景保持高亮 65 毫秒，再用 160 毫秒淡出。适用于普通操作行（含对勾）、开关行、Wheel 和取色行（浮窗与 Sheet）。只更新普通行的 `checked` 时保留行实例和动画。连续轻点会重新计时，滚动取消、长按行菜单和直接拨动开关不会触发这段动画。该反馈独立于 `delays_content_touches`。

收到 Open 时由宿主决定是否推入详情页，接受时设置 opened 为行 ID，拒绝时保持 None。示例在 nav_stack 中条件挂载带 key 的 nav_page，并在 on_dismiss 和自定义返回按钮中清空 opened。Basic 版根据 opened 绑定行背景与无障碍选中状态。Android 将按压和 opened 合并为同一背景，松手后再保留按压态 40 毫秒，避免等待宿主更新时高亮中断。Android 收到返回通知后立即清空模型选中态，背景按 NSH 0.11 下层页面的水平位移保留到滑动约 80%，无动画时直接清除。iOS 上，系统确认返回且详情页剩余可见宽度不超过 20% 时，Basic 提前隐藏高亮。手指仍按住时保留高亮，无法读取转场时随 opened 清空。返回时清空 opened，取消返回时保持原值。重排分组或行不会将高亮转移到其他 ID。UIKit 子控制器通过自身响应链寻找所属页面，跟随返回转场取消选中，侧滑中止时按原 ID 恢复。卸载先断开事件桥再脱离父控制器。

## 验证

运行 `cargo test --features gallery --test lists`，检查稳定 ID、多选、禁用、菜单覆盖、过期事件及无头示例导航。运行 `cargo +nightly check --features gallery --target aarch64-apple-ios-sim` 检查 iOS 编译。

设备验收仍需检查侧滑取消后再次返回、Sheet 内推入、键盘与滚动、重复挂载、系统字体、暗色及控件复用。示例覆盖颜色面板、主题菜单、操作菜单和滚轮选择。Basic 列表按普通分组布局渲染，适用于设置页。
