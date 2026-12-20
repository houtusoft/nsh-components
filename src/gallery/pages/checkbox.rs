use crate::gallery::{row, section, section_desc};
use crate::ui::{self, Size};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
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
