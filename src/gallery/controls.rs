//! 基础操作与选择控件示例（`nsh-longbridge` + 移动端系统控件扩展）：
//! `Button`、`ButtonGroup`、`Switch`、`Slider`、`Checkbox`、`RadioGroup`、`Toggle`、`ToggleGroup`、`Icon`。

use super::{note, row, section};
use crate::{
    theme::theme,
    ui::{self, ButtonVariant, IconName, Size, SliderValue, SystemButtonStyle::*},
};
use nsh_core::prelude::*;
use std::time::Duration;

pub(super) fn button() -> impl IntoElement {
    let count = signal(0u32);
    let saving = signal(false);
    let increment = move || count.update(|v| *v += 1);

    let mut variants = row();
    for (label, variant) in [
        ("主要操作", ButtonVariant::Default),
        ("次要操作", ButtonVariant::Secondary),
        ("描边操作", ButtonVariant::Outline),
        ("轻量操作", ButtonVariant::Ghost),
        ("删除内容", ButtonVariant::Destructive),
        ("链接按钮", ButtonVariant::Link),
    ] {
        variants = variants.child(
            ui::button()
                .variant(variant)
                .on_press(move |_: &_| increment())
                .child(label),
        );
    }

    let mut sizes = row();
    for (label, size) in [
        ("XS", Size::Xs),
        ("SM", Size::Sm),
        ("MD", Size::Md),
        ("LG", Size::Lg),
    ] {
        sizes = sizes.child(
            ui::button()
                .size(size)
                .on_press(move |_: &_| increment())
                .child(label),
        );
    }

    view()
        .gap_4()
        .child(
            section("变体与按压缩放动效").child(
                ui::card_content()
                    .gap_3()
                    .child(variants)
                    .child(text(move || format!("已完成 {} 次操作", count.get()))),
            ),
        )
        .child(section("四档尺寸").child(ui::card_content().child(sizes)))
        .child(
            section("图标、加载与禁用").child(
                ui::card_content().gap_3().child(
                    row()
                        .child(
                            ui::button()
                                .icon(IconName::Plus)
                                .on_press(move |_: &_| increment())
                                .child("新建项目"),
                        )
                        .child(
                            ui::button()
                                .variant(ui::ButtonVariant::Outline)
                                .icon_end(IconName::ArrowRight)
                                .on_press(move |_: &_| increment())
                                .child("下一步"),
                        )
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Ghost)
                                .icon_only(true)
                                .icon(IconName::Settings)
                                .accessibility_label("设置")
                                .on_press(move |_: &_| increment()),
                        )
                        .child(
                            ui::button()
                                .loading(saving)
                                .on_press(move |_: &_| {
                                    if saving.get() {
                                        return;
                                    }
                                    saving.set(true);
                                    set_timeout(Duration::from_millis(700), move || {
                                        saving.set(false);
                                        increment();
                                    });
                                })
                                .child(text(move || {
                                    if saving.get() {
                                        "正在保存…"
                                    } else {
                                        "保存更改"
                                    }
                                })),
                        )
                        .child(ui::button().disabled(true).child("暂无权限")),
                ),
            ),
        )
        .child(
            section("移动端系统按钮与 iOS 26 液态玻璃").child(
                ui::card_content()
                    .gap_3()
                    .child(note(
                        "iOS 26+ 使用 UIKit Glass / ProminentGlass，低版本 iOS 与 Android 使用系统按钮，桌面端回退 nsh-longbridge::Button。",
                    ))
                    .child(
                        row()
                            .child(ui::system_button("Native Button", Standard, false, increment))
                            .child(ui::system_button_with_size(
                                "Glass",
                                Glass,
                                false,
                                (120., 44.),
                                Some("sparkles"),
                                increment,
                            ))
                            .child(ui::system_button_with_size(
                                "收藏",
                                ProminentGlass,
                                false,
                                (120., 44.),
                                Some("heart.fill"),
                                increment,
                            )),
                    ),
            ),
        )
}

