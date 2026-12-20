use crate::gallery::{row, section, section_desc};
use crate::ui::{self, Size};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    view()
        .gap_4()
        .child(
            section("四档尺寸与在线角标").child(
                ui::card_content().child(
                    row()
                        .gap_4()
                        .child(ui::avatar().size(Size::Xs).name("XS"))
                        .child(ui::avatar().size(Size::Sm).name("Alice"))
                        .child(
                            ui::avatar()
                                .size(Size::Md)
                                .name("Ada Lovelace")
                                .child(ui::avatar_badge()),
                        )
                        .child(ui::avatar().size(Size::Lg).name("Linus Torvalds")),
                ),
            ),
        )
        .child(
            section_desc("重叠头像组", "支持任意头像与末尾剩余计数徽章。").child(
                ui::card_content().child(
                    ui::avatar_group()
                        .child(ui::avatar().name("Alice"))
                        .child(ui::avatar().name("Bob"))
                        .child(ui::avatar().name("Charlie"))
                        .child(ui::avatar().name("Diana"))
                        .child(ui::avatar_group_count().child("+5")),
                ),
            ),
        )
}
