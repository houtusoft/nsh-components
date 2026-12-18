#![cfg(feature = "gallery")]
use nsh_components::gallery;
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

fn mount<C: Component<Props = ()>>() -> Headless {
    let mut config = EngineConfig::new(nsh_testing::windowed_root::<C>());
    config.viewport = nsh_core::Size::new(px(420.), px(1550.));
    config.environment.os = nsh_core::platform::Os::MacOs;
    config.environment.idiom = nsh_core::platform::Idiom::Desktop;
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    app
}

#[component]
fn InputPage() -> impl IntoElement {
    gallery::page("input")
}

#[component]
fn TextAreaPage() -> impl IntoElement {
    gallery::page("textarea")
}

#[component]
fn SearchFieldPage() -> impl IntoElement {
    gallery::page("search-field")
}

#[component]
fn FieldPage() -> impl IntoElement {
    gallery::page("field")
}

#[component]
fn InputGroupPage() -> impl IntoElement {
    gallery::page("input-group")
}

#[component]
fn LabelPage() -> impl IntoElement {
    gallery::page("label")
}

#[test]
fn preview_and_count() {
    let mut app = mount::<InputPage>();
    app.wait_for("等待输入…").unwrap();
    app.type_text("label:组件名称", "组件").unwrap();
    app.wait_for("当前输入：组件").unwrap();

    let mut area = mount::<TextAreaPage>();
    area.type_text("label:项目进展", "中文").unwrap();
    area.wait_for("已输入 2 字").unwrap();
}

#[test]
fn search_and_clear() {
    let mut app = mount::<SearchFieldPage>();
    app.type_text("label:搜索组件或文章…", "设计稿").unwrap();
    app.submit("label:搜索组件或文章…").unwrap();
    app.wait_for("当前输入：设计稿 · 最近提交：设计稿 · 已清除 0 次")
        .unwrap();
    app.press("label:清除搜索").unwrap();
    app.wait_for("当前输入： · 最近提交：设计稿 · 已清除 1 次")
        .unwrap();
}

#[test]
fn validation() {
    let mut app = mount::<FieldPage>();
    app.type_text("label:通知邮箱", "me@").unwrap();
    app.wait_for("请输入有效的电子邮箱地址。").unwrap();
    app.type_text("label:通知邮箱", "example.com").unwrap();
    app.wait_for("此地址仅用于重要通知。").unwrap();
}

#[test]
fn input_group_and_label() {
    let app = mount::<InputGroupPage>();
    assert!(app.screen().shows("https://"));

    let mut labels = mount::<LabelPage>();
    labels.press("text:工作区名称").unwrap();
    assert!(labels.screen().sent(&nsh_core::Command::Focus));
}

#[test]
fn editing_constraints_and_appearance() {
    let mut app = mount::<InputPage>();
    for label in ["label:禁用输入", "label:只读输入"] {
        assert!(app.type_text(label, "x").is_err());
    }
    app.type_text("label:组件名称", "内容").unwrap();
    app.set_environment("深色大字号", |e| {
        e.color_scheme = nsh_core::platform::ColorScheme::Dark;
        e.font_scale = 1.25;
    })
    .unwrap();
    assert_eq!(app.screen().input_text("label:组件名称"), Ok(Some("内容")));
}
