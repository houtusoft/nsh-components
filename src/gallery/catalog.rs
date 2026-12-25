//! 组件目录单一数据源：完整覆盖 `nsh-ui` 全部 56 组件 + 本库 9 项专属组件（共 65 项）。
//!
//! 列表分为两组，每组内部严格按组件名称字母升序排列：
//! 1. **原生扩展与自定义组件（14 项）**：当前仓库新增或提供移动端原生/定制扩展能力的组件。
//! 2. **NSH 官方组件（51 项）**：使用 `nsh-ui` 的官方组件。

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
            ("dropdown", "Dropdown", "filemenu.and.selection"),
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
            ("tabs", "Tabs", "square.split.2x1"),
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
            ("nsh-tabs", "NshTabs", "square.split.2x1"),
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
    // 原生扩展与自定义组件 (14)
    ("button", "Button"),
    ("color-picker", "ColorPicker"),
    ("dropdown", "Dropdown"),
    ("glass-effect", "GlassEffect"),
    ("link", "Link"),
    ("native-dialog", "NativeDialog"),
    ("native-list", "NativeList"),
    ("native-sheet", "NativeSheet"),
    ("search-field", "SearchField"),
    ("select", "Select"),
    ("slider", "Slider"),
    ("switch", "Switch"),
    ("tabs", "Tabs"),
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
    ("nsh-tabs", "NshTabs"),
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
        // 原生扩展与自定义组件 (14)
        "button" => pages::button::render().into_element(),
        "color-picker" => pages::color_picker::render().into_element(),
        "dropdown" => pages::dropdown::render().into_element(),
        "glass-effect" => pages::glass_effect::render().into_element(),
        "link" => pages::link::render().into_element(),
        "native-dialog" => pages::native_dialog::render().into_element(),
        "native-list" => pages::native_list::render().into_element(),
        "native-sheet" => pages::native_sheet::render().into_element(),
        "search-field" => pages::search_field::render().into_element(),
        "select" => pages::select::render().into_element(),
        "slider" => pages::slider::render().into_element(),
        "switch" => pages::switch::render().into_element(),
        "tabs" => pages::tabs::render().into_element(),
        "toaster" => pages::toaster::render().into_element(),
        // NSH 官方组件 (51)
        "accordion" => pages::accordion::render().into_element(),
        "alert" => pages::alert::render().into_element(),
        "alert-dialog" => pages::alert_dialog::render().into_element(),
        "avatar" => pages::avatar::render().into_element(),
        "badge" => pages::badge::render().into_element(),
        "breadcrumb" => pages::breadcrumb::render().into_element(),
        "button-group" => pages::button_group::render().into_element(),
        "calendar" => pages::calendar::render().into_element(),
        "card" => pages::card::render().into_element(),
        "checkbox" => pages::checkbox::render().into_element(),
        "combobox" => pages::combobox::render().into_element(),
        "command" => pages::command::render().into_element(),
        "context-menu" => pages::context_menu::render().into_element(),
        "data-table" => pages::data_table::render().into_element(),
        "date-picker" => pages::date_picker::render().into_element(),
        "description-list" => pages::description_list::render().into_element(),
        "dialog" => pages::dialog::render().into_element(),
        "dropdown-menu" => pages::dropdown_menu::render().into_element(),
        "empty" => pages::empty::render().into_element(),
        "field" => pages::field::render().into_element(),
        "file-upload" => pages::file_upload::render().into_element(),
        "filter-chip" => pages::filter_chip::render().into_element(),
        "hover-card" => pages::hover_card::render().into_element(),
        "icon" => pages::icon::render().into_element(),
        "input" => pages::input::render().into_element(),
        "input-group" => pages::input_group::render().into_element(),
        "item" => pages::item::render().into_element(),
        "kbd" => pages::kbd::render().into_element(),
        "label" => pages::label::render().into_element(),
        "nsh-tabs" => pages::nsh_tabs::render().into_element(),
        "number-input" => pages::number_input::render().into_element(),
        "pagination" => pages::pagination::render().into_element(),
        "popover" => pages::popover::render().into_element(),
        "progress" => pages::progress::render().into_element(),
        "radio-group" => pages::radio_group::render().into_element(),
        "resizable-panel-group" => pages::resizable_panel_group::render().into_element(),
        "scroll-area" => pages::scroll_area::render().into_element(),
        "selection-bar" => pages::selection_bar::render().into_element(),
        "separator" => pages::separator::render().into_element(),
        "sheet" => pages::sheet::render().into_element(),
        "shimmer" => pages::shimmer::render().into_element(),
        "skeleton" => pages::skeleton::render().into_element(),
        "spinner" => pages::spinner::render().into_element(),
        "stepper" => pages::stepper::render().into_element(),
        "table" => pages::table::render().into_element(),
        "textarea" => pages::textarea::render().into_element(),
        "time-field" => pages::time_field::render().into_element(),
        "toggle" => pages::toggle::render().into_element(),
        "toggle-group" => pages::toggle_group::render().into_element(),
        "tooltip" => pages::tooltip::render().into_element(),
        "tree" => pages::tree::render().into_element(),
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
        assert_eq!(GROUPS[0].items.len(), 14);
        assert_eq!(GROUPS[1].items.len(), 51);

        assert!(GROUPS[0].items.iter().any(|item| item.0 == "tabs"));
        assert!(GROUPS[1].items.iter().any(|item| item.0 == "nsh-tabs"));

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
