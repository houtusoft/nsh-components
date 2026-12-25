//! 可嵌入的完整组件示例画廊（64 个组件，对标 `rn-ui-kit` 调试首页结构）。
//!
//! 启用 `gallery` feature 后，通过 `gallery::home()` 挂载带原生 `nav_stack`、`NativeList`
//! 调试首页、独立「组件示例 / 组件总览 / 关于 / 主题切换」与原生 `NativeSheet` 嵌套模式的完整画廊，
//! 或通过 `gallery::page("button")` 单独嵌入任意组件示例页。

mod catalog;
mod pages;
mod sections;

pub use catalog::CATALOG;

use crate::{
    theme::{self, theme},
    ui::{self, ListAction, ListModel, ListRow, ListSection},
};
use nsh_core::{
    element::{color, header::HeaderItem},
    prelude::*,
};

fn header_style(s: nsh_core::element::StyleRefinement) -> nsh_core::element::StyleRefinement {
    let s = s.tint_color(|| theme().primary);
    if cfg!(target_os = "android") {
        s.bg(|| theme().background)
            .text_color(|| theme().foreground)
    } else {
        s
    }
}

/// 对标 iOS `systemGroupedBackground` 的画布底色：浅色模式下为柔和浅灰以衬托白色卡片，深色模式下为纯黑。
pub(super) fn page_bg() -> Hsla {
    color(AdaptiveColor::new(rgb(0xf2f2f7), rgb(0x000000)))
}

/// 辅助函数：构建统一样式的示例卡片分区（仅标题）。
pub(super) fn section(title: &str) -> ui::CardElement {
    ui::card().child(ui::card_header().child(ui::card_title().child(title.to_owned())))
}

/// 辅助函数：构建带说明副标题的示例卡片分区（对标 `rn-ui-kit` 的 `ExampleSection`）。
pub(super) fn section_desc(title: &str, desc: &str) -> ui::CardElement {
    ui::card().child(
        ui::card_header()
            .child(ui::card_title().child(title.to_owned()))
            .child(ui::card_description().child(desc.to_owned())),
    )
}

/// 辅助函数：横向换行容器。
pub(super) fn row() -> View {
    view().flex_row().flex_wrap().items_center().gap_3()
}

/// 辅助函数：次要说明文字（支持静态文本与响应式闭包）。
pub(super) fn note(content: impl IntoReactive<SharedString>) -> Text {
    text(content)
        .text_size(px(13.))
        .text_color(|| theme().muted_foreground)
}

#[derive(Debug, Clone, PartialEq, Props)]
struct DetailScrollFrameProps {
    subtitle: Prop<SharedString>,
    #[prop(default)]
    show_touch_delay: Prop<bool>,
    children: Prop<Children>,
}

/// 通过 `scroll().content_inset(cx.insets())` 将安全区与导航栏高度作为 `UIScrollView.contentInset`
/// 交给 UIKit（而不是内层 `view().pt(...)`）：
/// 静止时 `contentOffset.y == -adjustedContentInset.top`，UIKit 判定处于顶部滚动边缘，
/// 导航栏保持 100% 透明且内容零重叠；向上滚动后内容滑入导航栏下方，系统自动切换为半透明/液态玻璃背景。
#[component]
fn DetailScrollFrame(props: DetailScrollFrameProps, cx: Scope<NoEvent>) -> impl IntoElement {
    use ui::ScrollTouchExt;
    // Android 把 contentInset 放在原生滚动视图的 padding 中，浮层布局看不到这段位移。
    // 顶部间距参与 NSH 布局，让滚动前后的锚点和按钮位于同一坐标系。
    let android = nsh_core::element::os() == nsh_core::platform::Os::Android;
    let (container, delay_switch) = if props.show_touch_delay.get() {
        let delays = signal(true);
        let toggle = ui::system_switch(
            "延迟内容触摸",
            move || delays.get(),
            false,
            move |v| delays.set(v),
        );
        (scroll().delays_content_touches(delays), Some(toggle))
    } else {
        (scroll(), None)
    };
    ui::follow_sheet_header(ui::page_scroll(container))
        .flex_1()
        .bg(page_bg)
        .when(android, |v| v.scrollbar_inset(move || cx.insets()))
        .content_inset(move || {
            let insets = cx.insets();
            EdgeInsets {
                top: if android { px(0.) } else { insets.top },
                right: px(0.),
                bottom: insets.bottom,
                left: px(0.),
            }
        })
        .child(
            view()
                .pt(move || {
                    if android {
                        cx.insets().top + px(12.)
                    } else {
                        px(12.)
                    }
                })
                .pb(px(32.))
                .pl(move || cx.insets().left + px(16.))
                .pr(move || cx.insets().right + px(16.))
                .gap_4()
                .child(note(move || props.subtitle.get()))
                .child(props.children)
                .child(delay_switch),
        )
}

