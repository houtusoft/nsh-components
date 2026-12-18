//! 表单、输入与选择器示例（`nsh-longbridge` + 移动端 `native_select` 扩展）：
//! `Input`、`InputGroup`、`Textarea`、`Field`、`Label`、`NumberInput`、`TimeField`、`FileUpload`、`Select`、`Combobox`、`Calendar`、`DatePicker`。

use super::{note, row, section};
use crate::ui::{
    self, CalendarValue, Date, DatePickerValue, DateTime, FieldErrors, FileUploadFiles,
    FileUploadFilter, HourCycle, IconName, InputGroupAlign, PickedDate, SelectItem, SelectMode,
    SelectValue, Size, TimeOfDay, TimePrecision,
    chrono::{NaiveDate, NaiveTime},
};
use nsh_core::prelude::*;

pub(super) fn input() -> impl IntoElement {
    let name = signal(String::new());
    view().gap_4().child(
        section("Input 文本输入框").child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::input()
                        .placeholder("输入组件名称")
                        .accessibility_label("组件名称")
                        .value(move || Some(SharedString::from(name.get())))
                        .on_change(move |v: &String| name.set(v.clone())),
                )
                .child(text(move || {
                    if name.get().is_empty() {
                        "等待输入…".into()
                    } else {
                        format!("当前输入：{}", name.get())
                    }
                }))
                .child(
                    ui::input()
                        .disabled(true)
                        .default_value("禁用状态")
                        .accessibility_label("禁用输入"),
                )
                .child(
                    ui::input()
                        .readonly(true)
                        .default_value("只读状态")
                        .accessibility_label("只读输入"),
                ),
        ),
    )
}

pub(super) fn input_group() -> impl IntoElement {
    let url = signal(String::from("nsh.dev"));
    view().gap_4().child(
        section("前后缀与密码显隐").child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::input_group()
                        .child(
                            ui::input_group_addon()
                                .align(InputGroupAlign::InlineStart)
                                .child("https://"),
                        )
                        .child(
                            ui::input()
                                .value(move || Some(SharedString::from(url.get())))
                                .on_change(move |v: &String| url.set(v.clone()))
                                .accessibility_label("站点地址"),
                        )
                        .child(
                            ui::input_group_addon()
                                .align(InputGroupAlign::InlineEnd)
                                .child(ui::kbd().child("⌘K")),
                        ),
                )
                .child(
                    ui::input_group()
                        .child(
                            ui::input()
                                .masked(true)
                                .default_value("secret-pass")
                                .accessibility_label("登录密码"),
                        )
                        .child(
                            ui::input_group_addon()
                                .align(InputGroupAlign::InlineEnd)
                                .child(ui::input_group_password_toggle()),
                        ),
                ),
        ),
    )
}

pub(super) fn textarea() -> impl IntoElement {
    let content = signal(String::new());
    view().gap_4().child(
        section("Textarea 多行输入").child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::textarea()
                        .placeholder("写下本周的项目进展…")
                        .accessibility_label("项目进展")
                        .value(move || Some(SharedString::from(content.get())))
                        .on_change(move |v: &String| content.set(v.clone())),
                )
                .child(text(move || {
                    format!("已输入 {} 字", content.get().chars().count())
                })),
        ),
    )
}

pub(super) fn field() -> impl IntoElement {
    let email = signal(String::new());
    let invalid = move || email.with(|v| !v.is_empty() && (!v.contains('@') || !v.contains('.')));

    view().gap_4().child(
        section("Field 表单校验字段").child(
            ui::card_content().child(
                ui::field_group().child(
                    ui::field()
                        .invalid(invalid)
                        .child(ui::field_label().child("通知邮箱"))
                        .child(
                            ui::input()
                                .placeholder("name@example.com")
                                .accessibility_label("通知邮箱")
                                .value(move || Some(SharedString::from(email.get())))
                                .on_change(move |v: &String| email.set(v.clone())),
                        )
                        .child(ui::field_description().child("此地址仅用于重要通知。"))
                        .child(ui::field_error().errors(move || {
                            if invalid() {
                                ["请输入有效的电子邮箱地址。"].into_iter().collect()
                            } else {
                                FieldErrors::default()
                            }
                        })),
                ),
            ),
        ),
    )
}

