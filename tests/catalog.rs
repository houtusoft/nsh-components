#![cfg(feature = "gallery")]
use nsh_components::{core::prelude::*, gallery};
use nsh_core::platform::{Idiom, Os};
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

#[component]
fn Browser() -> impl IntoElement {
    gallery::home()
}

#[test]
fn distinct_routes() {
    let keys = gallery::CATALOG
        .iter()
        .map(|e| e.0)
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(keys.len(), 65);
    assert_eq!(gallery::CATALOG.len(), 65);
    for required in [
        "tabs",
        "nsh-tabs",
        "dropdown",
        "dropdown-menu",
        "native-list",
        "native-dialog",
        "native-sheet",
        "glass-effect",
        "color-picker",
        "link",
        "search-field",
        "button",
        "data-table",
        "command",
        "tree",
        "resizable-panel-group",
        "toaster",
    ] {
        assert!(keys.contains(required), "missing catalog route: {required}");
    }
    for removed in [
        "close-button",
        "tag-group",
        "text",
        "surface",
        "pressable-feedback",
        "scroll-shadow",
        "input-otp",
        "menubar",
    ] {
        assert!(
            !keys.contains(removed),
            "deleted route still present: {removed}"
        );
    }
}

#[test]
fn desktop_header_round_trip() {
    let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<Browser>());
    cfg.viewport = nsh_core::Size::new(px(420.), px(2400.));
    cfg.environment.os = Os::MacOs;
    cfg.environment.idiom = Idiom::Desktop;
    let mut app = Headless::start(cfg).unwrap();
    app.first_render().unwrap();

    // 调试首页对标 rn-ui-kit 结构
    app.wait_for("text:调试分区").unwrap();
    app.wait_for("text:组件示例").unwrap();
    app.wait_for("text:组件总览").unwrap();
    app.wait_for("text:关于").unwrap();
    app.wait_for("text:主题切换").unwrap();

    // 进入「组件示例」并确认两组标题与往返多个组件详情页
    app.press("text:组件示例").unwrap();
    app.wait_for("text:原生扩展与自定义组件").unwrap();
    app.wait_for("text:NSH 官方组件").unwrap();
    app.wait_for("text:NativeList").unwrap();
    for title in ["NativeList", "Button", "Checkbox"] {
        app.press(&format!("text:{title}")).unwrap();
        app.wait_for("text:返回").unwrap();
        if title == "NativeList" {
            app.press("text:导航").unwrap();
            app.wait_for("text:工作区详情").unwrap();
            assert!(!app.screen().shows("返回列表"));
            app.press("text:返回").unwrap();
            app.wait_for("text:成员").unwrap();
        }
        app.press("text:返回").unwrap();
        app.wait_for("text:NativeList").unwrap();
    }
    // 返回调试首页
    app.press("text:返回").unwrap();
    app.wait_for("text:调试分区").unwrap();

    // 进入其他调试分区与主题切换
    for (entry, expected) in [
        ("组件总览", "原生扩展与自定义组件"),
        ("关于", "运行环境"),
        ("主题切换", "主题模式"),
    ] {
        app.press(&format!("text:{entry}")).unwrap();
        app.wait_for(&format!("text:{expected}")).unwrap();
        app.press("text:返回").unwrap();
        app.wait_for("text:调试分区").unwrap();
    }

    // 面板模式：以 NativeSheet 打开调试首页并关闭
    app.press("text:以 NativeSheet 打开调试首页").unwrap();
    app.wait_for("text:关闭").unwrap();
    app.press("text:关闭").unwrap();
    app.wait_for("text:以 NativeSheet 打开调试首页").unwrap();
}

#[test]
fn android_sheet_sections_reopen_with_current_content() {
    let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<Browser>());
    cfg.viewport = nsh_core::Size::new(px(420.), px(1000.));
    cfg.environment.os = Os::Android;
    cfg.environment.idiom = Idiom::Phone;
    let mut app = Headless::start(cfg).unwrap();
    app.first_render().unwrap();
    app.press("text:分区嵌套 NativeSheet").unwrap();
    for (entry, expected) in [
        ("主题切换", "主题模式"),
        ("关于", "运行环境"),
        ("组件示例", "NativeList"),
    ] {
        app.press(&format!("text:{entry}")).unwrap();
        app.wait_for(&format!("text:{expected}")).unwrap();
        if entry == "组件示例" {
            app.press("text:NativeList").unwrap();
            app.press("text:导航").unwrap();
            app.wait_for("text:工作区详情").unwrap();
            app.back().unwrap();
            app.wait_for("text:成员").unwrap();
            app.back().unwrap();
            app.wait_for("text:NativeList").unwrap();
        }
        app.back().unwrap();
        app.wait_for("text:调试分区").unwrap();
    }
}

#[test]
fn android_gallery_sheet_stretch_matches_page_in_both_themes() {
    use nsh_core::{MountItem, platform::ColorScheme};
    use std::sync::{Arc, Mutex};

    for (scheme, expected) in [
        (ColorScheme::Light, 0xf2f2f7ff),
        (ColorScheme::Dark, 0x000000ff),
    ] {
        for nested in [false, true] {
            let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<Browser>());
            cfg.viewport = nsh_core::Size::new(px(420.), px(1000.));
            cfg.environment.os = Os::Android;
            cfg.environment.idiom = Idiom::Phone;
            cfg.environment.color_scheme = scheme;
            cfg.clock = nsh_engine::Clock::manual(std::time::SystemTime::now());
            let mut app = Headless::start(cfg).unwrap();
            let fill = Arc::new(Mutex::new(None));
            let observed = fill.clone();
            app.observe(move |_, batch| {
                for item in &batch.items {
                    if let MountItem::ViewStyle { style, .. } = item
                        && let Some(effects) = &style.effects
                        && let Some(shadow) = effects
                            .box_shadows
                            .iter()
                            .find(|s| s.offset_y >= px(41.9) && s.blur == px(0.))
                    {
                        *observed.lock().unwrap() =
                            Some((style.background_color.0, shadow.color.0));
                    }
                }
            });
            app.first_render().unwrap();
            if nested {
                app.press("text:分区嵌套 NativeSheet").unwrap();
                app.press("text:组件示例").unwrap();
            } else {
                app.press("text:以 NativeSheet 打开调试首页").unwrap();
            }
            app.run_for(std::time::Duration::from_millis(400)).unwrap();
            assert_eq!(
                *fill.lock().unwrap(),
                Some((expected, expected)),
                "{scheme:?}, nested={nested}"
            );
        }
    }
}
