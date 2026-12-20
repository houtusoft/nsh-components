use crate::gallery::section;
use crate::ui::{self, BadgeVariant, IconName, ItemMediaVariant, ItemVariant};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let enabled = signal(true);
    view().gap_4().child(
        section("Item 列表项与分组").child(
            ui::card_content().child(
                ui::item_group()
                    .gap_2()
                    .child(
                        ui::item()
                            .variant(ItemVariant::Outline)
                            .child(
                                ui::item_media()
                                    .variant(ItemMediaVariant::Icon)
                                    .child(ui::icon().name(IconName::User)),
                            )
                            .child(
                                ui::item_content()
                                    .child(ui::item_title().child("账户安全"))
                                    .child(
                                        ui::item_description().child("已开启二次验证与设备信任。"),
                                    ),
                            )
                            .child(
                                ui::item_actions().child(
                                    ui::switch()
                                        .checked(enabled)
                                        .on_change(move |v: &bool| enabled.set(*v))
                                        .accessibility_label("账户安全开关"),
                                ),
                            ),
                    )
                    .child(
                        ui::item()
                            .variant(ItemVariant::Muted)
                            .child(
                                ui::item_media()
                                    .variant(ItemMediaVariant::Icon)
                                    .child(ui::icon().name(IconName::Settings)),
                            )
                            .child(
                                ui::item_content()
                                    .child(ui::item_title().child("同步频率"))
                                    .child(
                                        ui::item_description().child("每 15 分钟自动增量同步。"),
                                    ),
                            )
                            .child(
                                ui::item_actions().child(
                                    ui::badge().variant(BadgeVariant::Secondary).child("自动"),
                                ),
                            ),
                    ),
            ),
        ),
    )
}