/// 统一的详情页滚动容器。
pub(super) fn detail_scroll(
    subtitle: impl Into<SharedString>,
    content: impl IntoElement,
) -> AnyElement {
    detail_scroll_frame()
        .flex_1()
        .subtitle(subtitle.into())
        .child(content)
        .into_element()
}

/// 这些页面本身内部全屏管理滚动或分栏，外层不额外包 `scroll()`，也不开启透明导航栏重叠。
pub(super) fn is_fill_page(key: &str) -> bool {
    matches!(key, "native-list" | "resizable-panel-group")
}

/// 返回单个组件示例页面，可直接嵌入宿主视图或二级导航中。
pub fn page(key: &str) -> AnyElement {
    if key == "native-list" {
        return pages::native_list::render().into_element();
    }
    if key == "glass-effect" {
        return pages::glass_effect::render().into_element();
    }
    if key == "resizable-panel-group" {
        return pages::resizable_panel_group::render().into_element();
    }
    if key == "about" {
        return sections::about_page().into_element();
    }
    if key == "components" {
        return sections::overview_page().into_element();
    }

    let body = catalog::render(key);
    let subtitle = catalog::find_title(key)
        .map(|title| format!("{title} 示例"))
        .unwrap_or_else(|| format!("{key} 示例"));
    if cfg!(target_os = "ios") && key == "button" {
        return detail_scroll_frame()
            .flex_1()
            .subtitle(subtitle)
            .show_touch_delay(true)
            .child(body)
            .into_element();
    }
    detail_scroll(subtitle, body)
}

#[derive(Clone, Copy)]
struct SharedThemeState {
    accent_mode: Signal<String>,
    custom_hex: Signal<u32>,
    radius_mode: Signal<String>,
    appearance_mode: Signal<String>,
    base_tokens: Signal<std::sync::Arc<theme::Tokens>>,
    persist: bool,
}

fn build_debug_home_model(open_in_sheet: bool, in_sheet: bool) -> ListModel {
    let mut model = ListModel::default()
        .section(
            ListSection::new("debug-sections", "调试分区")
                .row(
                    ListRow::new("component-examples", "组件示例")
                        .subtitle("按组件浏览独立、可交互的使用示例。")
                        .symbol("square.grid.2x2")
                        .navigation(),
                )
                .row(
                    ListRow::new("components", "组件总览")
                        .subtitle("完整展示核心组件与交互行为。")
                        .symbol("rectangle.3.group")
                        .navigation(),
                )
                .row(
                    ListRow::new("about", "关于")
                        .subtitle("查看 nsh-components 版本及当前运行环境。")
                        .symbol("info.circle")
                        .navigation(),
                ),
        )
        .section(
            ListSection::new("demo", "Demo").row(
                ListRow::new("theme", "主题切换")
                    .subtitle("切换示例应用的主题色与明暗模式。")
                    .symbol("paintpalette")
                    .navigation(),
            ),
        )
        .section(
            ListSection::new("sheet-behavior", "分区行为").row(
                ListRow::new("open-in-sheet", "分区嵌套 NativeSheet")
                    .symbol("rectangle.stack")
                    .switch(open_in_sheet),
            ),
        );

    if !in_sheet {
        model = model.section(
            ListSection::new("panel-mode", "面板模式").row(
                ListRow::new("open-panel-sheet", "以 NativeSheet 打开调试首页")
                    .symbol("macwindow.on.rectangle"),
            ),
        );
    }
    model
}

