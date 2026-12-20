use crate::gallery::{note, page_bg};
use crate::theme::theme;
use crate::ui;
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let sidebar = signal(px(160.));
    view()
        .flex_1()
        .bg(page_bg)
        .p_4()
        .gap_3()
        .child(note("拖动中间分割线可调整侧栏与主区宽度。"))
        .child(
            ui::resizable_panel_group()
                .flex_1()
                .min_h(px(280.))
                .rounded(px(12.))
                .bg(|| theme().card)
                .border_1()
                .border_color(|| theme().border)
                .handle_thumb(true)
                .handle_accessibility_label("调整侧栏宽度")
                .child(
                    ui::resizable_panel()
                        .preferred_size(move || Some(sidebar.get()))
                        .min_size(px(110.))
                        .max_size(Some(px(260.)))
                        .on_resize(move |s: &Points| sidebar.set(*s))
                        .child(view().p_3().child(text("侧边导航栏"))),
                )
                .child(
                    ui::resizable_panel().child(
                        view()
                            .p_3()
                            .gap_2()
                            .child(text("主内容区"))
                            .child(text(move || {
                                format!("当前侧栏宽：{:.0} pt", f32::from(sidebar.get()))
                            })),
                    ),
                ),
        )
}
