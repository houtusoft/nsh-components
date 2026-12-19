//! 组件目录单一数据源：完整覆盖 `nsh-longbridge` 全部 56 组件 + 本库 7 项专属组件（共 63 项）。
//!
//! 列表分为两组，每组内部严格按组件名称字母升序排列：
//! 1. **原生扩展与自定义组件（12 项）**：当前仓库新增或提供移动端原生/定制扩展能力的组件。
//! 2. **NSH 官方组件（51 项）**：完全无改动、直接透传 `nsh-longbridge` 的官方组件。

use super::*;

pub(super) struct Group {
    pub id: &'static str,
    pub title: &'static str,
    pub items: &'static [(&'static str, &'static str, &'static str)],
}

pub(super) const GROUPS: &[Group] = &[
    Group {
        id: "extended",
        title: "原生扩展与自定义组件",
        items: &[
            ("button", "Button", "capsule"),
            ("color-picker", "ColorPicker", "paintpalette"),
            ("glass-effect", "GlassEffect", "sparkles"),
            ("link", "Link", "link"),
            ("native-dialog", "NativeDialog", "exclamationmark.bubble"),
            ("native-list", "NativeList", "list.bullet.rectangle"),
            (
                "native-sheet",
                "NativeSheet",
                "rectangle.bottomhalf.inset.filled",
            ),
            ("search-field", "SearchField", "magnifyingglass"),
            ("select", "Select", "chevron.up.chevron.down"),
            ("slider", "Slider", "slider.horizontal.3"),
            ("switch", "Switch", "switch.2"),
            ("toaster", "Toaster", "bell.badge"),
        ],
    },
    Group {
        id: "official",
        title: "NSH 官方组件",
        items: &[
            ("accordion", "Accordion", "rectangle.expand.vertical"),
            ("alert", "Alert", "info.circle"),
            ("alert-dialog", "AlertDialog", "exclamationmark.triangle"),
            ("avatar", "Avatar", "person.crop.circle"),
            ("badge", "Badge", "app.badge"),
            ("breadcrumb", "Breadcrumb", "chevron.right.2"),
            ("button-group", "ButtonGroup", "rectangle.split.3x1"),
            ("calendar", "Calendar", "calendar"),
            ("card", "Card", "rectangle.on.rectangle"),
            ("checkbox", "Checkbox", "checkmark.square"),
            ("combobox", "Combobox", "magnifyingglass.circle"),
            ("command", "Command", "command"),
            (
                "context-menu",
                "ContextMenu",
                "contextualmenu.and.cursorarrow",
            ),
            ("data-table", "DataTable", "tablecells"),
            ("date-picker", "DatePicker", "calendar.badge.clock"),
            ("description-list", "DescriptionList", "list.dash"),
            ("dialog", "Dialog", "macwindow"),
            ("dropdown-menu", "DropdownMenu", "filemenu.and.selection"),
            ("empty", "Empty", "tray"),
            ("field", "Field", "list.bullet.indent"),
            ("file-upload", "FileUpload", "arrow.up.doc"),
            (
                "filter-chip",
                "FilterChip",
                "line.3.horizontal.decrease.circle",
            ),
            ("hover-card", "HoverCard", "rectangle.badge.person.crop"),
            ("icon", "Icon", "star"),
            ("input", "Input", "character.cursor.ibeam"),
            (
                "input-group",
                "InputGroup",
                "rectangle.and.pencil.and.ellipsis",
            ),
            ("item", "Item", "rectangle.grid.1x2"),
            ("kbd", "Kbd", "keyboard"),
            ("label", "Label", "tag"),
            ("number-input", "NumberInput", "plusminus"),
            ("pagination", "Pagination", "ellipsis.rectangle"),
            ("popover", "Popover", "bubble.middle.bottom"),
            ("progress", "Progress", "chart.bar.xaxis"),
            ("radio-group", "RadioGroup", "largecircle.fill.circle"),
            (
                "resizable-panel-group",
                "ResizablePanelGroup",
                "sidebar.left",
            ),
            ("scroll-area", "ScrollArea", "scroll"),
            ("selection-bar", "SelectionBar", "checkmark.circle"),
            ("separator", "Separator", "minus"),
            ("sheet", "Sheet", "dock.rectangle"),
            ("shimmer", "Shimmer", "wand.and.stars"),
            ("skeleton", "Skeleton", "rectangle.dashed"),
            ("spinner", "Spinner", "progress.indicator"),
            ("stepper", "Stepper", "123.rectangle"),
            ("table", "Table", "list.number"),
            ("tabs", "Tabs", "square.split.2x1"),
            ("textarea", "Textarea", "text.alignleft"),
            ("time-field", "TimeField", "clock"),
            ("toggle", "Toggle", "bold"),
            ("toggle-group", "ToggleGroup", "text.alignleft"),
            ("tooltip", "Tooltip", "questionmark.circle"),
            ("tree", "Tree", "folder"),
        ],
    },
];

