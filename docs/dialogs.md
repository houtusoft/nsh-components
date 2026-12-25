# 弹窗、面板与提示

在已挂载的 NSH 视图中使用 `nsh_components::ui`。五个示例入口分别为 `dialog`、`alert-dialog`、`native-dialog`、`sheet`、`toast`。启用 gallery 后可以直接调用 `gallery::page(key)`。

## 弹窗

`ui::dialog()` 保留 NSH Dialog 的焦点管理、键盘和取消事件，默认淡入。用 `when` 控制挂载，给它设置可访问名称和关闭回调。内容、遮罩和操作区由调用方提供。编辑页展示输入、保存、菜单和嵌套弹层。危险操作示例用共享弹窗展示可定制的确认区。

`ui::alert_dialog()` 和 `ui::native_dialog()` 返回相同的 NSH 系统选项。调用 `.show()` 后等待答复，按 action ID 处理，系统取消可能返回空值。iOS 使用 UIAlertController，Android 使用 AlertDialog，桌面由 NSH 平台后端呈现。Android 普通确认框最多三个操作。不要在这些系统弹窗中嵌入任意视图。

对相同的选项调用 `ui::show_native_dialog(options).await` 可使用 Gallery 的展示方式。Android 使用原生 AlertDialog 和 Button，按下显示圆角水波纹。普通按钮放不下时纵向排列。ActionSheet 始终纵向排列，取消操作移到底部，与其他操作一样静止时背景透明，返回值仍按原始 action ID 匹配。Android 普通弹窗可用 `.close_on_backdrop_press(true)` 开启点背景关闭，ActionSheet 默认开启。点背景或按返回键会得到 `action == None`，点取消按钮则返回该按钮设置的 ID。Android 端仅使用 Tokio 的 sync 功能接收一次性结果，页面任务释放时关闭窗口。

输入弹窗、空操作列表和其他平台仍由 NSH 处理。需要手动调用 `closer()` 时保留 `options.show()`。

## Sheet

`ui::sheet()` 返回共享面板。使用 `ui::native_sheet()` 时，iOS 默认采用 PageSheet，设置 `.form(true)` 使用 FormSheet。Android 和桌面使用 `nsh_base::sheet`，按档位映射高度。它与 Select 的共享面板共用抓手和主题圆角，拖动时遮罩一起变淡，关闭动画从松手时的偏移继续。直接使用 `ui::sheet()` 仍沿用 nsh-ui。

Android 的原生 Slider 从按下到松手或取消由系统 SeekBar 跟踪，斜拖时外层滚动区和 Sheet 不会接管。需滚动页面或切换面板高度时，可从滑块外起拖。禁用的滑块不保留触摸。

Android 的 NativeSheet 配置了停靠档位时，超过最高档仍可上拉回弹。面板底色延伸到回弹时露出的区域，随 `.panel_background(...)` 更新，不增加底部内边距，也不改变 `.edge_to_edge(true)` 的可滚动范围。

iOS 的 NativeSheet 内，从可用的 Slider、ColorPicker 色区或通道滑块起拖时，手势留给控件。内嵌和 Popover 取色器共用这一行为。标题、抓手和其他内容区域仍可按系统规则切换档位、关闭或滚动。

iOS 15–18 上，NativeSheet 和原生 Select 面板在所属窗口的页面后方放置黑色衬底。拖到较高档位时，UIKit 缩小后方页面并切换白色状态栏文字，露出的区域为黑色。关闭时移除衬底，窗口底色保持不变。iOS 26 及以上沿用系统行为。

通用面板可通过 `.panel_background(|| Some(page_bg()))` 将抓手区域和页面设置为同一底色，`page_bg` 返回当前主题对应的 Hsla 值。省略时使用主题背景，iOS 原生 Sheet 保留系统材质。

只需改变抓手区域时，使用 `.grabber_background(move || scrolled.get().then(|| color(theme().background)))`。省略或返回 `None` 时透出面板底色。Android 分区示例按当前页主滚动区的 `offset.y > 0` 切换颜色，目录和详情分别记录状态。抓手采用与标题栏相同的 150 毫秒过渡时长。iOS 原生 Sheet 忽略该属性。

让 NativeSheet 保持挂载，将可见性绑定到 `.open(open)`，在 `.on_open_change(move |next: &bool| open.set(*next))` 中更新状态。关闭时直接卸载外层面板会跳过退出动画。面板内容按需挂载，适合在打开时读取本次详情或创建取色草稿。

Android 系统返回键先到达弹窗。每个推入的页面在自身内容中挂载一个返回处理器，处理器随页面卸载。多层时优先处理最后挂载的页面，根页不挂载，返回会关闭面板。遮罩和允许的下滑仍直接关闭面板。其他平台忽略该处理器。

