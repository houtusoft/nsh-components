use crate::gallery::{note, section};
use crate::ui::{self, TabsVariant};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let pill = signal(SharedString::from("overview"));

    view()
        .gap_4()
        .child(
            section("胶囊").child(
                ui::card_content().child(
                    ui::tabs()
                        .value(move || Some(pill.get()))
                        .on_change(move |v: &SharedString| pill.set(v.clone()))
                        .child(
                            ui::tabs_list()
                                .accessibility_label("项目")
                                .child(ui::tabs_trigger().value("overview").child("概览"))
                                .child(ui::tabs_trigger().value("activity").child("动态"))
                                .child(ui::tabs_trigger().value("settings").child("设置")),
                        )
                        .child(
                            ui::tabs_content()
                                .value("overview")
                                .child(note("项目整体状态与最近活动。")),
                        )
                        .child(
                            ui::tabs_content()
                                .value("activity")
                                .child(note("团队的最新操作记录会显示在这里。")),
                        )
                        .child(
                            ui::tabs_content()
                                .value("settings")
                                .child(note("管理项目偏好与成员权限。")),
                        ),
                ),
            ),
        )
        .child(
            section("下划线与禁用项").child(
                ui::card_content().child(
                    ui::tabs()
                        .default_value("activity")
                        .child(
                            ui::tabs_list()
                                .variant(TabsVariant::Line)
                                .accessibility_label("项目分区")
                                .child(ui::tabs_trigger().value("overview").child("概览"))
                                .child(ui::tabs_trigger().value("activity").child("动态"))
                                .child(
                                    ui::tabs_trigger()
                                        .value("locked")
                                        .disabled(true)
                                        .child("禁用"),
                                ),
                        )
                        .child(
                            ui::tabs_content()
                                .value("overview")
                                .child(note("下划线风格适合内容分区导航。")),
                        )
                        .child(
                            ui::tabs_content()
                                .value("activity")
                                .child(note("用方向键切换标签时会跳过禁用项。")),
                        ),
                ),
            ),
        )
}
