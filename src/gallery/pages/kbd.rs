use crate::gallery::{row, section};
use crate::ui;
use nsh_core::{element::key_label, prelude::*};

pub fn render() -> impl IntoElement {
    view().gap_4().child(
        section("Kbd 快捷键提示").child(
            ui::card_content().child(
                row()
                    .gap_3()
                    .child(ui::kbd().child(key_label("mod+k")))
                    .child(ui::kbd().child(key_label("mod+shift+p")))
                    .child(ui::kbd().child(key_label("mod+s")))
                    .child(
                        ui::kbd_group()
                            .child(ui::kbd().child("Esc"))
                            .child(ui::kbd().child("Enter")),
                    ),
            ),
        ),
    )
}
