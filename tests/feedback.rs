#![cfg(feature = "gallery")]
use nsh_components::{core::prelude::*, gallery};
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

#[component]
fn Upload() -> impl IntoElement {
    gallery::page("progress")
}

#[component]
fn Member() -> impl IntoElement {
    gallery::page("skeleton")
}

#[component]
fn Saving() -> impl IntoElement {
    gallery::page("spinner")
}

#[component]
fn Glass() -> impl IntoElement {
    gallery::page("glass-effect")
}

fn render<C: Component<Props = ()>>() -> Headless {
    let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<C>());
    cfg.viewport = nsh_core::Size::new(px(420.), px(1200.));
    let mut a = Headless::start(cfg).unwrap();
    a.first_render().unwrap();
    a
}

#[test]
fn test_upload() {
    let mut a = render::<Upload>();
    assert_eq!(a.screen().count("text:35%").unwrap(), 1);
    for (key, result) in [("-15", "20%"), ("+15", "35%"), ("+15", "50%")] {
        a.press(&format!("text:{key}")).unwrap();
        assert_eq!(a.screen().count(&format!("text:{result}")).unwrap(), 1);
    }
}

#[test]
fn test_member() {
    let mut a = render::<Member>();
    for (key, n) in [("显示内容", 1), ("重新加载", 0)] {
        a.press(&format!("text:{key}")).unwrap();
        assert_eq!(a.screen().count("text:设计团队").unwrap(), n);
    }
}

#[test]
fn test_saving() {
    let mut a = render::<Saving>();
    for (key, n) in [("停止加载", 0), ("开始加载", 1)] {
        a.press(&format!("text:{key}")).unwrap();
        assert_eq!(a.screen().count("label:正在保存").unwrap(), n);
    }
}

#[test]
fn test_glass_effect_controls() {
    let mut a = render::<Glass>();
    a.press("text:Clear").unwrap();
    a.wait_for("text:当前配置：Clear · 可交互 · 无 tint · 24pt")
        .unwrap();
    a.press("text:着色").unwrap();
    a.press("text:海洋蓝").unwrap();
    a.wait_for("text:当前配置：Clear · 可交互 · 海洋蓝 · 24pt")
        .unwrap();
    a.press("text:形状").unwrap();
    a.press("text:胶囊").unwrap();
    a.wait_for("text:当前配置：Clear · 可交互 · 海洋蓝 · 胶囊")
        .unwrap();
    a.press("text:播放").unwrap();
    assert_eq!(a.screen().count("text:暂停").unwrap(), 1);
    a.press("text:收藏").unwrap();
    a.wait_for("text:最近操作：已收藏").unwrap();
    a.press("text:顶栏").unwrap();
    a.wait_for("text:顶部控制栏").unwrap();
    a.press("text:隐藏").unwrap();
    assert_eq!(a.screen().count("text:顶部控制栏").unwrap(), 0);
    assert_eq!(a.screen().count("text:悬浮控制栏").unwrap(), 0);
}

#[test]
fn glass_search_follows_keyboard_without_remounting() {
    let mut app = render::<Glass>();
    app.press("text:搜索").unwrap();
    app.set_environment("底部安全区", |e| e.safe_area.bottom = px(34.))
        .unwrap();
    let field = "label:搜索色卡";
    let bounds = |app: &Headless| app.screen().layout(field).unwrap().unwrap().bounds;
    let close = "label:收起搜索键盘";
    let initial = bounds(&app).origin.y;
    assert_eq!(app.screen().count(close).unwrap(), 0);
    let id = app.screen().id(field).unwrap();
    app.type_text(field, "玫红").unwrap();
    assert!(app.shows("2. 落日玫红"));
    assert!(!app.shows("1. 极光青蓝"));
    let full_width = bounds(&app).size.width;
    app.set_environment("打开键盘", |e| e.keyboard_height = px(310.))
        .unwrap();
    assert_eq!(bounds(&app).origin.y, initial - px(310. - 34.));
    assert_eq!(app.screen().id(field).unwrap(), id);
    assert!(bounds(&app).size.width < full_width);
    app.press(close).unwrap();
    assert!(!app.shows("1. 极光青蓝"));
    app.set_environment("关闭键盘", |e| {
        e.keyboard_height = px(0.);
        e.keyboard_duration = 250.;
    })
    .unwrap();
    app.wait(std::time::Duration::from_millis(300)).unwrap();
    assert_eq!(bounds(&app).origin.y, initial);
    assert_eq!(bounds(&app).size.width, full_width);
    assert_eq!(app.screen().id(field).unwrap(), id);
    assert_eq!(app.screen().count(close).unwrap(), 0);
    app.press("label:清除搜索").unwrap();
    assert!(app.shows("1. 极光青蓝"));
}

#[test]
fn glass_toolbar_waits_for_keyboard_and_cancels_stale_hide() {
    let mut app = render::<Glass>();
    app.press("text:键盘").unwrap();
    assert!(!app.shows("收起键盘"));
    app.set_environment("显示键盘", |e| e.keyboard_height = px(320.))
        .unwrap();
    app.wait_for("text:收起键盘").unwrap();
    app.set_environment("开始收起", |e| {
        e.keyboard_duration = 250.;
        e.keyboard_height = px(0.);
    })
    .unwrap();
    assert!(app.shows("收起键盘"));
    app.set_environment("再次弹出", |e| e.keyboard_height = px(320.))
        .unwrap();
    app.wait(std::time::Duration::from_millis(300)).unwrap();
    assert!(app.shows("收起键盘"));
    app.set_environment("收起", |e| e.keyboard_height = px(0.))
        .unwrap();
    app.wait(std::time::Duration::from_millis(300)).unwrap();
    assert!(!app.shows("收起键盘"));
}
