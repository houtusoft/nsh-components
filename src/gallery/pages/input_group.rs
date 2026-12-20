use crate::gallery::section_desc;
use crate::ui::{self, IconName, InputGroupAlign};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let url = signal(String::from("nsh.dev"));
    let copied = signal(false);

    view()
        .gap_4()
        .child(
            section_desc("前后缀与快捷键", "组合静态前缀文本、输入框与快捷键提示。").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::input_group()
                            .child(
                                ui::input_group_addon()
                                    .align(InputGroupAlign::InlineStart)
                                    .child("https://"),
                            )
                            .child(
                                ui::input()
                                    .value(move || Some(SharedString::from(url.get())))
                                    .on_change(move |v: &String| url.set(v.clone()))
                                    .accessibility_label("站点地址"),
                            )
                            .child(
                                ui::input_group_addon()
                                    .align(InputGroupAlign::InlineEnd)
                                    .child(ui::kbd().child("⌘K")),
                            ),
                    )
                    .child(
                        ui::input_group()
                            .child(
                                ui::input_group_addon()
                                    .align(InputGroupAlign::InlineStart)
                                    .child("¥"),
                            )
                            .child(
                                ui::input()
                                    .default_value("128.00")
                                    .accessibility_label("金额"),
                            )
                            .child(
                                ui::input_group_addon()
                                    .align(InputGroupAlign::InlineEnd)
                                    .child("CNY"),
                            ),
                    ),
            ),
        )
        .child(
            section_desc(
                "密码显隐与内嵌操作按钮",
                "内置 PasswordToggle 与可交互后缀按钮。",
            )
            .child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::input_group()
                            .child(
                                ui::input()
                                    .masked(true)
                                    .default_value("secret-pass")
                                    .accessibility_label("登录密码"),
                            )
                            .child(
                                ui::input_group_addon()
                                    .align(InputGroupAlign::InlineEnd)
                                    .child(ui::input_group_password_toggle()),
                            ),
                    )
                    .child(
                        ui::input_group()
                            .child(
                                ui::input()
                                    .readonly(true)
                                    .default_value("nsh_live_9f2a8c4e")
                                    .accessibility_label("API Token"),
                            )
                            .child(
                                ui::input_group_addon()
                                    .align(InputGroupAlign::InlineEnd)
                                    .child(
                                        ui::input_group_button()
                                            .icon(if copied.get() {
                                                IconName::Check
                                            } else {
                                                IconName::Copy
                                            })
                                            .on_press(move |_: &_| copied.set(true))
                                            .child(text(move || {
                                                if copied.get() { "已复制" } else { "复制" }
                                            })),
                                    ),
                            ),
                    ),
            ),
        )
}
