use crate::gallery::{row, section, section_desc};
use crate::theme::theme;
use crate::ui::{self, IconName, Size};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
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
