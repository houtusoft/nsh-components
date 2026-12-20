//! 基础操作与选择控件示例（`nsh-longbridge` + 移动端系统控件扩展，对标 `rn-ui-kit` 示例丰富度）：
//! `Button`、`ButtonGroup`、`Switch`、`Slider`、`Checkbox`、`RadioGroup`、`Toggle`、`ToggleGroup`、`Icon`。

use super::{note, row, section, section_desc};
use crate::{
    theme::theme,
    ui::{self, ButtonVariant, IconName, Size, SliderValue, SystemButtonStyle::*, ToggleVariant},
};
use nsh_core::{geometry::Axis, prelude::*};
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
        ("极小 XS", Size::Xs),
        ("小按钮 SM", Size::Sm),
        ("中按钮 MD", Size::Md),
        ("大按钮 LG", Size::Lg),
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
            section_desc("操作层级", "涵盖六种标准变体与按压缩放动效。").child(
                ui::card_content()
                    .gap_3()
                    .child(variants)
                    .child(text(move || format!("已完成 {} 次操作", count.get()))),
            ),
        )
        .child(section("四档尺寸").child(ui::card_content().child(sizes)))
        .child(
            section_desc("禁用与加载", "加载态自动显示旋转指示器并阻止重复触发。").child(
                ui::card_content().gap_3().child(
                    row()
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
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Secondary)
                                .loading(true)
                                .child("正在同步"),
                        )
                        .child(ui::button().disabled(true).child("暂无权限"))
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Destructive)
                                .disabled(true)
                                .child("暂不可删除"),
                        )
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Outline)
                                .invalid(true)
                                .on_press(move |_: &_| increment())
                                .child("校验失败态"),
                        ),
                ),
            ),
        )
        .child(
            section("图标与文字").child(
                ui::card_content().child(
                    row()
                        .child(
                            ui::button()
                                .icon(IconName::Plus)
                                .on_press(move |_: &_| increment())
                                .child("添加成员"),
                        )
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Secondary)
                                .icon_end(IconName::Download)
                                .on_press(move |_: &_| increment())
                                .child("下载文件"),
                        )
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Outline)
                                .icon_end(IconName::ArrowRight)
                                .on_press(move |_: &_| increment())
                                .child("下一步"),
                        )
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Destructive)
                                .icon(IconName::Trash2)
                                .on_press(move |_: &_| increment())
                                .child("删除草稿"),
                        ),
                ),
            ),
        )
        .child(
            section("纯图标按钮").child(
                ui::card_content().child(
                    row()
                        .child(
                            ui::button()
                                .icon_only(true)
                                .size(Size::Sm)
                                .icon(IconName::File)
                                .accessibility_label("打开文档")
                                .on_press(move |_: &_| increment()),
                        )
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Secondary)
                                .icon_only(true)
                                .size(Size::Md)
                                .icon(IconName::Settings)
                                .accessibility_label("设置")
                                .on_press(move |_: &_| increment()),
                        )
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Outline)
                                .icon_only(true)
                                .size(Size::Md)
                                .icon(IconName::Search)
                                .accessibility_label("搜索")
                                .on_press(move |_: &_| increment()),
                        )
                        .child(
                            ui::button()
                                .variant(ButtonVariant::Destructive)
                                .icon_only(true)
                                .size(Size::Lg)
                                .icon(IconName::Trash2)
                                .accessibility_label("删除")
                                .on_press(move |_: &_| increment()),
                        ),
                ),
            ),
        )
        .child(
            section("宽度与排版").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::button()
                            .w_full()
                            .on_press(move |_: &_| increment())
                            .child("占满可用宽度"),
                    )
                    .child(
                        row()
                            .child(
                                ui::button()
                                    .variant(ButtonVariant::Outline)
                                    .w(px(160.))
                                    .on_press(move |_: &_| increment())
                                    .child("指定宽度 160pt"),
                            )
                            .child(
                                ui::button()
                                    .variant(ButtonVariant::Secondary)
                                    .w(px(140.))
                                    .on_press(move |_: &_| increment())
                                    .child("定宽次要"),
                            ),
                    ),
            ),
        )
        .child(
            section_desc(
                "移动端系统原生按钮与 iOS 26 液态玻璃",
                "iOS 默认为无背景纯文字按钮（Standard），另提供 Filled 实心样式；iOS 26+ 支持 Glass / ProminentGlass 液态玻璃，iOS 26 以下 Glass 默认回退纯文字、ProminentGlass 回退实心；桌面端回退 nsh-longbridge::Button。",
            )
            .child(
                ui::card_content().gap_3().child(
                    row()
                        .child(ui::system_button("Native Button", Standard, false, increment))
                        .child(ui::system_button_with_size(
                            "Filled",
                            Filled,
                            false,
                            (110., 44.),
                            None,
                            increment,
                        ))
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
                        ))
                        .child(ui::system_button("原生禁用", Standard, true, increment)),
                ),
            ),
        )
}

