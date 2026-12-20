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
