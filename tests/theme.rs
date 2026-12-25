use nsh_components::theme::*;

#[test]
fn default_tokens_sets_22pt_radius_and_preserves_host_colors() {
    assert_eq!(DEFAULT_RADIUS, 22.0);
    let defaults = default_tokens();
    assert_eq!(defaults.number("radius"), Some(22.0));
    assert_eq!(defaults.number("dialog-from-press"), Some(0.));

    let mut host = tokens_of(None).unwrap();
    host.set_number("host-size", 23.);
    let merged = default_overrides().over(&host);
    assert_eq!(merged.number("radius"), Some(22.0));
    assert_eq!(merged.number("host-size"), Some(23.));
    assert_eq!(merged.color("primary"), host.color("primary"));
}

#[test]
fn contrast_and_host_preservation() {
    let mut base = tokens_of(None).unwrap();
    base.set_number("host-size", 23.);
    assert_eq!(PRESETS.len(), 9);
    for seed in PRESETS
        .iter()
        .map(|p| p.1)
        .chain([0, 0xffffff, 0x777777, 0xffff00, 0xff00ff])
    {
        let t = from_seed(seed).over(&base);
        assert_eq!(t.number("host-size"), Some(23.));
        assert_eq!(t.color("card"), base.color("card"));
        for key in ["primary", "accent"] {
            let bg = t.color(key).unwrap();
            let fg = t.color(&format!("{key}-foreground")).unwrap();
            assert!(bg.light.contrast_ratio(fg.light) >= 4.5);
            assert!(bg.dark.contrast_ratio(fg.dark) >= 4.5);
        }
    }
}

#[test]
fn chromatic_seeds_preserve_color_instead_of_black_or_white() {
    let base = tokens_of(None).unwrap();
    // 樱花粉 (#db2777) 自身对白底对比度 >= 4.5，浅色模式主色应保留高饱和粉红而非退化成黑/白。
    let sakura = from_seed(0xdb2777).over(&base);
    let primary = sakura.color("primary").unwrap();
    let accent = sakura.color("accent").unwrap();
    let primary_light_rgb = nsh_components::core::Rgba::from(primary.light);
    assert!(
        primary_light_rgb.r > 0.75 && primary_light_rgb.g < 0.30 && primary_light_rgb.b > 0.35,
        "sakura primary.light should remain pink, got {primary_light_rgb:?}"
    );
    let primary_dark_rgb = nsh_components::core::Rgba::from(primary.dark);
    assert!(
        primary_dark_rgb.r > 0.70 && primary_dark_rgb.r > primary_dark_rgb.g + 0.30,
        "sakura primary.dark should remain chromatic pink, got {primary_dark_rgb:?}"
    );
    // accent 浅色应为高明度淡粉（86% 白 + 14% 主色），深色为低明度暗粉（68% 黑 + 32% 主色）。
    assert!(
        accent.light.l > 0.85,
        "accent.light should be a soft light tint, got {:?}",
        accent.light
    );
    assert!(
        accent.dark.l < 0.35,
        "accent.dark should be a soft dark tint, got {:?}",
        accent.dark
    );
}

#[cfg(feature = "gallery")]
#[test]
fn switching_theme_updates_nsh_ui_button_primary_color() {
    use nsh_components::{core::prelude::*, gallery};
    use nsh_core::platform::{Idiom, Os};
    use nsh_engine::EngineConfig;
    use nsh_testing::Headless;

    #[component]
    fn Demo() -> impl IntoElement {
        gallery::home()
    }

    let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<Demo>());
    cfg.viewport = nsh_core::Size::new(px(420.), px(2400.));
    cfg.environment.os = Os::MacOs;
    cfg.environment.idiom = Idiom::Desktop;
    let mut app = Headless::start(cfg).unwrap();
    app.first_render().unwrap();

    // 默认主题下「主要操作」为 nsh-base 默认中性深色
    app.press("text:组件示例").unwrap();
    app.wait_for("text:Button").unwrap();
    app.press("text:Button").unwrap();
    app.wait_for("text:主要操作").unwrap();
    let before = app
        .screen()
        .view_style("role:button[主要操作]")
        .unwrap()
        .unwrap()
        .background_color
        .unwrap();

    // 切换到 sakura 后，「主要操作」应同步为樱花粉
    app.press("text:返回").unwrap();
    app.wait_for("text:Button").unwrap();
    app.press("text:返回").unwrap();
    app.wait_for("text:主题切换").unwrap();
    app.press("text:主题切换").unwrap();
    app.wait_for("text:主题色").unwrap();
    app.press("text:宿主主题").unwrap();
    app.wait_for("text:sakura").unwrap();
    app.press("text:sakura").unwrap();

    app.press("text:返回").unwrap();
    app.wait_for("text:组件示例").unwrap();
    app.press("text:组件示例").unwrap();
    app.wait_for("text:Button").unwrap();
    app.press("text:Button").unwrap();
    app.wait_for("text:主要操作").unwrap();
    let after = app
        .screen()
        .view_style("role:button[主要操作]")
        .unwrap()
        .unwrap()
        .background_color
        .unwrap();

    assert_ne!(after, before);
    let r = (after >> 24) & 0xff;
    let g = (after >> 16) & 0xff;
    let b = (after >> 8) & 0xff;
    assert!(
        r > 190 && g < 80 && b > 90,
        "expected sakura pink button background, got {after:#010x}"
    );
}

