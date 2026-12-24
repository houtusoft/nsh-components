//! 对标 `rn-ui-kit` 的调试分区页面：`组件总览`、`关于` 与 `主题切换`。

use super::{catalog, detail_scroll, is_fill_page, page_bg, pages};
use crate::{
    theme::{self, theme},
    ui::{self, ListAction, ListModel, ListRow, ListSection},
};
use nsh_core::{
    element::{idiom, os_version, platform_name, set_color_scheme},
    platform::Appearance,
    prelude::*,
    storage::Storage,
};

const STORAGE_KEY_ACCENT: &str = "nsh-comp.theme.accent";
const STORAGE_KEY_CUSTOM_HEX: &str = "nsh-comp.theme.custom_hex";
const STORAGE_KEY_RADIUS: &str = "nsh-comp.theme.radius";
const STORAGE_KEY_APPEARANCE: &str = "nsh-comp.theme.appearance";

fn parse_appearance(mode: &str) -> Appearance {
    match mode {
        "浅色" => Appearance::Light,
        "深色" => Appearance::Dark,
        _ => Appearance::System,
    }
}

fn radius_value(mode: &str) -> Option<f32> {
    theme::RADIUS_PRESETS
        .iter()
        .find(|(name, _)| *name == mode)
        .map(|(_, value)| *value)
}

fn apply_tokens(base: &theme::Tokens, accent: &str, custom_hex: u32, radius_mode: &str) {
    let mut out = if accent == "自定义颜色" {
        theme::from_seed(custom_hex).over(base)
    } else if let Some((_, seed)) = theme::PRESETS.iter().find(|(n, _)| *n == accent) {
        theme::from_seed(*seed).over(base)
    } else {
        base.clone()
    };
    if let Some(radius) = radius_value(radius_mode) {
        out.set_number("radius", radius);
    }
    theme::set_tokens(out);
}

fn save_theme(accent: &str, custom_hex: u32, radius: &str, appearance: &str) {
    let _ = Storage::set_item(STORAGE_KEY_ACCENT, accent);
    let _ = Storage::set_item(
        STORAGE_KEY_CUSTOM_HEX,
        format!("{:06x}", custom_hex & 0xffffff),
    );
    let _ = Storage::set_item(STORAGE_KEY_RADIUS, radius);
    let _ = Storage::set_item(STORAGE_KEY_APPEARANCE, appearance);
}

/// 从 `nsh_core::storage::Storage` 读取上次保存的示例主题偏好并立即应用。
pub(super) fn load_and_apply_saved_theme(base: &theme::Tokens) -> (String, u32, String, String) {
    let custom_hex = Storage::get_item(STORAGE_KEY_CUSTOM_HEX)
        .and_then(|s| u32::from_str_radix(s.trim().trim_start_matches('#'), 16).ok())
        .map(|v| v & 0xffffff)
        .unwrap_or(0x7c3aed_u32);

    let saved_accent = Storage::get_item(STORAGE_KEY_ACCENT).unwrap_or_else(|| "默认".to_string());
    let accent = if saved_accent == "默认"
        || saved_accent == "自定义颜色"
        || theme::PRESETS.iter().any(|(n, _)| *n == saved_accent)
    {
        saved_accent
    } else {
        "默认".to_string()
    };

    let saved_radius = Storage::get_item(STORAGE_KEY_RADIUS).unwrap_or_else(|| "默认".to_string());
    let radius = if saved_radius == "默认" || radius_value(&saved_radius).is_some() {
        saved_radius
    } else {
        "默认".to_string()
    };

    let saved_appearance =
        Storage::get_item(STORAGE_KEY_APPEARANCE).unwrap_or_else(|| "跟随系统".to_string());
    let appearance = match saved_appearance.as_str() {
        "浅色" | "深色" | "跟随系统" => saved_appearance,
        _ => "跟随系统".to_string(),
    };

    if accent != "默认" || radius != "默认" {
        apply_tokens(base, &accent, custom_hex, &radius);
    }
    let parsed_appearance = parse_appearance(&appearance);
    if parsed_appearance != Appearance::System {
        theme::set_appearance(parsed_appearance);
    } else {
        theme::sync_launch_appearance(Appearance::System);
    }

    (accent, custom_hex, radius, appearance)
}

