use crate::gallery::section;
use crate::ui::{self, DataTableAlign, DataTableColumn, DataTableRows, Size};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let column = |key: &'static str, title: &'static str, align: DataTableAlign| {
        let mut c = DataTableColumn::default();
        c.key = key.into();
        c.title = Some(title.into());
        c.sortable = true;
        c.align = align;
        c
    };

    let rows = DataTableRows::new(4)
        .texts(
            "name",
            ["nsh-components", "nsh-longbridge", "nsh-core", "nsh-base"],
        )
        .texts("version", ["0.1.0", "0.1.0", "0.10.1", "0.10.1"])
        .texts("status", ["就绪", "已接入", "最新", "最新"]);

    view().gap_4().child(
        section("DataTable 虚拟化数据表格").child(
            ui::card_content().child(
                ui::data_table()
                    .h(px(220.))
                    .size(Size::Sm)
                    .accessibility_label("包清单")
                    .columns(vec![
                        column("name", "名称", DataTableAlign::Start),
                        column("version", "版本", DataTableAlign::Start),
                        column("status", "状态", DataTableAlign::End),
                    ])
                    .data(rows),
            ),
        ),
    )
}
