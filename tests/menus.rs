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

#[component]
fn DropdownPage() -> impl IntoElement {
    gallery::page("dropdown")
}

#[test]
fn dropdown_actions_keep_the_trigger_and_allow_repeating() {
    let mut app = mount::<DropdownPage>();
    for _ in 0..2 {
        app.press("text:打开菜单 >> nth=0").unwrap();
        app.wait_for("text:新建文件").unwrap();
        app.press("text:新建文件").unwrap();
        assert!(app.shows("最近动作：新建文件"));
        assert!(app.shows("打开菜单"));
    }
    app.press("text:编辑菜单").unwrap();
    app.press("text:一级标题").unwrap();
    assert!(app.shows("最近动作：一级标题"));
}

#[test]
fn dropdown_keeps_controlled_checks_open() {
    let mut app = mount::<DropdownPage>();
    app.press("text:段落对齐").unwrap();
    app.press("text:居中对齐").unwrap();
    assert!(app.shows("当前对齐：居中对齐"));
    app.press("text:右对齐").unwrap();
    assert!(app.shows("当前对齐：右对齐"));
    app.press_key("escape").unwrap();
    app.press("text:文字样式").unwrap();
    app.press("text:粗体").unwrap();
    app.press("text:下划线").unwrap();
    assert!(app.shows("文字样式：斜体、下划线"));
}

#[component]
fn CustomDropdown() -> impl IntoElement {
    use nsh_components::ui::{DropdownItem, dropdown};
    let result = signal(SharedString::from("未执行"));
    view()
        .child(
            dropdown()
                .native(false)
                .label("文档操作")
                .trigger(view().child("更多操作"))
                .items(vec![
                    DropdownItem::new("disabled", "复制").disabled(true),
                    DropdownItem::new("copy-link", "复制"),
                ])
                .on_select(move |id: &SharedString| result.set(id.clone())),
        )
        .child(text(move || result.get()))
}

#[test]
fn dropdown_custom_trigger_respects_disabled_items_and_reports_id() {
    let mut app = mount::<CustomDropdown>();
    app.press("更多操作").unwrap();
    assert!(
        app.press("text:复制 >> nth=0")
            .unwrap_err()
            .contains("disabled")
    );
    assert!(app.shows("未执行"));
    app.press("text:复制 >> nth=1").unwrap();
    app.wait_for("copy-link").unwrap();
}

#[test]
fn dropdown_position_and_scroll() {
    for os in [Os::Ios, Os::Android, Os::MacOs] {
        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<DropdownPage>());
        cfg.environment.os = os;
        cfg.environment.idiom = if os == Os::MacOs {
            Idiom::Desktop
        } else {
            Idiom::Phone
        };
        cfg.viewport = Size::new(px(402.), px(1500.));
        if os == Os::Android {
            cfg.environment.safe_area.top = px(80.);
        }
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();
        let trigger = "text:打开菜单 >> nth=2";
        let button = app.screen().layout(trigger).unwrap().unwrap().bounds;
        app.press(trigger).unwrap();
        app.wait_for("text:新建文件").unwrap();
        let menus = |app: &Headless| {
            app.screen()
                .layout_nodes()
                .into_iter()
                .filter_map(|node| {
                    let scroll = node.scroll?;
                    // 排除 Gallery 页面本身。
                    let bounds = node.bounds;
                    if bounds.size.width == px(402.) {
                        return None;
                    }
                    let content = scroll.content_size.unwrap();
                    assert!(!scroll.horizontal);
                    assert!(
                        content.width <= bounds.size.width,
                        "{os:?} {content:?} {bounds:?}"
                    );
                    Some((bounds, content))
                })
                .collect::<Vec<_>>()
        };
        let short = menus(&app);
        assert!(!short.is_empty());
        for (bounds, _) in short {
            assert!(
                bounds.origin.y >= button.origin.y + button.size.height,
                "{os:?} {button:?} {bounds:?}"
            );
            let x = bounds.origin.x.0;
            let width = bounds.size.width.0;
            if os == Os::MacOs {
                // 全宽按钮右缘在 361，滚动区还需扣掉菜单内边距。
                assert!((x + width - 356.).abs() <= 1.);
            } else {
                assert!((x + width / 2. - 201.).abs() <= 1.);
            }
        }
        app.press_key("escape").unwrap();
        app.press("浏览全部文档").unwrap();
        app.wait_for("项目文档 01").unwrap();
        assert!(menus(&app).iter().any(|(bounds, content)| {
            bounds.size.height <= px(280.) && content.height > bounds.size.height
        }));
    }
}

#[test]
fn android_top_inset_moves_trigger_and_popover_together() {
    let positions = |top: f32| {
        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<PopoverPage>());
        cfg.environment.os = Os::Android;
        cfg.environment.idiom = Idiom::Phone;
        cfg.environment.safe_area.top = px(top);
        cfg.viewport = Size::new(px(402.), px(900.));
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();
        let trigger = app
            .screen()
            .layout("text:打开 Popover")
            .unwrap()
            .unwrap()
            .bounds;
        app.press("打开 Popover").unwrap();
        app.wait_for("图层尺寸").unwrap();
        let panel = app
            .screen()
            .layout("text:图层尺寸")
            .unwrap()
            .unwrap()
            .bounds;
        assert!(panel.origin.y > trigger.origin.y + trigger.size.height);
        (trigger.origin.y, panel.origin.y)
    };
    let (button, panel) = positions(0.);
    let (inset_button, inset_panel) = positions(80.);
    assert_eq!(inset_button - button, px(80.));
    assert_eq!(inset_panel - panel, px(80.));
}
