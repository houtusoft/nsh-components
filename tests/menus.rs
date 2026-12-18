#![cfg(feature = "gallery")]
use nsh_components::gallery;
use nsh_core::{
    Size,
    platform::{Idiom, Os},
    prelude::*,
};
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

fn mount<C: nsh_core::element::Component>() -> Headless
where
    C::Props: Default,
{
    let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<C>());
    cfg.environment.os = Os::MacOs;
    cfg.environment.idiom = Idiom::Desktop;
    cfg.viewport = Size::new(px(520.), px(1600.));
    let mut app = Headless::start(cfg).unwrap();
    app.first_render().unwrap();
    app
}

#[component]
fn DropPage() -> impl IntoElement {
    gallery::page("dropdown-menu")
}

#[component]
fn PopoverPage() -> impl IntoElement {
    gallery::page("popover")
}

#[component]
fn ContextPage() -> impl IntoElement {
    gallery::page("context-menu")
}

#[component]
fn TooltipPage() -> impl IntoElement {
    gallery::page("tooltip")
}

#[component]
fn CommandPage() -> impl IntoElement {
    gallery::page("command")
}

#[test]
fn dropdown_menu_select_and_checkbox() {
    let mut app = mount::<DropPage>();
    app.wait_for("最近动作：尚未选择 · 状态栏：显示 · 对齐：left")
        .unwrap();
    app.press("打开菜单").unwrap();
    app.press("显示状态栏").unwrap();
    app.wait_for("最近动作：尚未选择 · 状态栏：隐藏 · 对齐：left")
        .unwrap();
    app.press_key("escape").unwrap();
    app.press("打开菜单").unwrap();
    app.press("新建文件").unwrap();
    app.wait_for("最近动作：新建文件 · 状态栏：隐藏 · 对齐：left")
        .unwrap();
}

#[test]
fn popover_edit() {
    let mut app = mount::<PopoverPage>();
    app.wait_for("当前宽度：100%").unwrap();
    app.press("打开 Popover").unwrap();
    app.wait_for("图层尺寸").unwrap();
    app.type_text("label:宽度", "px").unwrap();
    app.wait_for("当前宽度：100%px").unwrap();
    app.press_key("escape").unwrap();
}

#[test]
fn context_selection_and_cancel() {
    let mut app = mount::<ContextPage>();
    app.right_click("id:touch").unwrap();
    app.wait_for("重命名").unwrap();
    app.press_key("escape").unwrap();
    app.wait_for("最近动作：尚未选择 · 详细信息：显示").unwrap();
    app.right_click("id:touch").unwrap();
    app.press("移动到归档").unwrap();
    app.wait_for("最近动作：归档 · 详细信息：显示").unwrap();
}

#[test]
fn hover_hint() {
    let mut app = mount::<TooltipPage>();
    app.hover("悬停或聚焦").unwrap();
    app.wait_for("保存当前修改").unwrap();
}

#[test]
fn command_palette_select() {
    let mut app = mount::<CommandPage>();
    app.press("打开命令面板").unwrap();
    app.wait_for("新建笔记").unwrap();
    app.press("新建笔记").unwrap();
    app.wait_for("最近命令：new-note").unwrap();
}
