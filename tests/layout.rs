#![cfg(feature = "gallery")]
use nsh_components::{
    core::{Size, platform::Os, prelude::*},
    gallery,
};
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

#[component]
fn Folds() -> impl IntoElement {
    gallery::page("accordion")
}

#[component]
fn ItemDemo() -> impl IntoElement {
    gallery::page("item")
}

#[component]
fn TabsDemo() -> impl IntoElement {
    gallery::page("tabs")
}

#[component]
fn BothTabs() -> impl IntoElement {
    view()
        .flex_1()
        .flex_col()
        .child(gallery::page("tabs"))
        .child(gallery::page("nsh-tabs"))
}

#[component]
fn SplitDemo() -> impl IntoElement {
    gallery::page("resizable-panel-group")
}

#[component]
fn ScrollDemo() -> impl IntoElement {
    gallery::page("scroll-area")
}

fn start<C: Component<Props = ()>>(os: Os) -> Headless {
    let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<C>());
    cfg.viewport = Size::new(px(480.), px(1600.));
    cfg.environment.os = os;
    let mut app = Headless::start(cfg).unwrap();
    app.first_render().unwrap();
    app
}

#[test]
fn interactions() {
    for os in [Os::MacOs, Os::Windows, Os::Linux] {
        let app = start::<ItemDemo>(os);
        assert!(app.screen().shows("账户安全"));
        assert!(app.screen().shows("同步频率"));

        let mut app = start::<TabsDemo>(os);
        app.press("text:设置").unwrap();
        assert!(app.screen().shows("管理项目偏好与成员权限。"));

        let app = start::<SplitDemo>(os);
        assert!(app.screen().shows("侧边导航栏"));
        assert!(app.screen().shows("主内容区"));

        let mut app = start::<Folds>(os);
        app.press("text:移动端原生组件如何接入？").unwrap();
        assert!(
            app.screen().shows(
                "NativeList、液态玻璃按钮、原生 Select 等在 iOS/Android 自动走平台原生控件。"
            )
        );

        let app = start::<ScrollDemo>(os);
        assert!(app.screen().shows("滚动条目 #01"));
    }
}

#[test]
fn tabs_switch_in_both_directions_on_mobile() {
    for os in [Os::Android, Os::Ios] {
        let mut app = start::<TabsDemo>(os);
        for (label, content) in [
            ("设置", "管理项目偏好与成员权限。"),
            ("设置", "管理项目偏好与成员权限。"),
            ("概览", "项目整体状态与最近活动。"),
            ("动态", "团队的最新操作记录会显示在这里。"),
        ] {
            app.press(&format!("text:{label} >> nth=0")).unwrap();
            app.wait_for(content).unwrap();
        }
    }
}

#[test]
fn official_and_custom_tabs_keep_independent_selections() {
    let mut app = start::<BothTabs>(Os::Android);
    app.press("text:设置").unwrap();
    app.press("text:本月").unwrap();
    app.wait_for("本月的活动。").unwrap();
    app.press("text:安全").unwrap();
    app.wait_for("管理登录设备。").unwrap();
    assert!(app.screen().shows("管理项目偏好与成员权限。"));
    app.press("text:概览 >> nth=1").unwrap();
    app.wait_for("下划线风格适合内容分区导航。").unwrap();
    assert!(app.screen().shows("本月的活动。"));
    assert!(app.screen().shows("管理项目偏好与成员权限。"));
}