fn build_catalog_model() -> ListModel {
    let mut model = ListModel::default();
    for group in catalog::GROUPS {
        let mut section = ListSection::new(group.id, group.title);
        for &(key, title, symbol) in group.items {
            section = section.row(ListRow::new(key, title).symbol(symbol).navigation());
        }
        model = model.section(section);
    }
    model
}

pub(super) fn desktop_nav_header(
    title: impl Into<SharedString>,
    on_back: Option<impl Fn() + 'static>,
    trailing: Option<AnyElement>,
) -> View {
    let mut bar = view()
        .flex_row()
        .items_center()
        .justify_between()
        .px_3()
        .py_2()
        .border_b_1()
        .border_color(|| theme().border)
        .bg(|| theme().background);

    let mut left = view().flex_row().items_center().gap_2();
    if let Some(back) = on_back {
        left = left.child(
            ui::button()
                .variant(ui::ButtonVariant::Ghost)
                .size(ui::Size::Sm)
                .icon(ui::IconName::ChevronLeft)
                .on_press(move |_: &_| back())
                .child("返回"),
        );
    }
    left = left.child(
        text(title.into())
            .text_size(px(16.))
            .font_weight(FontWeight::SEMIBOLD),
    );
    bar = bar.child(left);
    if let Some(right) = trailing {
        bar = bar.child(right);
    }
    bar
}

// 滚动视口从屏幕顶部开始，内容通过各自的 inset 避让标题栏。
fn transparent_header() -> bool {
    matches!(
        nsh_core::element::os(),
        nsh_core::platform::Os::Ios | nsh_core::platform::Os::Android
    )
}

fn navigation_list(
    model: Signal<ListModel>,
    on: impl Fn(&str, ListAction) + Copy + 'static,
) -> AnyElement {
    ui::native_list_with_options(
        model,
        false,
        ui::NativeListOptions::default().navigation_inset(),
        on,
    )
}

// 同一目录下的列表与详情必须同属一个导航栈，避免在 iOS 叠加两套系统导航栏。
fn example_pages(
    active: Signal<Option<String>>,
    close: impl Fn() + Copy + 'static,
) -> impl IntoElement {
    when(
        move || active.get().is_some(),
        move || {
            let key = active.get_untracked().unwrap_or_default();
            let title = catalog::find_title(&key).unwrap_or("组件详情");
            let transparent = transparent_header() && !is_fill_page(&key);
            let screen = nsh_base::nav_page()
                .key(key.clone())
                .title(title)
                .header_transparent(transparent)
                .header_background_on_scroll(transparent)
                .header_style_with(crate::gallery::header_style)
                .on_dismiss(close)
                .child(ui::sheet_page_back().on_back(close))
                .header(desktop_nav_header(title, Some(close), None));
            if key == "native-list" {
                pages::native_list::screens(screen)
            } else {
                vec![screen.child(page(&key)).into_element()]
            }
        },
    )
}

