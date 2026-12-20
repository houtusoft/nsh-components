use crate::gallery::{row, section_desc};
use crate::ui::{self, ButtonVariant};
use nsh_core::{overlay::Placement, prelude::*};

pub fn render() -> impl IntoElement {
    view()
        .gap_4()
        .child(
            section_desc(
                "Sheet（nsh-longbridge 跨平台抽屉）",
                "支持顶部、底部、右侧、左侧四个方向与下滑手势关闭；如需 iOS 原生 UISheetPresentationController 并在非 iOS 自动回退通用 Sheet，请使用 NativeSheet。",
            )
            .child(
                ui::card_content().child(
                    row()
                        .child(
                            ui::sheet()
                                .close_on_swipe(true)
                                .trigger(
                                    ui::button()
                                        .variant(ButtonVariant::Outline)
                                        .child("底部 Sheet"),
                                )
                                .child(
                                    ui::sheet_content()
                                        .side(Placement::Bottom)
                                        .grabber(true)
                                        .child(
                                            ui::sheet_header()
                                                .child(ui::sheet_title().child("筛选条件"))
                                                .child(
                                                    ui::sheet_description()
                                                        .child("支持下滑手势关闭。"),
                                                ),
                                        )
                                        .child(
                                            ui::sheet_footer()
                                                .child(ui::sheet_close().child("完成")),
                                        ),
                                ),
                        )
                        .child(
                            ui::sheet()
                                .trigger(
                                    ui::button()
                                        .variant(ButtonVariant::Secondary)
                                        .child("右侧 Sheet"),
                                )
                                .child(
                                    ui::sheet_content()
                                        .side(Placement::Right)
                                        .child(
                                            ui::sheet_header()
                                                .child(ui::sheet_title().child("详情侧栏")),
                                        )
                                        .child(
                                            ui::sheet_footer()
                                                .child(ui::sheet_close().child("关闭")),
                                        ),
                                ),
                        )
                        .child(
                            ui::sheet()
                                .trigger(
                                    ui::button()
                                        .variant(ButtonVariant::Outline)
                                        .child("左侧 Sheet"),
                                )
                                .child(
                                    ui::sheet_content()
                                        .side(Placement::Left)
                                        .child(
                                            ui::sheet_header()
                                                .child(ui::sheet_title().child("导航抽屉")),
                                        )
                                        .child(
                                            ui::sheet_footer()
                                                .child(ui::sheet_close().child("关闭")),
                                        ),
                                ),
                        )
                        .child(
                            ui::sheet()
                                .trigger(
                                    ui::button()
                                        .variant(ButtonVariant::Outline)
                                        .child("顶部 Sheet"),
                                )
                                .child(
                                    ui::sheet_content()
                                        .side(Placement::Top)
                                        .child(
                                            ui::sheet_header()
                                                .child(ui::sheet_title().child("快捷通知栏")),
                                        )
                                        .child(
                                            ui::sheet_footer()
                                                .child(ui::sheet_close().child("关闭")),
                                        ),
                                ),
                        ),
                ),
            ),
        )
}