pub(super) fn button_group() -> impl IntoElement {
    let last = signal("尚未操作");
    view().gap_4().child(
        section("ButtonGroup 组合按钮与 Split Button").child(
            ui::card_content()
                .gap_3()
                .child(
                    row()
                        .child(
                            ui::button_group()
                                .accessibility_label("历史记录")
                                .child(
                                    ui::button()
                                        .variant(ButtonVariant::Outline)
                                        .on_press(move |_: &_| last.set("撤销"))
                                        .child("撤销"),
                                )
                                .child(
                                    ui::button()
                                        .variant(ButtonVariant::Outline)
                                        .on_press(move |_: &_| last.set("重做"))
                                        .child("重做"),
                                ),
                        )
                        .child(
                            ui::button_group()
                                .accessibility_label("保存操作")
                                .child(
                                    ui::button()
                                        .on_press(move |_: &_| last.set("保存"))
                                        .child("保存"),
                                )
                                .child(ui::button_group_separator())
                                .child(
                                    ui::dropdown_menu()
                                        .trigger(
                                            ui::button()
                                                .icon_only(true)
                                                .icon(IconName::ChevronDown)
                                                .accessibility_label("更多保存选项"),
                                        )
                                        .child(
                                            ui::dropdown_menu_item()
                                                .on_select(move || last.set("另存为"))
                                                .child("另存为…"),
                                        )
                                        .child(
                                            ui::dropdown_menu_item()
                                                .on_select(move || last.set("导出 PDF"))
                                                .child("导出 PDF"),
                                        ),
                                ),
                        ),
                )
                .child(text(move || format!("最近动作：{}", last.get()))),
        ),
    )
}

pub(super) fn switch() -> impl IntoElement {
    let shared = signal(true);
    let notify = signal(true);
    let mut sizes = row();
    for (size, label) in [
        (Size::Xs, "XS"),
        (Size::Sm, "SM"),
        (Size::Md, "MD"),
        (Size::Lg, "LG"),
    ] {
        sizes = sizes.child(
            ui::switch()
                .size(size)
                .accessibility_label(label)
                .checked(shared)
                .on_change(move |v: &bool| shared.set(*v))
                .child(label),
        );
    }

    let mut systems = ui::card_content().gap_3();
    for (label, initial, disabled) in [
        ("飞行模式", false, false),
        ("后台同步", true, false),
        ("受管理的设置", true, true),
    ] {
        let value = signal(initial);
        systems = systems.child(ui::system_switch(
            label,
            move || value.get(),
            disabled,
            move |v| value.set(v),
        ));
    }

    view()
        .gap_4()
        .child(
            section("基础开关（nsh-longbridge）").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::switch()
                            .checked(notify)
                            .on_change(move |v: &bool| notify.set(*v))
                            .child("接收通知"),
                    )
                    .child(
                        ui::switch()
                            .checked(true)
                            .disabled(true)
                            .child("禁用且开启"),
                    ),
            ),
        )
        .child(
            section("四档尺寸联动").child(
                ui::card_content()
                    .gap_3()
                    .child(note("四档尺寸共用同一个受控布尔状态。"))
                    .child(sizes),
            ),
        )
        .child(
            section(if cfg!(any(target_os = "ios", target_os = "android")) {
                "移动端系统原生开关"
            } else {
                "系统开关（桌面端回退 nsh-longbridge）"
            })
            .child(systems),
        )
}

