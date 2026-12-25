use nsh_components::ui::{hex_to_hsla, hsla_to_hex};

#[test]
fn color_hex_roundtrip() {
    for hex in [0x000000, 0xffffff, 0x3b82f6, 0xef4444, 0x10b981, 0xf59e0b] {
        assert_eq!(hsla_to_hex(hex_to_hsla(hex)), hex);
    }
}

#[cfg(feature = "gallery")]
mod gallery_tests {
    use nsh_components::{
        core::{Size, platform::Os, prelude::*},
        gallery,
    };
    use nsh_engine::EngineConfig;
    use nsh_testing::Headless;

    #[component]
    fn Checks() -> impl IntoElement {
        gallery::page("checkbox")
    }

    #[component]
    fn Shipping() -> impl IntoElement {
        gallery::page("radio-group")
    }

    #[component]
    fn Bold() -> impl IntoElement {
        gallery::page("toggle")
    }

    #[component]
    fn Formats() -> impl IntoElement {
        gallery::page("toggle-group")
    }

    #[component]
    fn Colors() -> impl IntoElement {
        gallery::page("color-picker")
    }

    fn start<C: Component<Props = ()>>(os: Os) -> Headless {
        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<C>());
        cfg.viewport = Size::new(px(420.), px(2400.));
        cfg.environment.os = os;
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();
        app
    }

    #[test]
    fn basic_choices() {
        for os in [Os::MacOs, Os::Windows, Os::Linux] {
            let mut app = start::<Checks>(os);
            assert!(app.screen().shows("未订阅"));
            app.press("text:接收产品更新").unwrap();
            assert!(app.screen().shows("已订阅"));

            let mut app = start::<Bold>(os);
            app.press("label:粗体").unwrap();
            assert!(app.screen().shows("已启用"));
            app.press("label:粗体").unwrap();
            assert!(app.screen().shows("未启用"));

            let mut app = start::<Shipping>(os);
            assert!(app.screen().shows("已选择标准配送"));
            app.press("text:快速配送（次日达）").unwrap();
            assert!(app.screen().shows("已选择快速配送"), "{os:?}");
        }
    }

    #[test]
    fn toggle_group_changes() {
        for os in [Os::MacOs, Os::Ios, Os::Android] {
            let mut app = start::<Formats>(os);
            app.press("text:斜体").unwrap();
            assert!(app.screen().shows("已选：bold、italic"));
            app.press("text:斜体").unwrap();
            assert!(app.screen().shows("已选：bold"));
            app.press("text:居中").unwrap();
            assert!(app.screen().shows("当前对齐：center"));
        }
    }

    #[test]
    fn swatch_changes_color() {
        let mut app = start::<Colors>(Os::MacOs);
        app.press("label:#ef4444").unwrap();
        assert!(
            app.screen()
                .texts()
                .iter()
                .any(|s| s.to_lowercase().contains("当前颜色：#ef4444"))
        );
    }
}