pub(super) fn label() -> impl IntoElement {
    let field_ref = component_ref::<ui::Input>();
    view().gap_4().child(
        section("Label 聚焦绑定").child(
            ui::card_content()
                .gap_2()
                .child(ui::label().html_for(field_ref).child("工作区名称"))
                .child(
                    ui::input()
                        .component_ref(&field_ref)
                        .placeholder("点击上方标签可聚焦此处")
                        .accessibility_label("工作区名称"),
                ),
        ),
    )
}

pub(super) fn number_input() -> impl IntoElement {
    let quantity = signal(Some(2.0_f64));
    view().gap_4().child(
        section("NumberInput 数值步进").child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::number_input()
                        .value(move || quantity.get())
                        .on_change(move |v: &Option<f64>| quantity.set(*v))
                        .min(1.0)
                        .max(99.0)
                        .accessibility_label("数量"),
                )
                .child(text(move || format!("当前数量：{:?}", quantity.get()))),
        ),
    )
}

pub(super) fn time_field() -> impl IntoElement {
    let alarm = signal(TimeOfDay(NaiveTime::from_hms_opt(9, 30, 0).unwrap()));
    view().gap_4().child(
        section("TimeField 时间输入").child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::time_field()
                        .value(move || Some(alarm.get()))
                        .on_change(move |v: &TimeOfDay| alarm.set(*v))
                        .precision(TimePrecision::Minute)
                        .hour_cycle(Some(HourCycle::H23))
                        .accessibility_label("提醒时间"),
                )
                .child(text(move || {
                    format!("已选时间：{}", alarm.get().0.format("%H:%M"))
                })),
        ),
    )
}

pub(super) fn file_upload() -> impl IntoElement {
    let files = signal(Vec::<String>::new());
    view().gap_4().child(
        section("FileUpload 文件上传").child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::file_upload()
                        .multiple(true)
                        .limit(5)
                        .accept(vec![FileUploadFilter::new("文档", ["md", "pdf", "txt"])])
                        .on_files(move |e: &FileUploadFiles| {
                            files.update(|list| {
                                list.extend(e.files.iter().map(|f| f.name.clone()));
                                list.extend(e.uris.iter().cloned());
                            });
                        })
                        .child(
                            ui::file_upload_dropzone()
                                .child(ui::file_upload_title().child("点击选择或拖入文件"))
                                .child(
                                    ui::file_upload_description()
                                        .child("支持 Markdown / PDF / TXT，最多 5 个"),
                                ),
                        ),
                )
                .child(text(move || format!("已选择 {} 个文件", files.get().len()))),
        ),
    )
}

