use crate::gallery::{
    desktop_nav_header, header_style, note, row, section_desc, transparent_header,
};
use crate::theme::theme;
use crate::ui;
use nsh_core::{element::header::HeaderItem, prelude::*};

fn fraction(value: f32) -> SheetDetent {
    SheetDetent::Fraction(Percentage(value))
}

fn action(label: &'static str, press: impl Fn() + 'static) -> ui::ButtonElement {
    ui::button().on_press(move |_: &_| press()).child(label)
}

fn panel(title: &'static str) -> View {
    // iOS 直接透出系统 Sheet 材质。
    view()
        .p_4()
        .gap_3()
        .text_color(|| theme().foreground)
        .child(text(title).text_size(px(18.)))
}

fn adjustable(percent: bool) -> impl IntoElement {
    let open = signal(false);
    let levels = if percent { [40, 65, 90] } else { [40, 60, 100] };
    let stops = levels.map(|n| {
        if n == 100 {
            SheetDetent::Large
        } else {
            fraction(n as f32 / 100.)
        }
    });
    let current = signal(stops[0]);
    let (title, desc, label) = if percent {
        (
            "百分比档位",
            "先选起始高度，打开后可继续拖动。",
            "打开百分比 Sheet",
        )
    } else {
        (
            "多档调节",
            "向上或向下拖动，在 40%、60% 和全高之间切换。",
            "打开多档 Sheet",
        )
    };
    let mut body = ui::card_content().gap_3();
    if percent {
        let mut choices = row();
        for (n, stop) in levels.into_iter().zip(stops) {
            choices = choices.child(
                ui::button()
                    .variant(move || {
                        if current.get() == stop {
                            ui::ButtonVariant::Secondary
                        } else {
                            ui::ButtonVariant::Outline
                        }
                    })
                    .on_press(move |_: &_| current.set(stop))
                    .child(format!("{n}%")),
            );
        }
        body = body.child(choices);
    }
    section_desc(title, desc).child(
        body.child(action(label, move || {
            if !percent {
                current.set(stops[0]);
            }
            open.set(true)
        }))
        .child(
            ui::native_sheet()
                .open(open)
                .detents(stops.to_vec())
                .detent(move || Some(current.get()))
                .on_detent_change(move |next: &SheetDetent| current.set(*next))
                .on_open_change(move |v: &bool| open.set(*v))
                .child(
                    panel(title)
                        .child(note(move || match current.get() {
                            SheetDetent::Fraction(f) => format!("当前高度 {:.0}%", f.0 * 100.),
                            _ => "当前高度 100%".to_owned(),
                        }))
                        .child(action("关闭", move || open.set(false))),
                ),
        ),
    )
}

fn nested() -> impl IntoElement {
    let outer = signal(false);
    let inner = signal(false);
    let answer = signal("尚未选择".to_owned());
    section_desc(
        "嵌套 Sheet",
        "第一层支持 40% 和 85% 两档，第二层使用 FormSheet。",
    )
    .child(
        ui::card_content()
            .child(action("打开嵌套 Sheet", move || outer.set(true)))
            .child(
                ui::native_sheet()
                    .open(outer)
                    .detents(vec![fraction(0.4), fraction(0.85)])
                    .on_open_change(move |v: &bool| {
                        if !*v {
                            inner.set(false);
                        }
                        outer.set(*v);
                    })
                    .child(
                        panel("第一层 Sheet")
                            .child(action("打开第二层", move || inner.set(true)))
                            .child(
                                ui::button()
                                    .variant(ui::ButtonVariant::Outline)
                                    .on_press(move |_: &_| outer.set(false))
                                    .child("关闭第一层"),
                            )
                            .child(
                                ui::native_sheet()
                                    .open(inner)
                                    .form(true)
                                    .detents(vec![SheetDetent::Medium])
                                    .on_open_change(move |v: &bool| inner.set(*v))
                                    .child(
                                        panel("第二层 FormSheet")
                                            .child(note(move || {
                                                format!("弹窗结果 · {}", answer.get())
                                            }))
                                            .child(action("弹出 NativeDialog", move || {
                                                spawn(async move {
                                                    let result = ui::show_native_dialog(
                                                        ui::native_dialog()
                                                            .title("确认操作")
                                                            .description(
                                                                "关闭弹窗后仍停留在第二层。",
                                                            )
                                                            .cancel("cancel", "取消")
                                                            .action("ok", "确认"),
                                                    )
                                                    .await;
                                                    answer.try_set(format!("{result:?}"));
                                                });
                                            }))
                                            .child(
                                                ui::button()
                                                    .variant(ui::ButtonVariant::Outline)
                                                    .on_press(move |_: &_| inner.set(false))
                                                    .child("返回第一层"),
                                            ),
                                    ),
                            ),
                    ),
            ),
    )
}