fn component_examples_stack(
    detail_scrolled: Signal<bool>,
    opened_example: Signal<Option<String>>,
    on_close_sheet: Option<std::rc::Rc<dyn Fn()>>,
) -> AnyElement {
    let catalog_model = signal(build_catalog_model());

    let on_catalog_action = move |id: &str, action: ListAction| {
        if action == ListAction::Open && catalog::find_title(id).is_some() {
            catalog_model.update(|m| m.opened = Some(id.to_owned()));
            // 自管布局的示例使用常驻不透明导航栏，其余详情从顶部开始。
            detail_scrolled.set(is_fill_page(id));
            opened_example.set(Some(id.to_owned()));
        }
    };
    let close_example = move || {
        catalog_model.update(|m| m.opened = None);
        opened_example.set(None);
    };

    let mut list_page = nsh_base::nav_page()
        .key("sheet-component-examples")
        .title("组件示例")
        .header_transparent(transparent_header())
        .header_background_on_scroll(transparent_header())
        .header_style_with(crate::gallery::header_style)
        .header(desktop_nav_header(
            "组件示例",
            None::<fn()>,
            on_close_sheet.clone().map(|close| {
                ui::button()
                    .variant(ui::ButtonVariant::Ghost)
                    .size(ui::Size::Sm)
                    .on_press(move |_: &_| close())
                    .child("关闭")
                    .into_element()
            }),
        ))
        .child(
            view()
                .flex_1()
                .bg(page_bg)
                .child(navigation_list(catalog_model, on_catalog_action)),
        );

    if let Some(close) = on_close_sheet {
        let close_ios = close.clone();
        list_page = list_page
            .header_right_items(vec![HeaderItem::new("关闭").on_press(move || close_ios())])
            .header_right(
                ui::button()
                    .variant(ui::ButtonVariant::Ghost)
                    .size(ui::Size::Sm)
                    .on_press(move |_: &_| close())
                    .child("关闭"),
            );
    }

    nsh_base::nav_stack()
        .flex_1()
        .child(list_page)
        .child(when(true, move || {
            if cfg!(target_os = "android") {
                provide_context(ui::SheetHeaderScroll(detail_scrolled));
            }
            example_pages(opened_example, close_example)
        }))
        .into_element()
}

