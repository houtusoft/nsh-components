use crate::gallery::{row, section, section_desc};
use crate::ui::{self, ButtonVariant, IconName, Size, SystemButtonStyle::*};
use nsh_core::prelude::*;
use std::time::Duration;

pub fn render() -> impl IntoElement {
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

    variants = variants.child(
        ui::button_with_haptics(true)
            .variant(ButtonVariant::Outline)
            .on_press(move |_: &_| increment())
            .child("点击震动"),
    );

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
                if cfg!(target_os = "android") { "Android 系统原生按钮" } else { "移动端系统原生按钮与 iOS 26 液态玻璃" },
                if cfg!(target_os = "android") { "使用主题主色和原生水波纹，支持自定义宽高。长按可观察按压反馈。" } else { "iOS 默认为无背景纯文字按钮（Standard），另提供 Filled 实心样式；iOS 26+ 支持 Glass / ProminentGlass 液态玻璃，iOS 26 以下 Glass 默认回退纯文字、ProminentGlass 回退实心；桌面端回退 nsh-ui::Button。" },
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
                            if cfg!(target_os = "android") { "大按钮" } else { "Glass" },
                            Glass,
                            false,
                            if cfg!(target_os = "android") { (144., 64.) } else { (120., 44.) },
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
                        .child(ui::system_button("原生禁用", Standard, true, increment))
                        .child(ui::system_button("原生点击震动", Standard, false, move || {
                            crate::haptics::button();
                            increment();
                        })),
                ),
            ),
        )
}