#[cfg(feature = "gallery")]
#[test]
fn persisted_theme_survives_restart() {
    use nsh_components::{core::prelude::*, gallery};
    use nsh_core::{
        platform::{Idiom, Os},
        storage::{StorageBackend, StorageChange},
    };
    use nsh_engine::EngineConfig;
    use nsh_testing::Headless;
    use std::{
        collections::BTreeMap,
        sync::{Arc, Mutex},
    };

    #[derive(Default)]
    struct MemStorage(Mutex<BTreeMap<String, String>>);

    impl StorageBackend for MemStorage {
        fn load(&self) -> Result<BTreeMap<String, String>, String> {
            Ok(self.0.lock().unwrap().clone())
        }
        fn write(&self, change: StorageChange) -> Result<(), String> {
            let mut map = self.0.lock().unwrap();
            match change {
                StorageChange::Set(k, v) => {
                    map.insert(k, v);
                }
                StorageChange::Remove(k) => {
                    map.remove(&k);
                }
                StorageChange::Clear => map.clear(),
            }
            Ok(())
        }
    }

    #[component]
    fn PersistedDemo() -> impl IntoElement {
        gallery::home_with_persisted_theme()
    }

    let storage: Arc<dyn StorageBackend> = Arc::new(MemStorage::default());
    let start_app = |storage: Arc<dyn StorageBackend>| {
        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<PersistedDemo>());
        cfg.viewport = nsh_core::Size::new(px(420.), px(2400.));
        cfg.environment.os = Os::MacOs;
        cfg.environment.idiom = Idiom::Desktop;
        cfg.storage = Some(storage);
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();
        app
    };

    // 旧版无色主色和未知值回退 ocean，显式保存的选择保持原样。
    for (saved, expected) in [
        ("默认", "ocean"),
        ("unknown", "ocean"),
        ("mono", "mono"),
        ("自定义颜色", "自定义颜色"),
    ] {
        let previous = Arc::new(MemStorage::default());
        previous
            .write(StorageChange::Set(
                "nsh-comp.theme.accent".into(),
                saved.into(),
            ))
            .unwrap();
        let mut app = start_app(previous);
        app.press("text:主题切换").unwrap();
        app.wait_for(&format!("text:{expected}")).unwrap();
    }

    // 首次启动：默认基础圆角应为组件库默认 22pt（按钮 radius-md = 20pt），随后切换到 sakura + 18pt 并退出
    {
        let mut app = start_app(storage.clone());
        app.press("text:组件示例").unwrap();
        app.wait_for("text:Button").unwrap();
        app.press("text:Button").unwrap();
        app.wait_for("text:主要操作").unwrap();
        let initial_style = app
            .screen()
            .view_style("role:button[主要操作]")
            .unwrap()
            .unwrap();
        assert_eq!(
            initial_style.background_color,
            Some(0x2563ebff),
            "独立 Gallery 首次启动应使用 ocean"
        );
        assert_eq!(
            initial_style.corner_radii,
            [px(20.), px(20.), px(20.), px(20.)],
            "expected default button radius-md = 20pt (default radius 22pt - 2pt)"
        );
        app.press("text:返回").unwrap();
        app.wait_for("text:Button").unwrap();
        app.press("text:返回").unwrap();
        app.wait_for("text:主题切换").unwrap();

        app.press("text:主题切换").unwrap();
        app.wait_for("text:主题色").unwrap();
        app.press("text:ocean").unwrap();
        app.wait_for("text:sakura").unwrap();
        app.press("text:sakura").unwrap();
        app.press("text:默认").unwrap();
        app.wait_for("text:18pt").unwrap();
        app.press("text:18pt").unwrap();
    }

    // 模拟重启：不进入主题页，直接打开 Button 检查主色与圆角（18 - 2 = 16pt）均已自动恢复
    {
        let mut app = start_app(storage);
        app.press("text:组件示例").unwrap();
        app.wait_for("text:Button").unwrap();
        app.press("text:Button").unwrap();
        app.wait_for("text:主要操作").unwrap();
        let style = app
            .screen()
            .view_style("role:button[主要操作]")
            .unwrap()
            .unwrap();
        let bg = style.background_color.unwrap();
        let r = (bg >> 24) & 0xff;
        let g = (bg >> 16) & 0xff;
        let b = (bg >> 8) & 0xff;
        assert!(
            r > 190 && g < 80 && b > 90,
            "expected restored sakura pink button background after restart, got {bg:#010x}"
        );
        assert_eq!(
            style.corner_radii,
            [px(16.), px(16.), px(16.), px(16.)],
            "expected restored radius-md = 16pt (radius 18pt - 2pt)"
        );
    }
}
