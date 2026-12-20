use crate::gallery::section;
use crate::ui::{self, Size, TreeItem};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let selected = signal(Some(SharedString::from("src/lib.rs")));
    view().gap_4().child(
        section("Tree 文件树").child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::tree()
                        .h(px(220.))
                        .size(Size::Sm)
                        .items(vec![
                            TreeItem::new("src", "src")
                                .child(TreeItem::new("src/lib.rs", "lib.rs"))
                                .child(
                                    TreeItem::new("src/ui", "ui")
                                        .child(TreeItem::new("src/ui/lists.rs", "lists.rs"))
                                        .child(TreeItem::new("src/ui/choices.rs", "choices.rs")),
                                ),
                            TreeItem::new("Cargo.toml", "Cargo.toml"),
                        ])
                        .default_expanded(vec![
                            SharedString::from("src"),
                            SharedString::from("src/ui"),
                        ])
                        .selected(move || selected.get())
                        .on_selected_change(move |id: &SharedString| selected.set(Some(id.clone())))
                        .accessibility_label("文件树"),
                )
                .child(text(move || {
                    format!("选中节点：{}", selected.get().as_deref().unwrap_or("无"))
                })),
        ),
    )
}