fn debug_panel_stack(
    theme_state: SharedThemeState,
    in_sheet: bool,
    on_close_panel: Option<std::rc::Rc<dyn Fn()>>,
) -> AnyElement {
    let home_title = format!("nsh-comp - {}", env!("CARGO_PKG_VERSION"));
    let open_sections_in_sheet = signal(false);
    let home_model = signal(build_debug_home_model(false, in_sheet));
    let active_section = signal(None::<String>);
    let sheet_section = signal(None::<String>);
    let sheet_example = signal(None::<String>);
    let section_scrolled = signal(false);
    let detail_scrolled = signal(false);
    let panel_sheet_open = signal(false);

    // 「组件示例」页自身的目录与选中的三级组件页
    let catalog_model = signal(build_catalog_model());
    let active_example = signal(None::<String>);

    let close_section = move || {
        home_model.update(|m| m.opened = None);
        catalog_model.update(|m| m.opened = None);
        active_example.set(None);
        active_section.set(None);
    };
    let close_example = move || {
        catalog_model.update(|m| m.opened = None);
        active_example.set(None);
    };

    let on_home_action = move |id: &str, action: ListAction| match (id, action) {
        ("open-in-sheet", ListAction::Switch(enabled)) => {
            open_sections_in_sheet.set(enabled);
            home_model.update(|m| {
                if let Some(row) = m.row_mut("open-in-sheet") {
                    row.kind = ui::ListKind::Switch(enabled);
                }
            });
            if !enabled {
                sheet_section.set(None);
            }
        }
        ("open-panel-sheet", ListAction::Press) => {
            panel_sheet_open.set(true);
        }
        (key @ ("component-examples" | "components" | "about" | "theme"), ListAction::Open) => {
            if open_sections_in_sheet.get_untracked() {
                section_scrolled.set(false);
                sheet_example.set(None);
                sheet_section.set(Some(key.to_owned()));
            } else {
                home_model.update(|m| m.opened = Some(key.to_owned()));
                active_section.set(Some(key.to_owned()));
            }
        }
        _ => {}
    };

    let on_catalog_action = move |id: &str, action: ListAction| {
        if action == ListAction::Open && catalog::find_title(id).is_some() {
            catalog_model.update(|m| m.opened = Some(id.to_owned()));
            active_example.set(Some(id.to_owned()));
        }
    };

    let mut root_page = nsh_base::nav_page()
        .key(if in_sheet { "sheet-home" } else { "home" })
        .title(home_title.clone())
        .header_large_title(!in_sheet)
        .header_transparent(transparent_header())
        .header_background_on_scroll(transparent_header())
        .header_style_with(crate::gallery::header_style)
        .header(desktop_nav_header(
            home_title,
            None::<fn()>,
            if let Some(close) = on_close_panel.clone() {
                Some(
                    ui::button()
                        .variant(ui::ButtonVariant::Ghost)
                        .size(ui::Size::Sm)
                        .on_press(move |_: &_| close())
                        .child("关闭")
                        .into_element(),
                )
            } else {
                Some(
                    ui::badge()
                        .variant(ui::BadgeVariant::Secondary)
                        .child(format!("{} 项", CATALOG.len()))
                        .into_element(),
                )
            },
        ))
        .child(
            view()
                .flex_1()
                .bg(page_bg)
                .child(navigation_list(home_model, on_home_action)),
        );

    if let Some(close) = on_close_panel {
        let close_ios = close.clone();
        root_page = root_page
            .header_right_items(vec![HeaderItem::new("关闭").on_press(move || close_ios())])
            .header_right(
                ui::button()
                    .variant(ui::ButtonVariant::Ghost)
                    .size(ui::Size::Sm)
                    .on_press(move |_: &_| close())
                    .child("关闭"),
            );
    }

    let section_title = |key: &str| match key {
        "component-examples" => "组件示例",
        "components" => "组件总览",
        "about" => "关于",
        "theme" => "主题切换",
        _ => "详情",
    };

    let render_section = move |key: &str| -> AnyElement {
        match key {
            "component-examples" => view()
                .flex_1()
                .bg(page_bg)
                .child(navigation_list(catalog_model, on_catalog_action))
                .into_element(),
            "components" => sections::overview_page().into_element(),
            "about" => sections::about_page().into_element(),
            "theme" => sections::theme_page(
                theme_state.accent_mode,
                theme_state.custom_hex,
                theme_state.radius_mode,
                theme_state.appearance_mode,
                theme_state.base_tokens,
                theme_state.persist,
            )
            .into_element(),
            _ => page(key),
        }
    };

    view()
        .flex_1()
        .bg(page_bg)
        .text_color(|| theme().foreground)
        .child(
            nsh_base::nav_stack()
                .flex_1()
                .child(root_page)
                .child(when(
                    move || active_section.get().is_some(),
                    move || {
                        let key = active_section.get_untracked().unwrap_or_default();
                        let title = section_title(&key);
                        let is_large = key == "component-examples" && !in_sheet;
                        nsh_base::nav_page()
                            .key(key.clone())
                            .title(title)
                            .header_large_title(is_large)
                            .header_transparent(transparent_header())
                            .header_background_on_scroll(transparent_header())
                            .header_style_with(crate::gallery::header_style)
                            .on_dismiss(close_section)
                            .child(ui::sheet_page_back().on_back(close_section))
                            .header(desktop_nav_header(title, Some(close_section), None))
                            .child(render_section(&key))
                    },
                ))
                .child(example_pages(active_example, close_example)),
        )
        // 保留 Sheet 外壳，内容在每次打开时按当次分区创建，退出动画期间沿用原页面。
        .child(
            ui::native_sheet()
                .edge_to_edge(nsh_core::element::os() == nsh_core::platform::Os::Android)
                .panel_background(|| Some(page_bg()))
                .grabber_background(move || {
                    let scrolled = if sheet_example.with(Option::is_some) {
                        detail_scrolled.get()
                    } else {
                        section_scrolled.get()
                    };
                    // 滚到顶部时透出面板底色，滚动后与标题栏共用背景令牌。
                    (cfg!(target_os = "android") && scrolled).then(|| color(theme().background))
                })
                .open(move || sheet_section.get().is_some())
                .default_detent(SheetDetent::Fraction(Percentage(0.85)))
                .detents(vec![
                    SheetDetent::Medium,
                    SheetDetent::Fraction(Percentage(0.85)),
                ])
                .on_open_change(move |open: &bool| {
                    if !*open {
                        sheet_section.set(None);
                    }
                })
                .child(when(true, move || {
                    let key = sheet_section.get_untracked().unwrap_or_default();
                    let title = section_title(&key);
                    let dismiss = move || sheet_section.set(None);
                    let close_rc: std::rc::Rc<dyn Fn()> = std::rc::Rc::new(dismiss);
                    if cfg!(target_os = "android") {
                        provide_context(ui::SheetHeaderScroll(section_scrolled));
                    }
                    if key == "component-examples" {
                        component_examples_stack(detail_scrolled, sheet_example, Some(close_rc))
                    } else {
                        nsh_base::nav_stack()
                            .flex_1()
                            .child(
                                nsh_base::nav_page()
                                    .key(format!("sheet-{key}"))
                                    .title(title)
                                    .header_transparent(transparent_header())
                                    .header_background_on_scroll(transparent_header())
                                    .header_style_with(crate::gallery::header_style)
                                    .header_right_items(vec![
                                        HeaderItem::new("关闭").on_press(dismiss),
                                    ])
                                    .header_right(
                                        ui::button()
                                            .variant(ui::ButtonVariant::Ghost)
                                            .size(ui::Size::Sm)
                                            .on_press(move |_: &_| dismiss())
                                            .child("关闭"),
                                    )
                                    .header(desktop_nav_header(
                                        title,
                                        None::<fn()>,
                                        Some(
                                            ui::button()
                                                .variant(ui::ButtonVariant::Ghost)
                                                .size(ui::Size::Sm)
                                                .on_press(move |_: &_| dismiss())
                                                .child("关闭")
                                                .into_element(),
                                        ),
                                    ))
                                    .child(render_section(&key)),
                            )
                            .into_element()
                    }
                })),
        )
        // 面板模式：以 NativeSheet 打开完整调试首页（限制为 85% 高度，避免 iOS 26 满高变色）
        .child(when(
            move || !in_sheet,
            move || {
                let dismiss = move || panel_sheet_open.set(false);
                let close_rc: std::rc::Rc<dyn Fn()> = std::rc::Rc::new(dismiss);
                ui::native_sheet()
                    .edge_to_edge(nsh_core::element::os() == nsh_core::platform::Os::Android)
                    .open(panel_sheet_open)
                    .grabber(false)
                    .detents(vec![SheetDetent::Fraction(Percentage(0.85))])
                    .on_open_change(move |open: &bool| panel_sheet_open.set(*open))
                    .child(debug_panel_stack(theme_state, true, Some(close_rc)))
            },
        ))
        .into_element()
}

