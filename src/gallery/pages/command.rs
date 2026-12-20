use crate::gallery::section_desc;
use crate::ui::{self, ButtonVariant, CommandItem, DialogEvent, IconName};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let open = signal(false);
    let last = signal("尚未执行命令".to_string());
    let items = vec![
        CommandItem::new("new-note", "新建笔记")
            .group("常用")
            .shortcut("mod+n"),
        CommandItem::new("search", "全局搜索")
            .group("常用")
            .shortcut("mod+k"),
        CommandItem::new("theme", "切换主题")
            .group("设置")
            .keywords(["dark", "light"]),
        CommandItem::new("export", "导出工作区")
            .group("设置")
            .keywords(["zip", "backup"]),
    ];

    view().gap_4().child(
        section_desc("Command 命令面板", "支持分组、关键词过滤与快捷键标注。").child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::button()
                        .variant(ButtonVariant::Outline)
                        .icon(IconName::Search)
                        .on_press(move |_: &_| open.set(true))
                        .child("打开命令面板"),
                )
                .child(text(move || format!("最近命令：{}", last.get())))
                .child(
                    ui::command_dialog()
                        .open(move || Some(open.get()))
                        .on_open_change(move |e: &DialogEvent| {
                            if let DialogEvent::OpenChange(next, _) = e {
                                open.set(*next);
                            }
                        })
                        .child(
                            ui::command()
                                .items(items)
                                .placeholder("输入命令或关键词…")
                                .on_select(move |id: &SharedString| {
                                    last.set(id.to_string());
                                    open.set(false);
                                }),
                        ),
                ),
        ),
    )
}
