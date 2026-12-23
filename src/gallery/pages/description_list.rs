use crate::gallery::section;
use crate::ui::{self, BadgeVariant};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    view().gap_4().child(
        section("DescriptionList 属性列表").child(
            ui::card_content().child(
                ui::description_list()
                    .accessibility_label("项目元数据")
                    .child(
                        ui::description_item()
                            .child(ui::description_term().child("库名称"))
                            .child(ui::description_details().child("nsh-components")),
                    )
                    .child(
                        ui::description_item()
                            .child(ui::description_term().child("底层框架"))
                            .child(ui::description_details().child("NSH 0.11.0")),
                    )
                    .child(
                        ui::description_item()
                            .child(ui::description_term().child("样式底座"))
                            .child(
                                ui::description_details().child(
                                    ui::badge()
                                        .variant(BadgeVariant::Secondary)
                                        .child("nsh-longbridge"),
                                ),
                            ),
                    ),
            ),
        ),
    )
}