pub(super) fn button_group() -> impl IntoElement {
    let last = signal("尚未操作");
    view()
        .gap_4()
        .child(
            section("横向组合与 Split Button").child(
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
        .child(
            section("附带静态标签与纵向分组").child(
                ui::card_content().gap_3().child(
                    row()
                        .child(
                            ui::button_group()
                                .child(ui::button_group_text().child("缩放"))
                                .child(
                                    ui::button()
                                        .variant(ButtonVariant::Outline)
                                        .size(Size::Sm)
                                        .on_press(move |_: &_| last.set("缩小"))
                                        .child("-"),
                                )
                                .child(
                                    ui::button()
                                        .variant(ButtonVariant::Outline)
                                        .size(Size::Sm)
                                        .on_press(move |_: &_| last.set("100%"))
                                        .child("100%"),
                                )
                                .child(
                                    ui::button()
                                        .variant(ButtonVariant::Outline)
                                        .size(Size::Sm)
                                        .on_press(move |_: &_| last.set("放大"))
                                        .child("+"),
                                ),
                        )
                        .child(
                            ui::button_group()
                                .orientation(Axis::Vertical)
                                .child(
                                    ui::button()
                                        .variant(ButtonVariant::Outline)
                                        .size(Size::Sm)
                                        .on_press(move |_: &_| last.set("上移"))
                                        .child("上移"),
                                )
                                .child(
                                    ui::button()
                                        .variant(ButtonVariant::Outline)
                                        .size(Size::Sm)
                                        .on_press(move |_: &_| last.set("下移"))
                                        .child("下移"),
                                ),
                        ),
                ),
            ),
        )
}

pub(super) fn switch() -> impl IntoElement {
    let shared = signal(true);
    let notify = signal(true);
    let auto_update = signal(false);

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
            section_desc("基础开关", "点击开关或标签即可切换偏好。").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        view()
                            .gap_1()
                            .child(
                                ui::switch()
                                    .checked(notify)
                                    .on_change(move |v: &bool| notify.set(*v))
                                    .child("接收通知"),
                            )
                            .child(note("及时获知项目中的重要动态。")),
                    )
                    .child(
                        view()
                            .gap_1()
                            .child(
                                ui::switch()
                                    .checked(auto_update)
                                    .on_change(move |v: &bool| auto_update.set(*v))
                                    .child("自动更新"),
                            )
                            .child(note("在空闲时自动下载最新内容。")),
                    ),
            ),
        )
        .child(
            section_desc("禁用状态", "禁用后保留当前状态，无法切换。").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::switch()
                            .checked(true)
                            .disabled(true)
                            .child("禁用且开启"),
                    )
                    .child(
                        ui::switch()
                            .checked(false)
                            .disabled(true)
                            .child("禁用且关闭"),
                    ),
            ),
        )
        .child(
            section_desc("四档尺寸联动", "四档尺寸共用同一个受控布尔状态。").child(
                ui::card_content().gap_3().child(sizes).child(text(move || {
                    if shared.get() {
                        "共享状态：开启"
                    } else {
                        "共享状态：关闭"
                    }
                })),
            ),
        )
        .child(
            section_desc(
                if cfg!(any(target_os = "ios", target_os = "android")) {
                    "移动端系统原生开关"
                } else {
                    "系统开关（桌面端回退 nsh-longbridge）"
                },
                "保留系统外观、原生触感与受控状态同步。",
            )
            .child(systems),
        )
}

