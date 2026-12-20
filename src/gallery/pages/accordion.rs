use crate::gallery::section_desc;
use crate::ui;
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let single = signal(vec![SharedString::from("a")]);
    let multi = signal(vec![SharedString::from("m1"), SharedString::from("m3")]);

    view()
        .gap_4()
        .child(
            section_desc("单选折叠（默认展开第一项）", "一次仅展开一项，打开新项自动收起旧项。").child(
                ui::card_content().child(
                    ui::accordion()
                        .value(move || single.get())
                        .on_change(move |v: &Vec<SharedString>| single.set(v.clone()))
                        .child(
                            ui::accordion_item()
                                .value("a")
                                .child(ui::accordion_trigger().child("设计体系来自哪里？"))
                                .child(ui::accordion_panel().child(
                                    "基础样式与动效完全复用 nsh-longbridge，三层 Design Tokens 统一驱动。",
                                )),
                        )
                        .child(
                            ui::accordion_item()
                                .value("b")
                                .child(ui::accordion_trigger().child("移动端原生组件如何接入？"))
                                .child(ui::accordion_panel().child(
                                    "NativeList、液态玻璃按钮、原生 Select 等在 iOS/Android 自动走平台原生控件。",
                                )),
                        )
                        .child(
                            ui::accordion_item()
                                .value("c")
                                .disabled(true)
                                .child(ui::accordion_trigger().child("禁用条目（不可展开）"))
                                .child(ui::accordion_panel().child("禁用状态的内容。")),
                        ),
                ),
            ),
        )
        .child(
            section_desc("多项展开", "启用 multiple(true) 可同时展开多项，彼此状态互不干扰。").child(
                ui::card_content().child(
                    ui::accordion()
                        .multiple(true)
                        .value(move || multi.get())
                        .on_change(move |v: &Vec<SharedString>| multi.set(v.clone()))
                        .child(
                            ui::accordion_item()
                                .value("m1")
                                .child(ui::accordion_trigger().child("同时展开第一项"))
                                .child(
                                    ui::accordion_panel()
                                        .child("多项模式下点按其他条目不会收起已展开项。"),
                                ),
                        )
                        .child(
                            ui::accordion_item()
                                .value("m2")
                                .child(ui::accordion_trigger().child("独立切换第二项"))
                                .child(
                                    ui::accordion_panel().child("每项状态互不干扰，支持键盘导航。"),
                                ),
                        )
                        .child(
                            ui::accordion_item()
                                .value("m3")
                                .child(ui::accordion_trigger().child("默认同时展开第三项"))
                                .child(
                                    ui::accordion_panel().child("初始值包含 m1 与 m3 两项。"),
                                ),
                        ),
                ),
            ),
        )
}
