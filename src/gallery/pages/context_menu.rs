use crate::gallery::section_desc;
use crate::theme::theme;
use crate::ui::{self, MenuItemVariant};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let last = signal("尚未选择");
    let show_meta = signal(true);

    view().gap_4().child(
        section_desc(
            "ContextMenu 右键 / 长按菜单",
            "桌面端右键、移动端长按唤出上下文菜单。",
        )
        .child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::context_menu()
                        .trigger(
                            view()
                                .test_id("touch")
                                .p_6()
                                .items_center()
                                .justify_center()
                                .rounded(px(12.))
                                .border_1()
                                .border_color(|| theme().border)
                                .bg(|| theme().muted)
                                .child(text("桌面右键或手机长按此区域")),
                        )
                        .child(
                            ui::dropdown_menu_item()
                                .on_select(move || last.set("重命名"))
                                .child("重命名"),
                        )
                        .child(
                            ui::dropdown_menu_item()
                                .on_select(move || last.set("归档"))
                                .child("移动到归档"),
                        )
                        .child(
                            ui::dropdown_menu_checkbox_item()
                                .checked(show_meta)
                                .on_change(move |v: &bool| show_meta.set(*v))
                                .child("显示详细信息"),
                        )
                        .child(ui::dropdown_menu_separator())
                        .child(
                            ui::dropdown_menu_item()
                                .variant(MenuItemVariant::Destructive)
                                .on_select(move || last.set("删除"))
                                .child("删除"),
                        ),
                )
                .child(text(move || {
                    format!(
                        "最近动作：{} · 详细信息：{}",
                        last.get(),
                        if show_meta.get() { "显示" } else { "隐藏" }
                    )
                })),
        ),
    )
}