#[derive(Clone, Debug, PartialEq, Props)]
struct StackBodyProps {
    children: Prop<Children>,
}
#[derive(Debug, Clone, PartialEq, Event)]
enum StackBodyEvent {
    Height(Points),
}

#[component]
fn StackBody(props: StackBodyProps, cx: Scope<StackBodyEvent>) -> impl IntoElement {
    let measured = signal(px(0.));
    effect(move || {
        let h = measured.get();
        if h > px(0.) {
            let insets = cx.insets();
            // 手机端计入透明导航栏，Android 还需预留抓手高度。
            let chrome = match nsh_core::element::os() {
                nsh_core::platform::Os::Ios => insets.top,
                nsh_core::platform::Os::Android => insets.top + px(24.),
                _ => px(80.),
            };
            cx.emit(StackBodyEvent::Height(h + chrome + insets.bottom));
        }
    });
    scroll().flex_1().content_inset(move || cx.insets()).child(
        view()
            .p_4()
            .gap_3()
            .on_layout(move |b: &Bounds<Points>| measured.set(b.size.height))
            .child(props.children),
    )
}

fn stack_demo() -> impl IntoElement {
    let open = signal(false);
    let detail = signal(false);
    let auto = signal(false);
    let root_height = signal(px(260.));
    let detail_height = signal(px(340.));
    let close = move || open.set(false);
    let back = move || detail.set(false);
    let show = move |fit| {
        detail.set(false);
        auto.set(fit);
        open.set(true);
    };
    let title = "Stack Sheet";
    section_desc(
        title,
        "在面板内进入详情页，比较固定高度和随内容变化的高度。",
    )
    .child(
        ui::card_content()
            .gap_3()
            .child(action("打开 Stack Sheet", move || show(false)))
            .child(action("打开自动高度 Stack Sheet", move || show(true)))
            .child(
                ui::native_sheet()
                    .open(open)
                    .detents(move || {
                        if !auto.get() {
                            return vec![fraction(0.85)];
                        }
                        let h = if detail.get() {
                            detail_height.get()
                        } else {
                            root_height.get()
                        };
                        vec![SheetDetent::Height(
                            h.min(nsh_core::element::window().height * 0.85),
                        )]
                    })
                    .on_open_change(move |v: &bool| open.set(*v))
                    .child(
                        nsh_base::nav_stack()
                            .flex_1()
                            .child(
                                nsh_base::nav_page()
                                    .key("demo-sheet-root")
                                    .title(title)
                                    .header_transparent(transparent_header())
                                    .header_background_on_scroll(transparent_header())
                                    .header_style_with(header_style)
                                    .header_right_items(vec![
                                        HeaderItem::new("关闭").on_press(close),
                                    ])
                                    .header_right(
                                        action("关闭", close)
                                            .variant(ui::ButtonVariant::Ghost)
                                            .size(ui::Size::Sm),
                                    )
                                    .header(desktop_nav_header(
                                        title,
                                        None::<fn()>,
                                        Some(action("关闭", close).into_element()),
                                    ))
                                    .child(
                                        stack_body()
                                            .flex_1()
                                            .on_height(move |h: &Points| root_height.set(*h))
                                            .child(note("进入详情后，可先返回本页，再关闭面板。"))
                                            .child(action("进入二级详情页", move || {
                                                detail.set(true)
                                            })),
                                    ),
                            )
                            .child(when(detail, move || {
                                nsh_base::nav_page()
                                    .key("demo-sheet-detail")
                                    .title("二级详情")
                                    .child(ui::sheet_page_back().on_back(back))
                                    .header_transparent(transparent_header())
                                    .header_background_on_scroll(transparent_header())
                                    .header_style_with(header_style)
                                    .on_dismiss(back)
                                    .header(desktop_nav_header("二级详情", Some(back), None))
                                    .child(
                                        stack_body()
                                            .flex_1()
                                            .on_height(move |h: &Points| detail_height.set(*h))
                                            .child(text("Sheet 内二级页").text_size(px(18.)))
                                            .child(note("系统返回键或返回手势只退出当前页面。"))
                                            .child(action("返回上一页", back))
                                            .child(
                                                ui::button()
                                                    .variant(ui::ButtonVariant::Outline)
                                                    .on_press(move |_: &_| close())
                                                    .child("关闭整个 Sheet"),
                                            ),
                                    )
                            })),
                    ),
            ),
    )
}

pub fn render() -> impl IntoElement {
    view()
        .gap_4()
        .child(adjustable(false))
        .child(adjustable(true))
        .child(nested())
        .child(stack_demo())
}
