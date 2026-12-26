//! 公开组件入口：完整重导出 `nsh-ui` 全部组件与基础类型，
//! 并附加本库独有的移动端原生增强与补充组件。

pub use nsh_core::prelude::{text, view};

// 完整重导出 nsh-ui 的全部组件、日期类型与基础类型（不重导出 theme 模块以避免命名冲突）。
pub use nsh_ui::chrono;
pub use nsh_ui::{
    Accordion, AccordionElement, AccordionEvent, AccordionItem, AccordionItemElement,
    AccordionItemProps, AccordionPanel, AccordionPanelElement, AccordionPanelProps, AccordionProps,
    AccordionTrigger, AccordionTriggerElement, AccordionTriggerIconSide, AccordionTriggerProps,
    Alert, AlertAction, AlertActionElement, AlertActionProps, AlertDescription,
    AlertDescriptionElement, AlertDescriptionProps, AlertDialog, AlertDialogAction,
    AlertDialogActionElement, AlertDialogCancel, AlertDialogCancelElement, AlertDialogContent,
    AlertDialogContentElement, AlertDialogContentProps, AlertDialogDescription,
    AlertDialogDescriptionElement, AlertDialogDescriptionProps, AlertDialogElement,
    AlertDialogEvent, AlertDialogFooter, AlertDialogFooterElement, AlertDialogFooterProps,
    AlertDialogHeader, AlertDialogHeaderElement, AlertDialogHeaderProps, AlertDialogMedia,
    AlertDialogMediaElement, AlertDialogMediaProps, AlertDialogProps, AlertDialogTitle,
    AlertDialogTitleElement, AlertDialogTitleProps, AlertElement, AlertProps, AlertTitle,
    AlertTitleElement, AlertTitleProps, AlertVariant, AutoComplete, Avatar, AvatarBadge,
    AvatarBadgeElement, AvatarBadgeProps, AvatarElement, AvatarEvent, AvatarGroup,
    AvatarGroupCount, AvatarGroupCountElement, AvatarGroupElement, AvatarGroupProps, AvatarProps,
    AvatarStatus, Badge, BadgeElement, BadgePresentation, BadgeProps, BadgeVariant, Breadcrumb,
    BreadcrumbElement, BreadcrumbEllipsis, BreadcrumbEllipsisElement, BreadcrumbEllipsisProps,
    BreadcrumbItem, BreadcrumbItemElement, BreadcrumbItemProps, BreadcrumbLink,
    BreadcrumbLinkElement, BreadcrumbLinkEvent, BreadcrumbLinkProps, BreadcrumbList,
    BreadcrumbListElement, BreadcrumbListProps, BreadcrumbPage, BreadcrumbPageElement,
    BreadcrumbPageProps, BreadcrumbProps, BreadcrumbSeparator, BreadcrumbSeparatorElement,
    BreadcrumbSeparatorProps, Button, ButtonElement, ButtonEvent, ButtonGroup, ButtonGroupElement,
    ButtonGroupProps, ButtonGroupSeparator, ButtonGroupSeparatorElement, ButtonGroupSeparatorProps,
    ButtonGroupText, ButtonGroupTextElement, ButtonGroupTextProps, ButtonProps, ButtonVariant,
    Calendar, CalendarElement, CalendarEntry, CalendarEvent, CalendarItemKind, CalendarProps,
    CalendarValue, Card, CardAction, CardActionElement, CardActionProps, CardContent,
    CardContentElement, CardContentProps, CardDescription, CardDescriptionElement,
    CardDescriptionProps, CardElement, CardFooter, CardFooterElement, CardFooterProps, CardHeader,
    CardHeaderElement, CardHeaderProps, CardProps, CardTitle, CardTitleElement, CardTitleProps,
    Checkbox, CheckboxApi, CheckboxElement, CheckboxEvent, CheckboxProps, Combobox,
    ComboboxElement, ComboboxEvent, ComboboxProps, Command, CommandApi, CommandDialog,
    CommandDialogElement, CommandDialogProps, CommandElement, CommandEntry, CommandEvent,
    CommandItem, CommandProps, ContextMenu, ContextMenuElement, ContextMenuEvents,
    ContextMenuProps, DataTable, DataTableAlign, DataTableApi, DataTableCell, DataTableCellClass,
    DataTableCellPosition, DataTableCellRange, DataTableClasses, DataTableColumn,
    DataTableColumnGroup, DataTableColumnMove, DataTableColumnPress, DataTableContextMenu,
    DataTableDump, DataTableElement, DataTableEvent, DataTableHeaderCell, DataTablePress,
    DataTableProps, DataTableRange, DataTableRows, DataTableSelection, DataTableSort,
    DataTableSortDirection, DataTableStyles, DataTableTarget, Date, DatePicker, DatePickerApi,
    DatePickerElement, DatePickerEvent, DatePickerIconSide, DatePickerProps, DatePickerValue,
    DateRangePreset, DateTime, DescriptionDetails, DescriptionDetailsElement,
    DescriptionDetailsProps, DescriptionItem, DescriptionItemElement, DescriptionItemProps,
    DescriptionList, DescriptionListElement, DescriptionListProps, DescriptionTerm,
    DescriptionTermElement, DescriptionTermProps, Dialog, DialogClose, DialogCloseElement,
    DialogContent, DialogContentElement, DialogContentProps, DialogDescription,
    DialogDescriptionElement, DialogDescriptionProps, DialogElement, DialogEvent, DialogFooter,
    DialogFooterElement, DialogFooterLayout, DialogFooterOrder, DialogFooterProps, DialogHeader,
    DialogHeaderAlign, DialogHeaderElement, DialogHeaderProps, DialogPlacement, DialogPresentation,
    DialogProps, DialogTitle, DialogTitleElement, DialogTitleProps, DropdownMenu,
    DropdownMenuCheckboxItem, DropdownMenuCheckboxItemElement, DropdownMenuCheckboxItemEvent,
    DropdownMenuCheckboxItemProps, DropdownMenuElement, DropdownMenuEvent, DropdownMenuGroup,
    DropdownMenuGroupElement, DropdownMenuGroupProps, DropdownMenuItem, DropdownMenuItemElement,
    DropdownMenuItemEvent, DropdownMenuItemProps, DropdownMenuLabel, DropdownMenuLabelElement,
    DropdownMenuLabelProps, DropdownMenuProps, DropdownMenuRadioGroup,
    DropdownMenuRadioGroupElement, DropdownMenuRadioGroupEvent, DropdownMenuRadioGroupProps,
    DropdownMenuRadioItem, DropdownMenuRadioItemElement, DropdownMenuRadioItemProps,
    DropdownMenuSeparator, DropdownMenuSeparatorElement, DropdownMenuSeparatorProps,
    DropdownMenuShortcut, DropdownMenuShortcutElement, DropdownMenuShortcutProps, DropdownMenuSub,
    DropdownMenuSubElement, DropdownMenuSubEvent, DropdownMenuSubProps, DropdownMenuSubTrigger,
    DropdownMenuSubTriggerElement, DropdownMenuSubTriggerProps, Empty, EmptyContent,
    EmptyContentElement, EmptyContentProps, EmptyDescription, EmptyDescriptionElement,
    EmptyDescriptionProps, EmptyElement, EmptyHeader, EmptyHeaderElement, EmptyHeaderProps,
    EmptyMedia, EmptyMediaElement, EmptyMediaProps, EmptyMediaVariant, EmptyProps, EmptyTitle,
    EmptyTitleElement, EmptyTitleProps, Field, FieldContent, FieldContentElement,
    FieldContentProps, FieldDescription, FieldDescriptionElement, FieldDescriptionProps,
    FieldElement, FieldError, FieldErrorElement, FieldErrorMessage, FieldErrorProps, FieldErrors,
    FieldGroup, FieldGroupElement, FieldGroupProps, FieldLabel, FieldLabelElement, FieldLabelProps,
    FieldLegend, FieldLegendElement, FieldLegendProps, FieldLegendVariant, FieldOrientation,
    FieldProps, FieldRef, FieldSeparator, FieldSeparatorElement, FieldSeparatorProps, FieldSet,
    FieldSetElement, FieldSetProps, FieldTitle, FieldTitleElement, FieldTitleProps, FileUpload,
    FileUploadDescription, FileUploadDescriptionElement, FileUploadDescriptionProps,
    FileUploadDropzone, FileUploadDropzoneElement, FileUploadDropzoneProps, FileUploadElement,
    FileUploadEvent, FileUploadFiles, FileUploadFilter, FileUploadItem, FileUploadItemElement,
    FileUploadItemEvent, FileUploadItemProps, FileUploadList, FileUploadListElement,
    FileUploadListProps, FileUploadProps, FileUploadTitle, FileUploadTitleElement,
    FileUploadTitleProps, FileUploadTrigger, FileUploadTriggerElement, FileUploadTriggerProps,
    FilterChip, FilterChipElement, FilterChipEvent, FilterChipProps, HourCycle, HoverCard,
    HoverCardElement, HoverCardEvent, HoverCardProps, Icon, IconElement, IconName, IconProps,
    Input, InputApi, InputCaretEvent, InputElement, InputEvent, InputGroup, InputGroupAddon,
    InputGroupAddonElement, InputGroupAddonProps, InputGroupAlign, InputGroupButton,
    InputGroupButtonElement, InputGroupButtonEvent, InputGroupButtonProps, InputGroupElement,
    InputGroupPasswordToggle, InputGroupPasswordToggleElement, InputGroupPasswordToggleEvent,
    InputGroupPasswordToggleProps, InputGroupProps, InputPasteEvent, InputPastedFile, InputProps,
    InputUnreadFile, InputVariant, Item, ItemActions, ItemActionsElement, ItemActionsProps,
    ItemContent, ItemContentElement, ItemContentProps, ItemDescription, ItemDescriptionElement,
    ItemDescriptionProps, ItemElement, ItemFooter, ItemFooterElement, ItemFooterProps, ItemGroup,
    ItemGroupElement, ItemGroupProps, ItemHeader, ItemHeaderElement, ItemHeaderProps, ItemMedia,
    ItemMediaElement, ItemMediaProps, ItemMediaVariant, ItemProps, ItemTitle, ItemTitleElement,
    ItemTitleProps, ItemVariant, Kbd, KbdElement, KbdGroup, KbdGroupElement, KbdGroupProps,
    KbdProps, Label, LabelElement, LabelProps, ListPresentation, Matcher, MenuItemCheckSide,
    MenuItemIconSide, MenuItemVariant, MenuPresentation, NumberInput, NumberInputApi,
    NumberInputControls, NumberInputElement, NumberInputEvent, NumberInputProps, Pagination,
    PaginationElement, PaginationEvent, PaginationItemKind, PaginationItemState, PaginationProps,
    PickedDate, PointerType, Popover, PopoverDescription, PopoverDescriptionElement,
    PopoverDescriptionProps, PopoverElement, PopoverEvent, PopoverHeader, PopoverHeaderElement,
    PopoverHeaderProps, PopoverProps, PopoverTitle, PopoverTitleElement, PopoverTitleProps,
    PressEvent, Progress, ProgressElement, ProgressProps, RadioGroup, RadioGroupElement,
    RadioGroupEvent, RadioGroupItem, RadioGroupItemElement, RadioGroupItemIndicator,
    RadioGroupItemProps, RadioGroupProps, ResizablePanel, ResizablePanelElement,
    ResizablePanelEvent, ResizablePanelGroup, ResizablePanelGroupElement, ResizablePanelGroupEvent,
    ResizablePanelGroupProps, ResizablePanelProps, ScrollArea, ScrollAreaElement,
    ScrollAreaOrientation, ScrollAreaProps, ScrollbarMode, Select, SelectApi, SelectCover,
    SelectElement, SelectEntry, SelectEvent, SelectItem, SelectProps, SelectTriggerIcon,
    SelectValue, SelectionBar, SelectionBarAction, SelectionBarActionElement,
    SelectionBarActionEvent, SelectionBarActionProps, SelectionBarActionVariant,
    SelectionBarElement, SelectionBarEvent, SelectionBarPlacement, SelectionBarProps,
    SelectionBarSeparator, SelectionBarSeparatorElement, SelectionBarSeparatorProps, Separator,
    SeparatorElement, SeparatorProps, Sheet, SheetClose, SheetCloseElement, SheetContent,
    SheetContentElement, SheetContentProps, SheetDescription, SheetDescriptionElement,
    SheetDescriptionProps, SheetElement, SheetEvent, SheetFooter, SheetFooterElement,
    SheetFooterLayout, SheetFooterProps, SheetHeader, SheetHeaderElement, SheetHeaderProps,
    SheetProps, SheetTitle, SheetTitleElement, SheetTitleProps, Shimmer, ShimmerElement,
    ShimmerProps, Size, Skeleton, SkeletonElement, SkeletonProps, Slider, SliderBubble,
    SliderElement, SliderEvent, SliderFormat, SliderMark, SliderProps, SliderScale, SliderValue,
    Spinner, SpinnerElement, SpinnerProps, Stepper, StepperElement, StepperEvent, StepperItem,
    StepperItemElement, StepperItemProps, StepperProps, Switch, SwitchApi, SwitchElement,
    SwitchEvent, SwitchProps, Table, TableBody, TableBodyElement, TableBodyProps, TableCaption,
    TableCaptionElement, TableCaptionProps, TableCell, TableCellElement, TableCellProps,
    TableElement, TableFooter, TableFooterElement, TableHead, TableHeadElement, TableHeader,
    TableHeaderElement, TableHeaderProps, TableProps, TableRow, TableRowElement, TableRowProps,
    Textarea, TextareaApi, TextareaElement, TextareaEvent, TextareaProps, TimeField,
    TimeFieldElement, TimeFieldEvent, TimeFieldProps, TimeOfDay, TimePrecision, ToastAnswer,
    ToastAnswerFuture, ToastAutoClose, ToastButton, ToastCloseButton, ToastDismiss, ToastEntrance,
    ToastIcon, ToastKind, ToastOffset, ToastOptions, ToastPlacement, ToastResult, Toaster,
    ToasterElement, ToasterEvent, ToasterOutlet, ToasterOutletElement, ToasterOutletProps,
    ToasterProps, Toggle, ToggleElement, ToggleEvent, ToggleGroup, ToggleGroupElement,
    ToggleGroupEvent, ToggleGroupItem, ToggleGroupItemElement, ToggleGroupItemProps,
    ToggleGroupProps, ToggleProps, ToggleVariant, Tooltip, TooltipElement, TooltipEvent,
    TooltipProps, Tree, TreeApi, TreeElement, TreeEntry, TreeEvent, TreeItem, TreeProps, YearRange,
    accordion, accordion_item, accordion_panel, accordion_trigger, alert, alert_action,
    alert_description, alert_dialog, alert_dialog_action, alert_dialog_cancel,
    alert_dialog_content, alert_dialog_description, alert_dialog_footer, alert_dialog_header,
    alert_dialog_media, alert_dialog_title, alert_title, avatar, avatar_badge, avatar_group,
    avatar_group_count, badge, breadcrumb, breadcrumb_ellipsis, breadcrumb_item, breadcrumb_link,
    breadcrumb_list, breadcrumb_page, breadcrumb_separator, button, button_group,
    button_group_separator, button_group_text, calendar, card, card_action, card_content,
    card_description, card_footer, card_header, card_title, combobox, command, command_dialog,
    context_menu, data_table, date_picker, description_details, description_item, description_list,
    description_term, dialog, dialog_close, dialog_content, dialog_description, dialog_footer,
    dialog_header, dialog_title, dismiss_toast, dropdown_menu, dropdown_menu_checkbox_item,
    dropdown_menu_group, dropdown_menu_item, dropdown_menu_label, dropdown_menu_radio_group,
    dropdown_menu_radio_item, dropdown_menu_separator, dropdown_menu_shortcut, dropdown_menu_sub,
    dropdown_menu_sub_trigger, empty, empty_content, empty_description, empty_header, empty_media,
    empty_title, field, field_content, field_description, field_error, field_group, field_label,
    field_legend, field_separator, field_set, field_title, file_upload, file_upload_description,
    file_upload_dropzone, file_upload_item, file_upload_list, file_upload_title,
    file_upload_trigger, filter_chip, hover_card, icon, input, input_group, input_group_addon,
    input_group_button, input_group_password_toggle, item, item_actions, item_content,
    item_description, item_footer, item_group, item_header, item_media, item_title, kbd, kbd_group,
    label, labels, number_input, pagination, pagination_items, popover, popover_description,
    popover_header, popover_title, progress, radio_group_item, resizable_panel,
    resizable_panel_group, scroll_area, select, selection_bar, selection_bar_action,
    selection_bar_separator, separator, set_translator, sheet, sheet_close, sheet_content,
    sheet_description, sheet_footer, sheet_header, sheet_title, shimmer, skeleton, spinner,
    stepper, stepper_item, table, table_body, table_caption, table_cell, table_footer, table_head,
    table_header, table_row, textarea, time_field, toaster_outlet, toggle_group_item, tooltip,
    tree,
};