pub(super) fn slider() -> impl IntoElement {
    let volume = signal(30.);
    let finished = signal(30.);
    let range = signal(SliderValue::Range(20., 75.));
    let temp = signal(SliderValue::Range(18., 24.));
    let eq1 = signal(35.);
    let eq2 = signal(65.);
    let eq3 = signal(50.);
    let sys_continuous = signal(56.);
    let sys_step = signal(40.);

    view()
        .gap_4()
        .child(
            section_desc(
                "基础滑块与气泡",
                "拖动或点击轨道调节音量，观察实时值与结束值。",
            )
            .child(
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
            section_desc("双滑块区间与步进", "两个滑块限制可选上下界。").child(
                ui::card_content()
                    .gap_3()
                    .child(text(move || {
                        let v = range.get();
                        format!("折扣区间 {:.0}% – {:.0}%", v.start(), v.end())
                    }))
                    .child(
                        ui::slider()
                            .step(5.)
                            .start_accessibility_label("下限")
                            .accessibility_label("上限")
                            .value(move || Some(range.get()))
                            .on_change(move |v: &SliderValue| range.set(*v)),
                    )
                    .child(text(move || {
                        let v = temp.get();
                        format!("舒适温度 {:.0}°C – {:.0}°C", v.start(), v.end())
                    }))
                    .child(
                        ui::slider()
                            .min(10.)
                            .max(35.)
                            .step(1.)
                            .start_accessibility_label("最低温度")
                            .accessibility_label("最高温度")
                            .value(move || Some(temp.get()))
                            .on_change(move |v: &SliderValue| temp.set(*v)),
                    ),
            ),
        )
        .child(
            section_desc("竖向滑块（均衡器）", "从下往上拖动调节各频段增益。").child(
                ui::card_content().child(
                    view()
                        .h(px(160.))
                        .flex_row()
                        .items_center()
                        .justify_around()
                        .px_4()
                        .child(
                            ui::slider()
                                .axis(Axis::Vertical)
                                .accessibility_label("低频")
                                .value(move || Some(SliderValue::Single(eq1.get())))
                                .on_change(move |v: &SliderValue| eq1.set(v.end())),
                        )
                        .child(
                            ui::slider()
                                .axis(Axis::Vertical)
                                .accessibility_label("中频")
                                .value(move || Some(SliderValue::Single(eq2.get())))
                                .on_change(move |v: &SliderValue| eq2.set(v.end())),
                        )
                        .child(
                            ui::slider()
                                .axis(Axis::Vertical)
                                .accessibility_label("高频")
                                .value(move || Some(SliderValue::Single(eq3.get())))
                                .on_change(move |v: &SliderValue| eq3.set(v.end())),
                        ),
                ),
            ),
        )
        .child(
            section_desc("禁用状态", "暂时不可调整的设置保留当前值。").child(
                ui::card_content().child(
                    ui::slider()
                        .disabled(true)
                        .accessibility_label("锁定音量")
                        .default_value(SliderValue::Single(40.)),
                ),
            ),
        )
        .child(
            section_desc(
                "移动端系统原生滑块",
                "保留连续拖动、步进、触感与外部快捷更新。",
            )
            .child(
                ui::card_content()
                    .gap_3()
                    .child(text(move || {
                        format!("原生连续值 {:.1}", sys_continuous.get())
                    }))
                    .child(ui::system_slider(
                        "原生连续滑块",
                        move || sys_continuous.get(),
                        0.,
                        false,
                        move |v| sys_continuous.set(v),
                    ))
                    .child(text(move || format!("原生步进值 {:.0}", sys_step.get())))
                    .child(ui::system_slider(
                        "原生步进滑块",
                        move || sys_step.get(),
                        5.,
                        false,
                        move |v| sys_step.set(v),
                    ))
                    .child(
                        row()
                            .child(
                                ui::button()
                                    .variant(ButtonVariant::Outline)
                                    .size(Size::Sm)
                                    .on_press(move |_: &_| sys_continuous.set(0.))
                                    .child("最小"),
                            )
                            .child(
                                ui::button()
                                    .variant(ButtonVariant::Outline)
                                    .size(Size::Sm)
                                    .on_press(move |_: &_| sys_continuous.set(50.))
                                    .child("默认"),
                            )
                            .child(
                                ui::button()
                                    .variant(ButtonVariant::Outline)
                                    .size(Size::Sm)
                                    .on_press(move |_: &_| sys_continuous.set(100.))
                                    .child("最大"),
                            ),
                    ),
            ),
        )
}

pub(super) fn checkbox() -> impl IntoElement {
    let agreed = signal(false);
    let preset = signal(true);
    let mixed = signal(true);
    let terms = signal(false);
    let size_sm = signal(true);
    let size_md = signal(true);
    let size_lg = signal(true);

    view()
        .gap_4()
        .child(
            section_desc("基本用法", "我们只会发送重要发布信息。").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::checkbox()
                            .checked(agreed)
                            .on_change(move |v: &bool| agreed.set(*v))
                            .child("接收产品更新"),
                    )
                    .child(text(move || {
                        if agreed.get() {
                            "已订阅"
                        } else {
                            "未订阅"
                        }
                    })),
            ),
        )
        .child(
            section("状态与校验").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::checkbox()
                            .checked(preset)
                            .on_change(move |v: &bool| preset.set(*v))
                            .child("默认已选中"),
                    )
                    .child(
                        ui::checkbox()
                            .indeterminate(mixed)
                            .checked(false)
                            .on_change(move |_: &bool| mixed.update(|v| *v = !*v))
                            .child("半选状态（indeterminate）"),
                    )
                    .child(ui::checkbox().disabled(true).child("禁用未选"))
                    .child(
                        ui::checkbox()
                            .checked(true)
                            .disabled(true)
                            .child("已选中并禁用"),
                    )
                    .child(
                        ui::checkbox()
                            .checked(terms)
                            .invalid(move || !terms.get())
                            .on_change(move |v: &bool| terms.set(*v))
                            .child("接受服务条款（未勾选时显示错误边框）"),
                    ),
            ),
        )
        .child(
            section("多档尺寸").child(
                ui::card_content().child(
                    row()
                        .child(
                            ui::checkbox()
                                .size(Size::Sm)
                                .checked(size_sm)
                                .on_change(move |v: &bool| size_sm.set(*v))
                                .child("SM"),
                        )
                        .child(
                            ui::checkbox()
                                .size(Size::Md)
                                .checked(size_md)
                                .on_change(move |v: &bool| size_md.set(*v))
                                .child("MD"),
                        )
                        .child(
                            ui::checkbox()
                                .size(Size::Lg)
                                .checked(size_lg)
                                .on_change(move |v: &bool| size_lg.set(*v))
                                .child("LG"),
                        ),
                ),
            ),
        )
}

