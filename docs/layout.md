# 布局和按压反馈

以下示例均采用共享 NSH 组件，使用宿主主题，无额外注册。通过 `gallery::page(key)` 独立挂载。分栏页由宿主提供有限高度，其他页自带外层滚动区域。

| key | ui 入口 | 示例和使用方式 |
| --- | --- | --- |
| accordion | accordion、accordion_item、accordion_header、accordion_trigger、accordion_panel | value 绑定展开 ID 数组，on_change 接受新数组。默认展开第二项，多选展开第一和第三项。另有容器、无分隔线、指示器、入场和景深演示。 |
| list-group | list_group、pressable_feedback | 圆角容器内组合图标、说明、禁用行和操作回显。单选示例初始跟随系统，重复点选不清空。 |
| tabs | tabs、tabs_list、tabs_trigger、tabs_content | 胶囊示例使用 value 和 on_change，带禁用项的下划线示例使用 default_value。下划线跟随主题主色，选中文字沿用前景色。 |
| nsh-tabs | nsh_tabs、nsh_tabs_list、nsh_tabs_trigger、nsh_tabs_content | 官方 nsh-ui 的水平时间范围选择和纵向账户管理标签。 |
| split-view | split_state、split_view | 侧栏默认 220 点，至少 120 点，正文保留 180 点。拖动到 60 点以内收起。visible 控制显隐，width 可重置，状态随页面释放。导航型分栏可另用 base::split_view。 |
| scroll-view | scroll_view、draggable_scrollbars | 嵌套滚动区可切换系统默认指示器与可拖动滚动条。水平和垂直偏移各为 0 至 64 点。 |
| scroll-shadow | scroll_shadow | 参数依次为横向、固定显示两端、渐隐宽度和内容。限制外层高度，默认示例根据内容、视口和滚动偏移显示渐隐。 |
| pressable-feedback | pressable_feedback | Feedback 提供缩放、高亮和渐变反馈，共用查看次数，禁用时不可操作。图片需要联网。 |

运行 `cargo test --features gallery --test layout`。Headless 模拟桌面系统，不覆盖真实绘制、原生触感、滚动惯性或设备手势。渐变按压效果不跟随触点，未接入系统触感。