// 官方选项卡和本库选项卡各有自己的选择上下文，子组件也按同一前缀区分。
pub use nsh_ui::{
    Tabs as NshTabs, TabsClose as NshTabsClose, TabsCloseElement as NshTabsCloseElement,
    TabsCloseProps as NshTabsCloseProps, TabsContent as NshTabsContent,
    TabsContentElement as NshTabsContentElement, TabsContentProps as NshTabsContentProps,
    TabsElement as NshTabsElement, TabsEvent as NshTabsEvent, TabsList as NshTabsList,
    TabsListElement as NshTabsListElement, TabsListOverflow as NshTabsListOverflow,
    TabsListProps as NshTabsListProps, TabsProps as NshTabsProps, TabsTrigger as NshTabsTrigger,
    TabsTriggerElement as NshTabsTriggerElement, TabsTriggerEvent as NshTabsTriggerEvent,
    TabsTriggerProps as NshTabsTriggerProps, TabsVariant as NshTabsVariant,
    tabs_close as nsh_tabs_close, tabs_content as nsh_tabs_content, tabs_list as nsh_tabs_list,
    tabs_trigger as nsh_tabs_trigger,
};

pub mod haptics;
pub mod tabs;
pub use tabs::*;
pub mod dropdown;
pub use dropdown::*;
pub mod color_picker;
pub use color_picker::*;
pub mod glass_effect;
pub use glass_effect::*;
pub mod link;
pub use link::*;
pub mod native_dialog;
pub use native_dialog::*;
pub mod native_list;
pub use native_list::*;
#[cfg(target_os = "android")]
mod android_drawable;
pub mod native_select;
pub use native_select::*;
pub mod native_sheet;
pub use native_sheet::*;
mod toast;
pub use toast::*;
pub mod native_toast;
pub use native_toast::*;
pub mod search_field;
pub use search_field::*;
pub mod system_controls;
pub use system_controls::*;

/// 跨平台应用根窗口：
/// - 桌面端使用 `nsh_core::element::desktop::window()` 承载窗口标题与多窗口能力；
/// - 移动端（iOS / Android）单表面直接返回内容视图，避免外层透明包装导致
///   iOS `UIWindow` 无法跟踪页面根背景色（旋转屏幕或转场时露白底）。
pub fn app_window<F, E>(
    id: impl Into<String>,
    title: impl nsh_core::prelude::IntoReactive<String>,
    content: F,
) -> nsh_core::prelude::AnyElement
where
    F: Fn() -> E + 'static,
    E: nsh_core::prelude::IntoElement,
{
    #[cfg(any(target_os = "ios", target_os = "android"))]
    {
        let _ = (id, title);
        nsh_core::prelude::IntoElement::into_element(content())
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        nsh_core::prelude::IntoElement::into_element(
            nsh_core::element::desktop::window()
                .id(id)
                .title(title)
                .content(content),
        )
    }
}
