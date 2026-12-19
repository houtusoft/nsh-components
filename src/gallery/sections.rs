//! 对标 `rn-ui-kit` 的调试分区页面：`组件总览`、`关于` 与 `主题切换`。

use super::{catalog, detail_scroll, is_fill_page, native, page_bg};
use crate::{
    theme::{self, theme},
    ui::{self, ListAction, ListModel, ListRow, ListSection},
};
use nsh_core::{
    element::{idiom, os_version, platform_name, set_color_scheme},
    platform::Appearance,
    prelude::*,
};

/// 主题切换页面（对标 `rn-ui-kit` 的 Demo / 主题切换）：
/// 支持 9 套预设强调色、自定义主题颜色（`ColorPicker` 行联动）以及明暗模式实时切换。
pub(super) fn theme_page(
    accent_mode: Signal<String>,
    custom_hex: Signal<u32>,
    appearance_mode: Signal<String>,
    base_tokens: Signal<std::sync::Arc<theme::Tokens>>,
) -> impl IntoElement {
    let model = signal(build_theme_model(
        &accent_mode.get_untracked(),
        custom_hex.get_untracked(),
        &appearance_mode.get_untracked(),
    ));

    let apply_accent = move |seed: u32| {
        let base = base_tokens.get_untracked();
        theme::set_tokens(theme::from_seed(seed).over(&base));
    };

    let on_action = move |id: &str, action: ListAction| match (id, action) {
        ("accent-preset", ListAction::Choose(name)) => {
            accent_mode.set(name.clone());
            if name == "自定义颜色" {
                apply_accent(custom_hex.get_untracked());
            } else if let Some((_, seed)) = theme::PRESETS.iter().find(|(n, _)| *n == name) {
                apply_accent(*seed);
            }
            model.set(build_theme_model(
                &accent_mode.get_untracked(),
                custom_hex.get_untracked(),
                &appearance_mode.get_untracked(),
            ));
        }
        ("custom-accent", ListAction::Color(hex)) => {
            let rgb24 = hex & 0xffffff;
            custom_hex.set(rgb24);
            accent_mode.set("自定义颜色".into());
            apply_accent(rgb24);
            model.set(build_theme_model(
                "自定义颜色",
                rgb24,
                &appearance_mode.get_untracked(),
            ));
        }
        ("color-scheme", ListAction::Choose(mode)) => {
            appearance_mode.set(mode.clone());
            let target = match mode.as_str() {
                "浅色" => Appearance::Light,
                "深色" => Appearance::Dark,
                _ => Appearance::System,
            };
            set_color_scheme(target);
            model.set(build_theme_model(
                &accent_mode.get_untracked(),
                custom_hex.get_untracked(),
                &mode,
            ));
        }
        _ => {}
    };

    view()
        .flex_1()
        .bg(page_bg)
        .child(ui::native_list(model, false, on_action))
}

fn build_theme_model(accent: &str, custom_hex: u32, scheme: &str) -> ListModel {
    let mut presets: Vec<&str> = theme::PRESETS.iter().map(|(name, _)| *name).collect();
    presets.push("自定义颜色");

    let mut theme_section = ListSection::new("theme", "主题")
        .footer("切换 9 套预设主色或选择自定义颜色，实时驱动 nsh-longbridge 令牌与系统控件。")
        .row(
            ListRow::new("accent-preset", "主题色")
                .symbol("paintpalette")
                .picker(&presets, accent),
        );

    if accent == "自定义颜色" {
        theme_section = theme_section.row(
            ListRow::new("custom-accent", "自定义主题颜色")
                .symbol("eyedropper")
                .color(custom_hex),
        );
    }

    theme_section = theme_section.row(
        ListRow::new("color-scheme", "主题模式")
            .symbol("circle.lefthalf.filled")
            .picker(&["浅色", "深色", "跟随系统"], scheme),
    );

    ListModel::default().section(theme_section)
}

/// 关于页面（对标 `rn-ui-kit` 的 AboutDebugPage）。
pub(super) fn about_page() -> impl IntoElement {
    let (major, minor) = os_version();
    let version_text = if major > 0 {
        format!("{major}.{minor}")
    } else {
        "未知".into()
    };
    let build_mode = if cfg!(debug_assertions) {
        "开发 (Debug)"
    } else {
        "生产 (Release)"
    };
    let idiom_text = format!("{:?}", idiom());

    let model = signal(
        ListModel::default()
            .section(
                ListSection::new("about", "关于")
                    .row(
                        ListRow::new("ui", "UI 库")
                            .symbol("cube.box")
                            .value("nsh-components"),
                    )
                    .row(
                        ListRow::new("ver", "版本")
                            .symbol("tag")
                            .value(env!("CARGO_PKG_VERSION")),
                    )
                    .row(
                        ListRow::new("base", "样式底座")
                            .symbol("paintbrush")
                            .value("nsh-longbridge"),
                    )
                    .row(
                        ListRow::new("nsh", "底层框架")
                            .symbol("cpu")
                            .value("NSH 0.10.1"),
                    ),
            )
            .section(
                ListSection::new("env", "运行环境")
                    .row(
                        ListRow::new("platform", "平台")
                            .symbol("iphone")
                            .value(platform_name()),
                    )
                    .row(
                        ListRow::new("os-ver", "系统版本")
                            .symbol("info.circle")
                            .value(version_text),
                    )
                    .row(
                        ListRow::new("idiom", "设备形态")
                            .symbol("ipad.and.iphone")
                            .value(idiom_text),
                    )
                    .row(
                        ListRow::new("mode", "构建模式")
                            .symbol("hammer")
                            .value(build_mode),
                    ),
            ),
    );

    view()
        .flex_1()
        .bg(page_bg)
        .child(ui::native_list(model, false, |_, _| {}))
}

/// 组件总览页面（对标 `rn-ui-kit` 的 UiComponentsDebugPage）：
/// 单页完整渲染全部 62 个组件的可交互示例，便于在切换主题色与明暗模式时整体检验。
pub(super) fn overview_page() -> impl IntoElement {
    let mut stack = view().gap_6();
    for group in catalog::GROUPS {
        let mut group_view = view().gap_4().child(
            text(group.title)
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(|| theme().muted_foreground),
        );
        for &(key, title, _) in group.items {
            let body: AnyElement = if key == "glass-effect" {
                native::glass_effect_inline().into_element()
            } else if is_fill_page(key) {
                view()
                    .h(px(440.))
                    .rounded(px(12.))
                    .overflow_hidden()
                    .border_1()
                    .border_color(|| theme().border)
                    .bg(|| theme().card)
                    .child(catalog::render(key))
                    .into_element()
            } else {
                catalog::render(key)
            };
            group_view = group_view.child(
                view()
                    .gap_2()
                    .child(
                        text(title)
                            .text_size(px(16.))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(body),
            );
        }
        stack = stack.child(group_view);
    }

    stack = stack.child(
        view().items_center().py_2().child(
            text("组件总览与独立组件示例共享同一套组件与主题实现。")
                .text_size(px(12.))
                .text_color(|| theme().muted_foreground),
        ),
    );

    detail_scroll(
        format!(
            "组件总览 · 完整展示全部 {} 个组件，便于对比主题色与明暗模式效果",
            catalog::CATALOG.len()
        ),
        stack,
    )
}
