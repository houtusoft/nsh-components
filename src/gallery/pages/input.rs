use crate::gallery::{section, section_desc};
use crate::ui::{self, InputVariant, Size};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let name = signal(String::new());
    view()
        .gap_4()
        .child(
            section_desc("基本输入", "输入内容会实时同步到下方预览。").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::input()
                            .placeholder("输入组件名称")
                            .accessibility_label("组件名称")
                            .value(move || Some(SharedString::from(name.get())))
                            .on_change(move |v: &String| name.set(v.clone())),
                    )
                    .child(text(move || {
                        if name.get().is_empty() {
                            "等待输入…".into()
                        } else {
                            format!("当前输入：{}", name.get())
                        }
                    })),
            ),
        )
        .child(
            section("变体与尺寸").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::input()
                            .variant(InputVariant::Default)
                            .placeholder("Default 描边样式"),
                    )
                    .child(
                        ui::input()
                            .variant(InputVariant::Unstyled)
                            .placeholder("Unstyled 轻量无边框样式"),
                    )
                    .child(ui::input().size(Size::Sm).placeholder("小号 SM"))
                    .child(ui::input().size(Size::Lg).placeholder("大号 LG")),
            ),
        )
        .child(
            section("输入状态").child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::input()
                            .disabled(true)
                            .default_value("不可编辑")
                            .accessibility_label("禁用输入"),
                    )
                    .child(
                        ui::input()
                            .readonly(true)
                            .default_value("可以聚焦并选择内容")
                            .accessibility_label("只读输入"),
                    )
                    .child(
                        ui::input()
                            .invalid(true)
                            .default_value("无效邮箱地址")
                            .accessibility_label("无效输入"),
                    ),
            ),
        )
}
