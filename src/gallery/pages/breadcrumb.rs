use crate::gallery::section;
use crate::ui;
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let last = signal("当前页：外观设置".to_string());
    view().gap_4().child(
        section("Breadcrumb 面包屑").child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::breadcrumb().child(
                        ui::breadcrumb_list()
                            .child(
                                ui::breadcrumb_item().child(
                                    ui::breadcrumb_link()
                                        .href("/")
                                        .on_open(move |h: &SharedString| {
                                            last.set(format!("跳转到 {h}"));
                                        })
                                        .child("首页"),
                                ),
                            )
                            .child(ui::breadcrumb_separator())
                            .child(ui::breadcrumb_item().child(ui::breadcrumb_ellipsis()))
                            .child(ui::breadcrumb_separator())
                            .child(
                                ui::breadcrumb_item().child(
                                    ui::breadcrumb_link()
                                        .href("/settings")
                                        .on_open(move |h: &SharedString| {
                                            last.set(format!("跳转到 {h}"));
                                        })
                                        .child("设置"),
                                ),
                            )
                            .child(ui::breadcrumb_separator())
                            .child(
                                ui::breadcrumb_item().child(ui::breadcrumb_page().child("外观")),
                            ),
                    ),
                )
                .child(text(move || last.get())),
        ),
    )
}
