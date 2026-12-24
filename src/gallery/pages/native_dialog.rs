use crate::gallery::{note, row, section};
use crate::ui;
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let result = signal("尚未打开".to_string());
    let show = move |kind: u8| {
        let opts = match kind {
            0 => ui::native_dialog()
                .title("处理当前草稿")
                .description("这是平台原生确认弹窗（UIAlertController / Android AlertDialog）。")
                .cancel("cancel", "取消")
                .action("archive", "归档")
                .destructive("delete", "删除"),
            1 => ui::native_dialog()
                .title("保存更改")
                .description("当前草稿还没有写入本地文件。")
                .cancel("cancel", "稍后")
                .action("save", "保存"),
            _ => ui::native_dialog()
                .title("选择操作")
                .action_sheet()
                .cancel("cancel", "取消")
                .action("share", "分享")
                .destructive("delete", "删除"),
        };
        let answer = ui::show_native_dialog(opts.close_on_escape(true));
        spawn(async move {
            let reply = match answer.await {
                Ok(reply) => match reply.action.as_deref() {
                    Some("archive") => "归档",
                    Some("save") => "保存",
                    Some("share") => "分享",
                    Some("delete") => "删除",
                    _ => "取消",
                }
                .to_string(),
                Err(error) => error,
            };
            result.set(reply);
        });
    };

    view().gap_4().child(
        section("系统原生弹窗 / ActionSheet").child(
            ui::card_content()
                .gap_3()
                .child(note(
                    "按操作 ID 接收结果。Android 操作菜单将取消单独放在底部。",
                ))
                .child(
                    row()
                        .child(
                            ui::button()
                                .on_press(move |_: &_| show(0))
                                .child("打开原生弹窗"),
                        )
                        .child(
                            ui::button()
                                .variant(ui::ButtonVariant::Secondary)
                                .on_press(move |_: &_| show(1))
                                .child("普通确认"),
                        )
                        .child(
                            ui::button()
                                .variant(ui::ButtonVariant::Outline)
                                .on_press(move |_: &_| show(2))
                                .child("ActionSheet"),
                        ),
                )
                .child(text(move || format!("最近结果：{}", result.get()))),
        ),
    )
}
