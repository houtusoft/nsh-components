use crate::gallery::{note, section};
use crate::ui;
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let query = signal(String::new());
    let submitted = signal("尚未提交".to_string());
    let cleared = signal(0u32);

    view().gap_4().child(
        section("SearchField（InputGroup 预设）").child(
            ui::card_content()
                .gap_3()
                .child(note(
                    "由 `nsh-longbridge::InputGroup` 组合前置搜索图标与清除按钮。",
                ))
                .child(ui::search_field(
                    query,
                    "搜索组件或文章…",
                    move |v| submitted.set(v),
                    move || cleared.update(|n| *n += 1),
                ))
                .child(text(move || {
                    format!(
                        "当前输入：{} · 最近提交：{} · 已清除 {} 次",
                        query.get(),
                        submitted.get(),
                        cleared.get()
                    )
                })),
        ),
    )
}