/// 扁平化目录清单（供测试与外部宿主枚举稳定 key，与 `GROUPS` 顺序保持一致）。
pub const CATALOG: &[(&str, &str)] = &[
    // 原生扩展与自定义组件 (12)
    ("button", "Button"),
    ("color-picker", "ColorPicker"),
    ("glass-effect", "GlassEffect"),
    ("link", "Link"),
    ("native-dialog", "NativeDialog"),
    ("native-list", "NativeList"),
    ("native-sheet", "NativeSheet"),
    ("search-field", "SearchField"),
    ("select", "Select"),
    ("slider", "Slider"),
    ("switch", "Switch"),
    ("toaster", "Toaster"),
    // NSH 官方组件 (51)
    ("accordion", "Accordion"),
    ("alert", "Alert"),
    ("alert-dialog", "AlertDialog"),
    ("avatar", "Avatar"),
    ("badge", "Badge"),
    ("breadcrumb", "Breadcrumb"),
    ("button-group", "ButtonGroup"),
    ("calendar", "Calendar"),
    ("card", "Card"),
    ("checkbox", "Checkbox"),
    ("combobox", "Combobox"),
    ("command", "Command"),
    ("context-menu", "ContextMenu"),
    ("data-table", "DataTable"),
    ("date-picker", "DatePicker"),
    ("description-list", "DescriptionList"),
    ("dialog", "Dialog"),
    ("dropdown-menu", "DropdownMenu"),
    ("empty", "Empty"),
    ("field", "Field"),
    ("file-upload", "FileUpload"),
    ("filter-chip", "FilterChip"),
    ("hover-card", "HoverCard"),
    ("icon", "Icon"),
    ("input", "Input"),
    ("input-group", "InputGroup"),
    ("item", "Item"),
    ("kbd", "Kbd"),
    ("label", "Label"),
    ("number-input", "NumberInput"),
    ("pagination", "Pagination"),
    ("popover", "Popover"),
    ("progress", "Progress"),
    ("radio-group", "RadioGroup"),
    ("resizable-panel-group", "ResizablePanelGroup"),
    ("scroll-area", "ScrollArea"),
    ("selection-bar", "SelectionBar"),
    ("separator", "Separator"),
    ("sheet", "Sheet"),
    ("shimmer", "Shimmer"),
    ("skeleton", "Skeleton"),
    ("spinner", "Spinner"),
    ("stepper", "Stepper"),
    ("table", "Table"),
    ("tabs", "Tabs"),
    ("textarea", "Textarea"),
    ("time-field", "TimeField"),
    ("toggle", "Toggle"),
    ("toggle-group", "ToggleGroup"),
    ("tooltip", "Tooltip"),
    ("tree", "Tree"),
];

pub(super) fn find_title(key: &str) -> Option<&'static str> {
    CATALOG.iter().find(|&&(k, _)| k == key).map(|&(_, t)| t)
}

