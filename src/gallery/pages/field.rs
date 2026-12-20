use crate::gallery::section_desc;
use crate::ui::{self, FieldErrors};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let email = signal(String::new());
    let workspace = signal(String::from("组件实验室"));
    let invalid = move || email.with(|v| !v.is_empty() && (!v.contains('@') || !v.contains('.')));

    view().gap_4().child(
        section_desc(
            "Field 表单校验字段组",
            "集成标签、输入框、辅助说明与实时错误提示。",
        )
        .child(
            ui::card_content().child(
                ui::field_group()
                    .child(
                        ui::field()
                            .child(ui::field_label().child("工作区名称"))
                            .child(
                                ui::input()
                                    .accessibility_label("表单工作区名称")
                                    .value(move || Some(SharedString::from(workspace.get())))
                                    .on_change(move |v: &String| workspace.set(v.clone())),
                            )
                            .child(ui::field_description().child("展示在侧边栏和共享邀请中。")),
                    )
                    .child(ui::field_separator())
                    .child(
                        ui::field()
                            .invalid(invalid)
                            .child(ui::field_label().child("通知邮箱"))
                            .child(
                                ui::input()
                                    .placeholder("name@example.com")
                                    .accessibility_label("通知邮箱")
                                    .value(move || Some(SharedString::from(email.get())))
                                    .on_change(move |v: &String| email.set(v.clone())),
                            )
                            .child(ui::field_description().child("此地址仅用于重要通知。"))
                            .child(ui::field_error().errors(move || {
                                if invalid() {
                                    ["请输入有效的电子邮箱地址。"].into_iter().collect()
                                } else {
                                    FieldErrors::default()
                                }
                            })),
                    ),
            ),
        ),
    )
}