/// 主题切换页面（对标 `rn-ui-kit` 的 Demo / 主题切换）：
/// 支持 9 套预设强调色、自定义主题颜色（`ColorPicker` 行联动）、全局圆角与明暗模式实时切换。
pub(super) fn theme_page(
    accent_mode: Signal<String>,
    custom_hex: Signal<u32>,
    radius_mode: Signal<String>,
    appearance_mode: Signal<String>,
    base_tokens: Signal<std::sync::Arc<theme::Tokens>>,
    persist: bool,
) -> impl IntoElement {
    let model = signal(build_theme_model(
        &accent_mode.get_untracked(),
        custom_hex.get_untracked(),
        &radius_mode.get_untracked(),
        &appearance_mode.get_untracked(),
    ));

    let on_action = move |id: &str, action: ListAction| match (id, action) {
        ("accent-preset", ListAction::Choose(name)) => {
            accent_mode.set(name.clone());
            let hex = custom_hex.get_untracked();
            let radius = radius_mode.get_untracked();
            let scheme = appearance_mode.get_untracked();
            let base = base_tokens.get_untracked();
            apply_tokens(&base, &name, hex, &radius);
            if persist {
                save_theme(&name, hex, &radius, &scheme);
            }
            model.set(build_theme_model(&name, hex, &radius, &scheme));
        }
        ("custom-accent", ListAction::Color(hex)) => {
            let rgb24 = hex & 0xffffff;
            custom_hex.set(rgb24);
            accent_mode.set("自定义颜色".into());
            let radius = radius_mode.get_untracked();
            let scheme = appearance_mode.get_untracked();
            let base = base_tokens.get_untracked();
            apply_tokens(&base, "自定义颜色", rgb24, &radius);
            if persist {
                save_theme("自定义颜色", rgb24, &radius, &scheme);
            }
            model.set(build_theme_model("自定义颜色", rgb24, &radius, &scheme));
        }
        ("radius-preset", ListAction::Choose(radius)) => {
            radius_mode.set(radius.clone());
            let accent = accent_mode.get_untracked();
            let hex = custom_hex.get_untracked();
            let scheme = appearance_mode.get_untracked();
            let base = base_tokens.get_untracked();
            apply_tokens(&base, &accent, hex, &radius);
            if persist {
                save_theme(&accent, hex, &radius, &scheme);
            }
            model.set(build_theme_model(&accent, hex, &radius, &scheme));
        }
        ("color-scheme", ListAction::Choose(mode)) => {
            appearance_mode.set(mode.clone());
            let parsed = parse_appearance(&mode);
            if persist {
                theme::set_appearance(parsed);
                let accent = accent_mode.get_untracked();
                let hex = custom_hex.get_untracked();
                let radius = radius_mode.get_untracked();
                save_theme(&accent, hex, &radius, &mode);
            } else {
                set_color_scheme(parsed);
            }
            let accent = accent_mode.get_untracked();
            let hex = custom_hex.get_untracked();
            let radius = radius_mode.get_untracked();
            model.set(build_theme_model(&accent, hex, &radius, &mode));
        }
        _ => {}
    };

    view()
        .flex_1()
        .bg(page_bg)
        .child(ui::native_list(model, false, on_action))
}

fn build_theme_model(accent: &str, custom_hex: u32, radius: &str, scheme: &str) -> ListModel {
    let mut presets: Vec<&str> = Vec::with_capacity(theme::PRESETS.len() + 2);
    presets.push("默认");
    presets.extend(theme::PRESETS.iter().map(|(name, _)| *name));
    presets.push("自定义颜色");

    let mut radii: Vec<&str> = Vec::with_capacity(theme::RADIUS_PRESETS.len() + 1);
    radii.push("默认");
    radii.extend(theme::RADIUS_PRESETS.iter().map(|(name, _)| *name));

    let mut accent_row = ListRow::new("accent-preset", "主题色")
        .symbol("paintpalette")
        .picker(&presets, accent)
        .swatch("自定义颜色", custom_hex);
    for (name, seed) in theme::PRESETS {
        accent_row = accent_row.swatch(name, seed);
    }
    let mut theme_section = ListSection::new("theme", "主题")
        .footer("切换主色、全局基础圆角（默认 22pt，按钮/输入框为 radius - 2pt、卡片为 radius + 4pt）与明暗模式。")
        .row(accent_row);

    if accent == "自定义颜色" {
        theme_section = theme_section.row(
            ListRow::new("custom-accent", "自定义主题颜色")
                .symbol("eyedropper")
                .color(custom_hex),
        );
    }

    theme_section = theme_section
        .row(
            ListRow::new("radius-preset", "全局圆角")
                .symbol("square.on.circle")
                .picker(&radii, radius),
        )
        .row(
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
                            .value("NSH 0.11.0"),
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
                pages::glass_effect::render_inline().into_element()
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