pub(super) fn slider() -> impl IntoElement {
    let volume = signal(30.);
    let finished = signal(30.);
    let range = signal(SliderValue::Range(20., 75.));
    let sys_val = signal(50.);

    view()
        .gap_4()
        .child(
            section("基础滑块与气泡").child(
                ui::card_content()
                    .gap_3()
                    .child(text(move || {
                        format!("音量 {} · 结束值 {}", volume.get(), finished.get())
                    }))
                    .child(
                        ui::slider()
                            .accessibility_label("音量")
                            .bubble(ui::SliderBubble::Auto)
                            .marks(vec![
                                ui::SliderMark::new(0.).label("0"),
                                ui::SliderMark::new(50.).label("50"),
                                ui::SliderMark::new(100.).label("100"),
                            ])
                            .value(move || Some(SliderValue::Single(volume.get())))
                            .on_change(move |v: &SliderValue| volume.set(v.end()))
                            .on_change_end(move |v: &SliderValue| finished.set(v.end())),
                    )
                    .child(
                        row()
                            .child(
                                ui::button()
                                    .variant(ButtonVariant::Secondary)
                                    .size(Size::Sm)
                                    .on_press(move |_: &_| {
                                        volume.set(0.);
                                        finished.set(0.);
                                    })
                                    .child("静音"),
                            )
                            .child(
                                ui::button()
                                    .variant(ButtonVariant::Secondary)
                                    .size(Size::Sm)
                                    .on_press(move |_: &_| {
                                        volume.set(50.);
                                        finished.set(50.);
                                    })
                                    .child("恢复"),
                            )
                            .child(
                                ui::button()
                                    .variant(ButtonVariant::Secondary)
                                    .size(Size::Sm)
                                    .on_press(move |_: &_| {
                                        volume.set(100.);
                                        finished.set(100.);
                                    })
                                    .child("最大"),
                            ),
                    ),
            ),
        )
        .child(
            section("双滑块区间").child(
                ui::card_content()
                    .gap_3()
                    .child(text(move || {
                        let v = range.get();
                        format!("区间 {:.0} – {:.0}", v.start(), v.end())
                    }))
                    .child(
                        ui::slider()
                            .step(5.)
                            .start_accessibility_label("下限")
                            .accessibility_label("上限")
                            .value(move || Some(range.get()))
                            .on_change(move |v: &SliderValue| range.set(*v)),
                    )
                    .child(
                        ui::slider()
                            .disabled(true)
                            .accessibility_label("锁定音量")
                            .default_value(SliderValue::Single(40.)),
                    ),
            ),
        )
        .child(
            section("移动端系统滑块").child(
                ui::card_content()
                    .gap_3()
                    .child(text(move || format!("系统滑块值 {:.0}", sys_val.get())))
                    .child(ui::system_slider(
                        "系统滑块",
                        move || sys_val.get(),
                        1.,
                        false,
                        move |v| sys_val.set(v),
                    )),
            ),
        )
}

pub(super) fn checkbox() -> impl IntoElement {
    let agreed = signal(false);
    let mixed = signal(true);

    view().gap_4().child(
        section("Checkbox 复选框").child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::checkbox()
                        .checked(agreed)
                        .on_change(move |v: &bool| agreed.set(*v))
                        .child("接收产品更新"),
                )
                .child(
                    ui::checkbox()
                        .indeterminate(mixed)
                        .checked(false)
                        .on_change(move |_: &bool| mixed.update(|v| *v = !*v))
                        .child("半选状态（indeterminate）"),
                )
                .child(ui::checkbox().checked(true).disabled(true).child("禁用项"))
                .child(text(move || {
                    if agreed.get() {
                        "已订阅"
                    } else {
                        "未订阅"
                    }
                })),
        ),
    )
}

pub(super) fn radio_group() -> impl IntoElement {
    let plan = signal(Some(SharedString::from("standard")));

    view().gap_4().child(
        section("RadioGroup 单选组").child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::radio_group()
                        .accessibility_label("配送方式")
                        .value(move || plan.get())
                        .on_change(move |v: &SharedString| plan.set(Some(v.clone())))
                        .child(ui::radio_group_item().value("standard").child("标准配送"))
                        .child(ui::radio_group_item().value("express").child("快速配送"))
                        .child(
                            ui::radio_group_item()
                                .value("overnight")
                                .disabled(true)
                                .child("次晨达（暂不可用）"),
                        ),
                )
                .child(text(move || match plan.get().as_deref() {
                    Some("express") => "已选择快速配送",
                    _ => "已选择标准配送",
                })),
        ),
    )
}

