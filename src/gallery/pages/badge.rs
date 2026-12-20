use crate::gallery::{row, section};
use crate::ui::{self, BadgeVariant, ButtonVariant, IconName, Size};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let unread = signal(5u32);

    view()
        .gap_4()
        .child(
            section("四种语义变体").child(
                ui::card_content().child(
                    row()
                        .child(ui::badge().child("Default"))
                        .child(
                            ui::badge()
                                .variant(BadgeVariant::Secondary)
                                .child("Secondary"),
                        )
                        .child(ui::badge().variant(BadgeVariant::Outline).child("Outline"))
                        .child(
                            ui::badge()
                                .variant(BadgeVariant::Destructive)
                                .child("Destructive"),
                        ),
                ),
            ),
        )
        .child(
            section("附带图标与动态计数").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        row()
                            .child(
                                ui::badge()
                                    .variant(BadgeVariant::Secondary)
                                    .child(ui::icon().name(IconName::CircleCheck).size(Size::Xs))
                                    .child("已验证"),
                            )
                            .child(
                                ui::badge()
                                    .variant(BadgeVariant::Outline)
                                    .child(text(move || format!("通知 {}", unread.get()))),
                            )
                            .child(
                                ui::badge()
                                    .variant(BadgeVariant::Destructive)
                                    .child(text(move || unread.get().to_string())),
                            ),
                    )
                    .child(
                        row()
                            .child(
                                ui::button()
                                    .variant(ButtonVariant::Outline)
                                    .size(Size::Sm)
                                    .on_press(move |_: &_| unread.update(|n| *n += 1))
                                    .child("通知 +1"),
                            )
                            .child(
                                ui::button()
                                    .variant(ButtonVariant::Ghost)
                                    .size(Size::Sm)
                                    .on_press(move |_: &_| unread.set(0))
                                    .child("清零"),
                            ),
                    ),
            ),
        )
}
