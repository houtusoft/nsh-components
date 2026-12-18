//! 对标 `rn-ui-kit` 的调试分区页面：`组件总览`、`关于` 与 `主题切换`。

use super::{detail_scroll, note, page_bg, row, section, section_desc};
use crate::{
    theme::{self, theme},
    ui::{self, ButtonVariant, IconName, ListAction, ListModel, ListRow, ListSection, Size},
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
/// 单页滚动汇总核心高频组件的实时可交互预览，便于切换主题色/明暗模式时一眼对比。
pub(super) fn overview_page() -> impl IntoElement {
    let count = signal(0u32);
    let enabled = signal(true);
    let agreed = signal(true);
    let volume = signal(60.0_f64);
    let name = signal(String::from("nsh-components"));
    let tab = signal(SharedString::from("overview"));

    detail_scroll(
        "组件总览 · 汇总核心高频组件，便于切换主题色与明暗模式时对比效果",
        view()
            .gap_4()
            .child(
                section_desc(
                    "Button 操作按钮",
                    "所有变体共用当前主题主色与按压缩放动效。",
                )
                .child(
                    ui::card_content()
                        .gap_3()
                        .child(
                            row()
                                .child(
                                    ui::button()
                                        .on_press(move |_: &_| count.update(|v| *v += 1))
                                        .child("主要操作"),
                                )
                                .child(
                                    ui::button()
                                        .variant(ButtonVariant::Secondary)
                                        .on_press(move |_: &_| count.update(|v| *v += 1))
                                        .child("次要操作"),
                                )
                                .child(
                                    ui::button()
                                        .variant(ButtonVariant::Outline)
                                        .on_press(move |_: &_| count.update(|v| *v += 1))
                                        .child("描边"),
                                )
                                .child(
                                    ui::button()
                                        .variant(ButtonVariant::Destructive)
                                        .on_press(move |_: &_| count.update(|v| *v += 1))
                                        .child("删除"),
                                ),
                        )
                        .child(text(move || format!("总览交互计数：{}", count.get()))),
                ),
            )
            .child(
                section("Switch · Checkbox · Slider").child(
                    ui::card_content()
                        .gap_3()
                        .child(
                            ui::switch()
                                .checked(enabled)
                                .on_change(move |v: &bool| enabled.set(*v))
                                .child("启用实时同步"),
                        )
                        .child(
                            ui::checkbox()
                                .checked(agreed)
                                .on_change(move |v: &bool| agreed.set(*v))
                                .child("遵循 nsh-longbridge 视觉令牌"),
                        )
                        .child(
                            ui::slider()
                                .accessibility_label("总览音量")
                                .value(move || Some(ui::SliderValue::Single(volume.get())))
                                .on_change(move |v: &ui::SliderValue| volume.set(v.end())),
                        )
                        .child(note("滑块与控件均响应主题强调色变化")),
                ),
            )
            .child(
                section("Input · Badge · Avatar · Alert").child(
                    ui::card_content()
                        .gap_3()
                        .child(
                            ui::input()
                                .placeholder("输入工作区名称")
                                .accessibility_label("总览输入框")
                                .value(move || Some(SharedString::from(name.get())))
                                .on_change(move |v: &String| name.set(v.clone())),
                        )
                        .child(
                            row()
                                .child(ui::avatar().name("NSH").child(ui::avatar_badge()))
                                .child(ui::badge().child("Default"))
                                .child(
                                    ui::badge()
                                        .variant(ui::BadgeVariant::Secondary)
                                        .child("0.10.1"),
                                )
                                .child(
                                    ui::badge()
                                        .variant(ui::BadgeVariant::Outline)
                                        .child("62 组件"),
                                ),
                        )
                        .child(
                            ui::alert()
                                .child(ui::icon().name(IconName::Info))
                                .child(ui::alert_title().child("统一主题预览"))
                                .child(
                                    ui::alert_description().child(
                                        "可在首页 Demo → 主题切换中实时更换主题色与深浅模式。",
                                    ),
                                ),
                        ),
                ),
            )
            .child(
                section("Tabs · Progress · Toast").child(
                    ui::card_content()
                        .gap_3()
                        .child(
                            ui::tabs()
                                .value(move || Some(tab.get()))
                                .on_change(move |v: &SharedString| tab.set(v.clone()))
                                .child(
                                    ui::tabs_list()
                                        .child(ui::tabs_trigger().value("overview").child("概览"))
                                        .child(
                                            ui::tabs_trigger().value("native").child("原生扩展"),
                                        ),
                                )
                                .child(
                                    ui::tabs_content()
                                        .value("overview")
                                        .child(note("基础组件全部来自 nsh-longbridge。")),
                                )
                                .child(ui::tabs_content().value("native").child(note(
                                    "NativeList、液态玻璃、原生弹窗/选择器自动走平台原生。",
                                ))),
                        )
                        .child(ui::progress().value(72.0).accessibility_label("总览进度"))
                        .child(
                            row().child(
                                ui::button()
                                    .variant(ButtonVariant::Outline)
                                    .size(Size::Sm)
                                    .icon(IconName::Activity)
                                    .on_press(|_: &_| {
                                        ui::toast("来自组件总览")
                                            .description("全局 Toaster 在所有层级均可见。")
                                            .kind(ui::ToastKind::Success)
                                            .show();
                                    })
                                    .child("弹出 Toast"),
                            ),
                        ),
                ),
            )
            .child(
                view().items_center().py_2().child(
                    text("组件总览与独立组件示例共享同一套组件与主题实现。")
                        .text_size(px(12.))
                        .text_color(|| theme().muted_foreground),
                ),
            ),
    )
}