pub(super) fn toggle() -> impl IntoElement {
    let bold = signal(false);

    view().gap_4().child(
        section("Toggle 切换按钮").child(
            ui::card_content()
                .gap_3()
                .child(
                    row()
                        .child(
                            ui::toggle()
                                .variant(ui::ToggleVariant::Outline)
                                .pressed(bold)
                                .on_change(move |v: &bool| bold.set(*v))
                                .accessibility_label("粗体")
                                .child("粗体"),
                        )
                        .child(
                            ui::toggle()
                                .variant(ui::ToggleVariant::Outline)
                                .disabled(true)
                                .pressed(true)
                                .child("禁用保持"),
                        ),
                )
                .child(text(move || if bold.get() { "已启用" } else { "未启用" })),
        ),
    )
}

pub(super) fn toggle_group() -> impl IntoElement {
    let formats = signal(vec![SharedString::from("bold")]);
    let align = signal(SharedString::from("left"));

    view()
        .gap_4()
        .child(
            section("多选 ToggleGroup").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::toggle_group()
                            .multiple(true)
                            .variant(ui::ToggleVariant::Outline)
                            .value(move || Some(formats.get()))
                            .on_change(move |v: &Vec<SharedString>| formats.set(v.clone()))
                            .accessibility_label("文本格式")
                            .child(ui::toggle_group_item().value("bold").child("粗体"))
                            .child(ui::toggle_group_item().value("italic").child("斜体"))
                            .child(ui::toggle_group_item().value("underline").child("下划线")),
                    )
                    .child(text(move || {
                        let list = formats.get();
                        if list.is_empty() {
                            "已选：无".into()
                        } else {
                            format!(
                                "已选：{}",
                                list.iter()
                                    .map(AsRef::as_ref)
                                    .collect::<Vec<_>>()
                                    .join("、")
                            )
                        }
                    })),
            ),
        )
        .child(
            section("单选 ToggleGroup").child(
                ui::card_content().gap_3().child(
                    ui::toggle_group()
                        .variant(ui::ToggleVariant::Outline)
                        .size(Size::Sm)
                        .value(move || Some(vec![align.get()]))
                        .on_change(move |v: &Vec<SharedString>| {
                            if let Some(first) = v.first() {
                                align.set(first.clone());
                            }
                        })
                        .accessibility_label("对齐方式")
                        .child(ui::toggle_group_item().value("left").child("左对齐"))
                        .child(ui::toggle_group_item().value("center").child("居中"))
                        .child(ui::toggle_group_item().value("right").child("右对齐")),
                ),
            ),
        )
}

pub(super) fn icon() -> impl IntoElement {
    let icons = [
        ("Plus", IconName::Plus),
        ("Search", IconName::Search),
        ("Settings", IconName::Settings),
        ("Check", IconName::Check),
        ("CircleCheck", IconName::CircleCheck),
        ("Info", IconName::Info),
        ("TriangleAlert", IconName::TriangleAlert),
        ("OctagonX", IconName::OctagonX),
        ("Folder", IconName::Folder),
        ("File", IconName::File),
        ("User", IconName::User),
        ("Calendar", IconName::Calendar),
        ("Copy", IconName::Copy),
        ("Download", IconName::Download),
        ("Upload", IconName::Upload),
        ("Trash2", IconName::Trash2),
    ];

    let mut grid = row().gap_3();
    for (name, icon_name) in icons {
        grid = grid.child(
            view()
                .w(px(92.))
                .p_2()
                .gap_1()
                .items_center()
                .rounded(px(8.))
                .border_1()
                .border_color(|| theme().border)
                .child(ui::icon().name(icon_name).size(Size::Lg))
                .child(
                    text(name)
                        .text_size(px(11.))
                        .text_color(|| theme().muted_foreground),
                ),
        );
    }

    view().gap_4().child(
        section("Icon（内置 Lucide 图标，自动继承文字色）").child(ui::card_content().child(grid)),
    )
}