fn home_inner(persist: bool) -> impl IntoElement {
    let current = theme::tokens();
    let base = if persist {
        let mut defaults = theme::default_overrides().over(&current);
        if let Some(origin) = current.number("dialog-from-press") {
            defaults.set_number("dialog-from-press", origin);
            defaults.mark_unitless("dialog-from-press");
        }
        let with_default = std::sync::Arc::new(defaults);
        if current.number("radius") != Some(theme::DEFAULT_RADIUS)
            || current.number("dialog-from-press").is_none()
        {
            theme::set_tokens((*with_default).clone());
        }
        with_default
    } else {
        current
    };
    let (accent, custom_hex, radius, appearance) = if persist {
        sections::load_and_apply_saved_theme(&base)
    } else {
        (
            "默认".to_string(),
            0x7c3aed_u32,
            "默认".to_string(),
            "跟随系统".to_string(),
        )
    };
    let theme_state = SharedThemeState {
        accent_mode: signal(accent),
        custom_hex: signal(custom_hex),
        radius_mode: signal(radius),
        appearance_mode: signal(appearance),
        base_tokens: signal(base),
        persist,
    };

    view()
        .flex_1()
        .bg(page_bg)
        .text_color(|| theme().foreground)
        .child(debug_panel_stack(theme_state, false, None))
        .child(ui::toaster())
}

/// 完整的组件库示例首页：对标 `rn-ui-kit` 调试首页 + 原生 `nav_stack` + `NativeList` + 全局 `Toaster`。
/// 嵌入业务宿主时默认不读取本地存储，也不在挂载时重置宿主主题。
pub fn home() -> impl IntoElement {
    home_inner(false)
}

/// 独立示例宿主入口：在 `home()` 基础上启用本地主题偏好持久化（通过 `nsh_core::storage::Storage` 保存并在重启后恢复）。
pub fn home_with_persisted_theme() -> impl IntoElement {
    home_inner(true)
}