pub(super) fn render(key: &str) -> AnyElement {
    match key {
        // 原生与核心扩展
        "native-list" => native::native_list().into_element(),
        "native-dialog" => native::native_dialog().into_element(),
        "native-sheet" => native::native_sheet().into_element(),
        "glass-effect" => native::glass_effect().into_element(),
        "color-picker" => native::color_picker().into_element(),
        "link" => native::link().into_element(),
        "search-field" => native::search_field().into_element(),
        // 基础操作与控件
        "button" => controls::button().into_element(),
        "button-group" => controls::button_group().into_element(),
        "switch" => controls::switch().into_element(),
        "slider" => controls::slider().into_element(),
        "checkbox" => controls::checkbox().into_element(),
        "radio-group" => controls::radio_group().into_element(),
        "toggle" => controls::toggle().into_element(),
        "toggle-group" => controls::toggle_group().into_element(),
        "icon" => controls::icon().into_element(),
        // 表单、输入与选择
        "input" => forms::input().into_element(),
        "input-group" => forms::input_group().into_element(),
        "textarea" => forms::textarea().into_element(),
        "field" => forms::field().into_element(),
        "label" => forms::label().into_element(),
        "number-input" => forms::number_input().into_element(),
        "time-field" => forms::time_field().into_element(),
        "file-upload" => forms::file_upload().into_element(),
        "select" => forms::select().into_element(),
        "combobox" => forms::combobox().into_element(),
        "calendar" => forms::calendar().into_element(),
        "date-picker" => forms::date_picker().into_element(),
        // 展示、导航与数据
        "accordion" => display::accordion().into_element(),
        "alert" => display::alert().into_element(),
        "avatar" => display::avatar().into_element(),
        "badge" => display::badge().into_element(),
        "breadcrumb" => display::breadcrumb().into_element(),
        "card" => display::card().into_element(),
        "description-list" => display::description_list().into_element(),
        "empty" => display::empty().into_element(),
        "filter-chip" => display::filter_chip().into_element(),
        "item" => display::item().into_element(),
        "kbd" => display::kbd().into_element(),
        "pagination" => display::pagination().into_element(),
        "separator" => display::separator().into_element(),
        "stepper" => display::stepper().into_element(),
        "tabs" => display::tabs().into_element(),
        "tree" => display::tree().into_element(),
        "data-table" => display::data_table().into_element(),
        "table" => display::table().into_element(),
        "resizable-panel-group" => display::resizable_panel_group().into_element(),
        "scroll-area" => display::scroll_area().into_element(),
        "selection-bar" => display::selection_bar().into_element(),
        // 浮层、菜单与反馈
        "alert-dialog" => overlays::alert_dialog().into_element(),
        "command" => overlays::command().into_element(),
        "context-menu" => overlays::context_menu().into_element(),
        "dialog" => overlays::dialog().into_element(),
        "dropdown-menu" => overlays::dropdown_menu().into_element(),
        "hover-card" => overlays::hover_card().into_element(),
        "popover" => overlays::popover().into_element(),
        "progress" => overlays::progress().into_element(),
        "sheet" => overlays::sheet().into_element(),
        "shimmer" => overlays::shimmer().into_element(),
        "skeleton" => overlays::skeleton().into_element(),
        "spinner" => overlays::spinner().into_element(),
        "toaster" => overlays::toaster().into_element(),
        "tooltip" => overlays::tooltip().into_element(),
        _ => ui::empty()
            .child(
                ui::empty_header()
                    .child(ui::empty_title().child("未找到示例"))
                    .child(ui::empty_description().child(format!("未知组件 key：{key}"))),
            )
            .into_element(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_are_two_sorted_sections_matching_catalog() {
        assert_eq!(GROUPS.len(), 2);
        assert_eq!(GROUPS[0].id, "extended");
        assert_eq!(GROUPS[1].id, "official");
        assert_eq!(GROUPS[0].items.len(), 12);
        assert_eq!(GROUPS[1].items.len(), 51);

        let mut flattened = Vec::new();
        for group in GROUPS {
            let titles: Vec<String> = group
                .items
                .iter()
                .map(|&(_, t, _)| t.to_ascii_lowercase())
                .collect();
            for pair in titles.windows(2) {
                assert!(
                    pair[0] < pair[1],
                    "group `{}` is not strictly sorted: `{}` >= `{}`",
                    group.id,
                    pair[0],
                    pair[1]
                );
            }
            for &(key, title, _) in group.items {
                flattened.push((key, title));
            }
        }
        assert_eq!(flattened.as_slice(), CATALOG);
    }
}
