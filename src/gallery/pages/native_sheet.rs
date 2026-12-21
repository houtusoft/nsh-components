use crate::gallery::{desktop_nav_header, detail_scroll, note, row, section, section_desc};
use crate::theme::theme;
use crate::ui;
use nsh_core::{element::header::HeaderItem, prelude::*};

pub fn render() -> impl IntoElement {
    let page_open = signal(false);
    let form_open = signal(false);
    let stack_open = signal(false);
    let pushed_detail = signal(false);
    let current_detent = signal("Medium".to_string());
    let dialog_answer = signal("尚未触发".to_string());

    let mode_desc = if ui::native_sheet_uses_platform_modal() {
        "当前平台为 iOS：使用系统原生 UISheetPresentationController（支持 PageSheet / FormSheet、多档位停靠与内部导航栈）。"
    } else {
        "当前平台无系统原生 Sheet：自动回退为通用的 nsh-longbridge::Sheet（底部弹出、背景遮罩、抓手与下滑关闭）。"
    };

    view()
        .gap_4()
        .child(
            section_desc("平台自适应说明", mode_desc).child(
                ui::card_content().child(
                    row()
                        .child(
                            ui::badge()
                                .variant(ui::BadgeVariant::Secondary)
                                .child(if ui::native_sheet_uses_platform_modal() {
                                    "iOS 原生 Sheet"
                                } else {
                                    "通用 Sheet 自动回退"
                                }),
                        )
                        .child(text(move || format!("最近档位：{}", current_detent.get()))),
                ),
            ),
        )
        .child(
            section_desc(
                "基础模态形态（PageSheet / FormSheet）",
                "支持多档位（Medium / 85%）拖动切换，在非 iOS 平台自动以通用底部 Sheet 呈现。",
            )
            .child(
                ui::card_content()
                    .gap_3()
                    .child(
                        row()
                            .child(
                                ui::button()
                                    .on_press(move |_: &_| page_open.set(true))
                                    .child("打开 NativeSheet"),
                            )
                            .child(
                                ui::button()
                                    .variant(ui::ButtonVariant::Outline)
                                    .on_press(move |_: &_| form_open.set(true))
                                    .child("打开 FormSheet"),
                            ),
                    )
                    .child(
                        ui::native_sheet()
                            .open(page_open)
                            .detents(vec![
                                SheetDetent::Medium,
                                SheetDetent::Fraction(Percentage(0.85)),
                            ])
                            .on_detent_change(move |d: &SheetDetent| {
                                current_detent.set(match d {
                                    SheetDetent::Medium => "Medium".into(),
                                    SheetDetent::Large => "Large".into(),
                                    SheetDetent::Fraction(f) => format!("{:.0}%", f.0 * 100.),
                                    SheetDetent::Height(h) => format!("{:.0}pt", h.0),
                                });
                            })
                            .on_open_change(move |open: &bool| page_open.set(*open))
                            .child(
                                view()
                                    .flex_1()
                                    .p_4()
                                    .gap_3()
                                    .bg(|| theme().background)
                                    .text_color(|| theme().foreground)
                                    .child(text("原生 PageSheet 内容").text_size(px(18.)))
                                    .child(note(
                                        "iOS 上可上下拖动切换 Medium / 85% 档位或下拉关闭；其他平台自动使用通用底部 Sheet。",
                                    ))
                                    .child(
                                        row()
                                            .child(
                                                ui::button()
                                                    .variant(ui::ButtonVariant::Secondary)
                                                    .size(ui::Size::Sm)
                                                    .on_press(move |_: &_| {
                                                        spawn(async move {
                                                            let answer = ui::native_dialog()
                                                                .title("NativeSheet 内弹窗")
                                                                .description("验证在 NativeSheet 之上弹出系统弹窗。")
                                                                .cancel("cancel", "取消")
                                                                .action("ok", "确认")
                                                                .show()
                                                                .await;
                                                            dialog_answer.set(format!("{answer:?}"));
                                                        });
                                                    })
                                                    .child("弹出 NativeDialog"),
                                            )
                                            .child(
                                                ui::button()
                                                    .variant(ui::ButtonVariant::Outline)
                                                    .size(ui::Size::Sm)
                                                    .on_press(move |_: &_| page_open.set(false))
                                                    .child("关闭"),
                                            ),
                                    )
                                    .child(note(move || {
                                        format!("Sheet 内弹窗结果：{}", dialog_answer.get())
                                    })),
                            ),
                    )
                    .child(
                        ui::native_sheet()
                            .open(form_open)
                            .form(true)
                            .on_open_change(move |open: &bool| form_open.set(*open))
                            .child(
                                view()
                                    .flex_1()
                                    .p_4()
                                    .gap_3()
                                    .bg(|| theme().background)
                                    .text_color(|| theme().foreground)
                                    .child(text("原生 FormSheet 内容").text_size(px(18.)))
                                    .child(note(
                                        "iPad / 大屏以居中表单形态展示；非 iOS 平台回退为通用底部 Sheet。",
                                    ))
                                    .child(
                                        ui::button()
                                            .variant(ui::ButtonVariant::Outline)
                                            .on_press(move |_: &_| form_open.set(false))
                                            .child("关闭"),
                                    ),
                            ),
                    ),
            ),
        )
        .child(
            section_desc(
                "嵌套导航栈（NativeSheet + nav_stack）",
                "在 NativeSheet 中承载多级导航，顶部使用原生 UIBarButtonItem 关闭按钮与透明滚动边缘标题栏。",
            )
            .child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::button()
                            .variant(ui::ButtonVariant::Secondary)
                            .on_press(move |_: &_| {
                                pushed_detail.set(false);
                                stack_open.set(true);
                            })
                            .child("打开带导航栈的 NativeSheet"),
                    )
                    .child(
                        ui::native_sheet()
                            .open(stack_open)
                            .detents(vec![SheetDetent::Fraction(Percentage(0.85))])
                            .on_open_change(move |open: &bool| {
                                stack_open.set(*open);
                                if !*open {
                                    pushed_detail.set(false);
                                }
                            })
                            .child(
                                nsh_base::nav_stack()
                                    .flex_1()
                                    .child(
                                        nsh_base::nav_page()
                                            .key("demo-sheet-root")
                                            .title("NativeSheet 首页")
                                            .header_transparent(crate::gallery::transparent_header())
                                            .header_background_on_scroll(crate::gallery::transparent_header())
                                            .header_style_with(|s| s.tint_color(|| theme().primary))
                                            .header_right_items(vec![HeaderItem::new("关闭")
                                                .on_press(move || stack_open.set(false))])
                                            .header(desktop_nav_header(
                                                "NativeSheet 首页",
                                                None::<fn()>,
                                                Some(
                                                    ui::button()
                                                        .variant(ui::ButtonVariant::Ghost)
                                                        .size(ui::Size::Sm)
                                                        .on_press(move |_: &_| {
                                                            stack_open.set(false)
                                                        })
                                                        .child("关闭")
                                                        .into_element(),
                                                ),
                                            ))
                                            .child(detail_scroll(
                                                "支持在 Sheet 内继续推入二级页面",
                                                section("二级页面跳转").child(
                                                    ui::card_content().gap_3().child(
                                                        ui::button()
                                                            .on_press(move |_: &_| {
                                                                pushed_detail.set(true)
                                                            })
                                                            .child("进入二级详情页"),
                                                    ),
                                                ),
                                            )),
                                    )
                                    .child(when(pushed_detail, move || {
                                        nsh_base::nav_page()
                                            .key("demo-sheet-detail")
                                            .title("二级详情")
                                            .header_transparent(crate::gallery::transparent_header())
                                            .header_background_on_scroll(crate::gallery::transparent_header())
                                            .header_style_with(|s| s.tint_color(|| theme().primary))
                                            .on_dismiss(move || pushed_detail.set(false))
                                            .header(desktop_nav_header(
                                                "二级详情",
                                                Some(move || pushed_detail.set(false)),
                                                None,
                                            ))
                                            .child(detail_scroll(
                                                "左滑或点按左上角返回上一层",
                                                section("Sheet 内二级页").child(
                                                    ui::card_content()
                                                        .gap_3()
                                                        .child(note(
                                                            "该页面位于 NativeSheet 内的独立 nav_stack。",
                                                        ))
                                                        .child(
                                                            ui::button()
                                                                .variant(ui::ButtonVariant::Outline)
                                                                .on_press(move |_: &_| {
                                                                    pushed_detail.set(false)
                                                                })
                                                                .child("返回上一页"),
                                                        ),
                                                ),
                                            ))
                                    })),
                            ),
                    ),
            ),
        )
}