pub(super) fn radio_group() -> impl IntoElement {
    let plan = signal(Some(SharedString::from("standard")));
    let layout = signal(Some(SharedString::from("grid")));

    view()
        .gap_4()
        .child(
            section_desc("配送方式（纵向）", "支持键盘上下切换与禁用项跳过。").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::radio_group()
                            .accessibility_label("配送方式")
                            .value(move || plan.get())
                            .on_change(move |v: &SharedString| plan.set(Some(v.clone())))
                            .child(
                                ui::radio_group_item()
                                    .value("standard")
                                    .child("标准配送（免费）"),
                            )
                            .child(
                                ui::radio_group_item()
                                    .value("express")
                                    .child("快速配送（次日达）"),
                            )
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
        .child(
            section("横向排列与尺寸").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::radio_group()
                            .flex_row()
                            .flex_wrap()
                            .gap_4()
                            .accessibility_label("视图模式")
                            .value(move || layout.get())
                            .on_change(move |v: &SharedString| layout.set(Some(v.clone())))
                            .child(ui::radio_group_item().value("grid").child("网格"))
                            .child(ui::radio_group_item().value("list").child("列表"))
                            .child(ui::radio_group_item().value("board").child("看板")),
                    )
                    .child(text(move || {
                        format!("当前视图：{}", layout.get().as_deref().unwrap_or("-"))
                    })),
            ),
        )
}