pub(super) fn select() -> impl IntoElement {
    let standard_val = signal(Some(SharedString::from("ocean")));
    let native_val = signal(Some(SharedString::from("system")));
    let sheet_val = signal(None::<SharedString>);

    let theme_items = vec![
        SelectItem::new("ocean", "海洋蓝").group("冷色调"),
        SelectItem::new("aqua", "青碧色").group("冷色调"),
        SelectItem::new("sakura", "樱花粉").group("暖色调"),
        SelectItem::new("sunset", "日落橙").group("暖色调"),
        SelectItem::new("locked", "锁定项").disabled(true),
    ];
    let mode_items = vec![
        SelectItem::new("light", "浅色"),
        SelectItem::new("dark", "深色"),
        SelectItem::new("system", "跟随系统"),
    ];

    view()
        .gap_4()
        .child(
            section("Select（nsh-longbridge 标准选择器）").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::select()
                            .w_full()
                            .searchable(true)
                            .cleanable(true)
                            .placeholder("选择配色方案")
                            .accessibility_label("配色方案")
                            .items(theme_items.clone())
                            .value(move || SelectValue::Controlled(standard_val.get()))
                            .on_change(move |v: &Option<SharedString>| standard_val.set(v.clone())),
                    )
                    .child(text(move || {
                        format!("当前选择：{}", standard_val.get().as_deref().unwrap_or("未选择"))
                    })),
            ),
        )
        .child(
            section("NativeSelect（移动端系统菜单 / Wheel / Sheet / Dialog）").child(
                ui::card_content()
                    .gap_3()
                    .child(note(
                        "iOS 支持 Dropdown、Wheel 与原生 Sheet，Android 支持 Dropdown 与 Dialog；桌面端自动回退 nsh-longbridge::Select。",
                    ))
                    .child(
                        ui::native_select(mode_items.clone())
                            .mode(SelectMode::Auto)
                            .placeholder("外观模式（Auto）")
                            .bind(
                                move || native_val.get(),
                                move |id| native_val.set(Some(id)),
                            ),
                    )
                    .child(
                        ui::native_select(mode_items.clone())
                            .mode(SelectMode::Sheet)
                            .placeholder("以 Sheet 弹出选择")
                            .bind(
                                move || sheet_val.get(),
                                move |id| sheet_val.set(Some(id)),
                            ),
                    )
                    .child(
                        ui::native_select(mode_items)
                            .mode(SelectMode::Wheel)
                            .native_trigger(true)
                            .placeholder("iOS Wheel 滚轮选择")
                            .bind(
                                move || native_val.get(),
                                move |id| native_val.set(Some(id)),
                            ),
                    )
                    .child(text(move || {
                        format!(
                            "Auto/Wheel：{} · Sheet：{}",
                            native_val.get().as_deref().unwrap_or("未选择"),
                            sheet_val.get().as_deref().unwrap_or("未选择")
                        )
                    })),
            ),
        )
}

pub(super) fn combobox() -> impl IntoElement {
    let selected = signal(vec![SharedString::from("rust")]);
    let items = vec![
        SelectItem::new("rust", "Rust"),
        SelectItem::new("swift", "Swift"),
        SelectItem::new("kotlin", "Kotlin"),
        SelectItem::new("ts", "TypeScript"),
    ];

    view().gap_4().child(
        section("Combobox 可搜索多选").child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::combobox()
                        .w_full()
                        .multiple(true)
                        .cleanable(true)
                        .items(items)
                        .value(move || Some(selected.get()))
                        .on_change(move |v: &Vec<SharedString>| selected.set(v.clone()))
                        .placeholder("搜索并选择技术栈")
                        .accessibility_label("技术栈"),
                )
                .child(text(move || format!("已选 {} 项", selected.get().len()))),
        ),
    )
}

pub(super) fn calendar() -> impl IntoElement {
    let day = signal(Date::from(NaiveDate::from_ymd_opt(2026, 12, 19).unwrap()));
    view().gap_4().child(
        section("Calendar 日历").child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::calendar()
                        .value(move || CalendarValue::Controlled(day.get()))
                        .on_change(move |d: &Date| day.set(*d)),
                )
                .child(text(move || format!("当前日期：{:?}", day.get()))),
        ),
    )
}

pub(super) fn date_picker() -> impl IntoElement {
    let due = signal(DateTime::Single(None));
    view().gap_4().child(
        section("DatePicker 日期选择器").child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::date_picker()
                        .size(Size::Md)
                        .time_precision(Some(TimePrecision::Minute))
                        .value(move || DatePickerValue::Controlled(due.get()))
                        .on_change(move |picked: &PickedDate| due.set(picked.value))
                        .accessibility_label("截止日期"),
                )
                .child(
                    row()
                        .child(ui::icon().name(IconName::Calendar).size(Size::Sm))
                        .child(text(move || format!("当前值：{:?}", due.get()))),
                ),
        ),
    )
}