```rust
let pop = move || detail.set(false);
let page = nsh_base::nav_page()
    .key("detail")
    .on_dismiss(pop)
    .child(ui::sheet_page_back().on_back(pop))
    .child(text("详情"));
```

### 自定义 Stack Sheet 右上角

移动端 Gallery 的调试首页、分区面板和 Stack Sheet 省略了右上角的关闭按钮，桌面端保留关闭入口。导航栏属于每个 `nav_page`，因此可以只在需要操作的页面传入 `.header_right(...)`。下面的按钮文字随主题主色变化，也可换成图标或其他 NSH 视图。

```rust
use nsh_components::{base, core::prelude::*, theme::theme, ui};

fn editor_page(save: impl Fn() + 'static) -> impl IntoElement {
    base::nav_page()
        .key("editor")
        .title("编辑")
        .header_right(
            ui::button()
                .variant(ui::ButtonVariant::Ghost)
                .on_press(move |_: &_| save())
                .child(text("保存").text_color(|| theme().primary)),
        )
        .child(text("编辑内容"))
}
```

### 普通导航页的右上角菜单

普通页面与 Stack Sheet 共用 `base::nav_page()`。iOS 和 Android 可以在 `.header_right(...)` 中放上面的按钮，也可以放 `ui::dropdown()`。iOS 若需要系统栏的省略号按钮和原生菜单，可同时设置 `.header_right_items(...)`，非空时 UIKit 优先使用它。桌面和 Web 通过 `.header(...)` 提供整条标题栏。

```rust
use nsh_components::{
    base, core::{element::{desktop::MenuItem, header::HeaderItem}, prelude::*}, ui,
};

fn detail_page(edit: impl Fn() + Copy + 'static) -> impl IntoElement {
    base::nav_page()
        .key("detail")
        .title("详情")
        .header_right(
            ui::dropdown()
                .label("更多")
                .native_trigger(true)
                .trigger_arrow(false)
                .items(vec![ui::DropdownItem::new("edit", "编辑")])
                .on_select(move |_: &SharedString| edit()),
        )
        .header_right_items(vec![
            HeaderItem::symbol("ellipsis")
                .label("更多")
                .menu([MenuItem::new("编辑").on_select(edit)]),
        ])
        .child(text("详情内容"))
}
```

Gallery 的 [example_pages](../src/gallery/mod.rs) 负责创建普通详情页。需要只在某个页面显示菜单时，在该处根据页面 key 设置这两个属性。单独调用 `gallery::page(key)` 返回页面内容，导航栏由外层页面提供。

完整示例见 [NativeSheet 的嵌套导航](../src/gallery/pages/native_sheet.rs)。

## Toast

每个窗口或弹层独立创建一个句柄，并在同一作用域挂载一个绘制层。所有 ID 只在返回它的队列内使用。

```rust
use nsh_components::{core::prelude::*, ui};
fn example() -> impl IntoElement {
    let messages = ui::toast_handle();
    view().child(ui::button().child(text("刷新")).on_press(move || {
        let id = messages.show(ui::toast("正在刷新").loading());
        set_timeout(std::time::Duration::from_secs(1), move || {
            messages.replace(id, ui::toast("刷新完成").kind(ui::ToastKind::Success));
        });
    })).child(ui::toast_host(messages))
}
```

普通提示默认保留三秒，`.loading()` 持续显示到程序按 ID 调用 `dismiss`、`replace` 或 `clear`。加载也可指定 `.duration(Some(...))`。关闭后再替换会返回 false。共享版基于 ToastManager，按 ID 与版本维护计时器。自定义内容通过 `.custom(|handle, id| ...)` 构建，始终使用共享视图。桌面默认共享，移动端可用 `.native(false)` 切换到共享版。

iOS 通过 UIKit 的 UIView、UILabel 和 UIActivityIndicatorView 显示顶部提示或居中加载层。Android 短消息使用系统 Toast，实际时长、排队和文本截断由系统控制；持续加载使用 LinearLayout、ProgressBar 和 TextView。原生加载层不接收触摸。使用 NSH CLI 自动注册，手写宿主需调用库的组件注册入口。

## 验证

运行 `cargo test --features gallery --test dialogs`。无界面测试验证公开类型、取消和保存、危险操作、原生请求与答复、嵌套取消、自定义和异步提示、栈内长短列表、自动档位和底栏切换。交叉编译不能确认原生显示效果、焦点恢复、键盘遮挡、系统手势交接或窗口切换。请分别记录实际设备和桌面后端结果。