pub(super) fn toggle() -> impl IntoElement {
    let bold = signal(false);
    let pinned = signal(true);

    view()
        .gap_4()
        .child(
            section("基础切换按钮").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        row()
                            .child(
                                ui::toggle()
                                    .variant(ToggleVariant::Outline)
                                    .pressed(bold)
                                    .on_change(move |v: &bool| bold.set(*v))
                                    .accessibility_label("粗体")
                                    .child("粗体"),
                            )
                            .child(
                                ui::toggle()
                                    .variant(ToggleVariant::Default)
                                    .pressed(pinned)
                                    .on_change(move |v: &bool| pinned.set(*v))
                                    .child("置顶"),
                            )
                            .child(
                                ui::toggle()
                                    .variant(ToggleVariant::Outline)
                                    .disabled(true)
                                    .pressed(true)
                                    .child("禁用保持"),
                            ),
                    )
                    .child(text(move || if bold.get() { "已启用" } else { "未启用" })),
            ),
        )
        .child(
            section("四档尺寸").child(
                ui::card_content().child(
                    row()
                        .child(
                            ui::toggle()
                                .variant(ToggleVariant::Outline)
                                .size(Size::Xs)
                                .child("XS"),
                        )
                        .child(
                            ui::toggle()
                                .variant(ToggleVariant::Outline)
                                .size(Size::Sm)
                                .child("SM"),
                        )
                        .child(
                            ui::toggle()
                                .variant(ToggleVariant::Outline)
                                .size(Size::Md)
                                .child("MD"),
                        )
                        .child(
                            ui::toggle()
                                .variant(ToggleVariant::Outline)
                                .size(Size::Lg)
                                .child("LG"),
                        ),
                ),
            ),
        )
}

pub(super) fn toggle_group() -> impl IntoElement {
    let formats = signal(vec![SharedString::from("bold")]);
    let align = signal(SharedString::from("left"));

    view()
        .gap_4()
        .child(
            section_desc("多选 ToggleGroup", "允许同时激活多项格式，按状态回显。").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::toggle_group()
                            .multiple(true)
                            .variant(ToggleVariant::Outline)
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
            section_desc("单选 ToggleGroup", "用于对齐方式等互斥选择。").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::toggle_group()
                            .variant(ToggleVariant::Outline)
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
                    )
                    .child(text(move || format!("当前对齐：{}", align.get()))),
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
        ("Activity", IconName::Activity),
        ("Tag", IconName::Tag),
        ("Archive", IconName::Archive),
        ("ChevronRight", IconName::ChevronRight),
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

    view()
        .gap_4()
        .child(
            section_desc("尺寸与颜色继承", "图标自动继承父容器文字色，支持四档尺寸。").child(
                ui::card_content().child(
                    row()
                        .gap_4()
                        .child(ui::icon().name(IconName::Settings).size(Size::Xs))
                        .child(ui::icon().name(IconName::Settings).size(Size::Sm))
                        .child(ui::icon().name(IconName::Settings).size(Size::Md))
                        .child(ui::icon().name(IconName::Settings).size(Size::Lg))
                        .child(
                            view()
                                .text_color(|| theme().primary)
                                .child(ui::icon().name(IconName::CircleCheck).size(Size::Lg)),
                        )
                        .child(
                            view()
                                .text_color(|| theme().destructive)
                                .child(ui::icon().name(IconName::OctagonX).size(Size::Lg)),
                        ),
                ),
            ),
        )
        .child(section("常用内置 Lucide 图标").child(ui::card_content().child(grid)))
}
