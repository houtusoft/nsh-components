//! 可嵌入的组件目录与示例页。
//! 首页使用 NSH 原生 `nav_stack` / `nav_page` 与 `ui::native_list` 渲染分组目录，
//! 在 iOS 上直接获得原生大标题导航栏与 UIKit 列表导航高亮转场；
//! 同时提供 `gallery::page(key)` 供宿主单页嵌入。

use crate::{
    theme::{self, theme},
    ui::{self, ListAction, ListModel, ListRow, ListSection},
};
use nsh_core::prelude::*;

mod catalog;
mod controls;
mod display;
mod forms;
mod native;
mod overlays;

pub use catalog::CATALOG;

/// 辅助卡片区块（使用 `nsh-longbridge::Card` 统一所有示例页视觉）。
pub(super) fn section(title: &'static str) -> ui::CardElement {
    ui::card().child(ui::card_header().child(ui::card_title().child(title)))
}

/// 辅助横向自动换行行容器。
pub(super) fn row() -> View {
    view().flex_row().flex_wrap().items_center().gap_2()
}

/// 辅助说明文案。
pub(super) fn note(text_content: &'static str) -> Text {
    text(text_content)
        .text_size(px(13.))
        .text_color(|| theme().muted_foreground)
}

/// 按稳定 key 渲染单个组件示例页（自带滚动容器，全屏类页面除外）。
pub fn page(key: &str) -> AnyElement {
    let body = catalog::render(key);
    let content = if matches!(
        key,
        "native-list" | "glass-effect" | "resizable-panel-group"
    ) {
        body
    } else {
        scroll()
            .flex_1()
            .child(view().p_4().gap_4().child(body))
            .into_element()
    };
    view()
        .flex_1()
        .bg(|| theme().background)
        .text_color(|| theme().foreground)
        .child(content)
        .into_element()
}

fn build_home_model(active_preset: usize) -> ListModel {
    let preset_labels: Vec<&str> = theme::PRESETS.iter().map(|(name, _)| *name).collect();
    let current_preset = theme::PRESETS
        .get(active_preset)
        .map(|(name, _)| *name)
        .unwrap_or("ocean");
    let mut model = ListModel::default().section(
        ListSection::new("theme", "主题强调色")
            .footer("切换 9 套预设主色，实时联动 nsh-longbridge 与移动端原生控件。")
            .row(
                ListRow::new("accent-preset", "强调色预设")
                    .symbol("paintpalette")
                    .picker(&preset_labels, current_preset),
            ),
    );
    for group in catalog::GROUPS {
        let mut section = ListSection::new(group.id, group.title);
        for &(key, title, symbol) in group.items {
            section = section.row(ListRow::new(key, title).symbol(symbol).navigation());
        }
        model = model.section(section);
    }
    model
}

/// 完整的组件库示例首页：原生 `nav_stack` 导航 + `NativeList` 分组目录 + 全局 `Toaster`。
pub fn home() -> impl IntoElement {
    let base_tokens = signal(theme::tokens());
    let preset_index = signal(1usize); // ocean
    let model = signal(build_home_model(1));

    let on_list_action = move |id: &str, action: ListAction| match (id, action) {
        ("accent-preset", ListAction::Choose(name)) => {
            if let Some(idx) = theme::PRESETS.iter().position(|(n, _)| *n == name) {
                preset_index.set(idx);
                let seed = theme::PRESETS[idx].1;
                let base = base_tokens.get_untracked();
                theme::set_tokens(theme::from_seed(seed).over(&base));
                model.update(|m| {
                    if let Some(r) = m.row_mut("accent-preset") {
                        r.value = name;
                    }
                });
            }
        }
        (key, ListAction::Open) if catalog::find_title(key).is_some() => {
            model.update(|m| m.opened = Some(key.to_owned()));
        }
        _ => {}
    };

    let close_detail = move || {
        model.update(|m| m.opened = None);
    };

    view()
        .flex_1()
        .bg(|| theme().background)
        .text_color(|| theme().foreground)
        .child(
            nsh_base::nav_stack()
                .flex_1()
                .child(
                    nsh_base::nav_page()
                        .key("home")
                        .title("组件示例")
                        .header_large_title(true)
                        .header(
                            view()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .px_4()
                                .py_3()
                                .border_b_1()
                                .border_color(|| theme().border)
                                .bg(|| theme().background)
                                .child(
                                    text("组件示例")
                                        .text_size(px(18.))
                                        .font_weight(FontWeight::SEMIBOLD),
                                )
                                .child(
                                    ui::badge()
                                        .variant(ui::BadgeVariant::Secondary)
                                        .child(format!("{} 项", CATALOG.len())),
                                ),
                        )
                        .child(view().flex_1().child(ui::native_list(
                            model,
                            false,
                            on_list_action,
                        ))),
                )
                .child(when(
                    move || model.get().opened.is_some(),
                    move || {
                        let key = model.get().opened.unwrap_or_default();
                        let title = catalog::find_title(&key).unwrap_or("组件详情");
                        let key_for_page = key.clone();
                        nsh_base::nav_page()
                            .key(key)
                            .title(title)
                            .on_dismiss(close_detail)
                            .header(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap_2()
                                    .px_3()
                                    .py_2()
                                    .border_b_1()
                                    .border_color(|| theme().border)
                                    .bg(|| theme().background)
                                    .child(
                                        ui::button()
                                            .variant(ui::ButtonVariant::Ghost)
                                            .size(ui::Size::Sm)
                                            .icon(ui::IconName::ChevronLeft)
                                            .on_press(move |_: &_| close_detail())
                                            .child("返回"),
                                    )
                                    .child(
                                        text(title)
                                            .text_size(px(16.))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    ),
                            )
                            .child(page(&key_for_page))
                    },
                )),
        )
        .child(ui::toaster())
}
