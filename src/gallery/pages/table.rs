use crate::gallery::section;
use crate::ui::{self, Size};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    view().gap_4().child(
        section("Table 静态表格").child(
            ui::card_content().child(
                ui::table()
                    .size(Size::Sm)
                    .accessibility_label("平台支持")
                    .child(
                        ui::table_header().child(
                            ui::table_row()
                                .child(ui::table_head().child("平台"))
                                .child(ui::table_head().child("原生列表"))
                                .child(ui::table_head().child("样式底座")),
                        ),
                    )
                    .child(
                        ui::table_body()
                            .child(
                                ui::table_row()
                                    .child(ui::table_cell().child("iOS"))
                                    .child(ui::table_cell().child("UIKit"))
                                    .child(ui::table_cell().child("nsh-longbridge")),
                            )
                            .child(
                                ui::table_row()
                                    .child(ui::table_cell().child("Android / Desktop"))
                                    .child(ui::table_cell().child("共享分组"))
                                    .child(ui::table_cell().child("nsh-longbridge")),
                            ),
                    ),
            ),
        ),
    )
}
