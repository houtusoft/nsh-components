use nsh_components::{base, longbridge, ui};

#[test]
fn builders_keep_upstream_types() {
    let _: fn() -> longbridge::AvatarElement = ui::avatar;
    let _: fn() -> longbridge::BadgeElement = ui::badge;
    let _: fn() -> base::LinkElement = ui::link;
}

#[cfg(feature = "gallery")]
mod examples {
    use nsh_core::prelude::*;
    use nsh_engine::EngineConfig;
    use nsh_testing::{Headless, windowed_root};

    macro_rules! page {
        ($key:literal) => {
            page!($key, nsh_core::platform::Os::MacOs, 480., 2200.)
        };
        ($key:literal, $os:expr, $width:expr, $height:expr) => {{
            #[component]
            fn Example() -> impl IntoElement {
                nsh_components::gallery::page($key)
            }
            let mut cfg = EngineConfig::new(windowed_root::<Example>());
            cfg.viewport = nsh_core::Size::new(px($width), px($height));
            cfg.environment.os = $os;
            let mut app = Headless::start(cfg).unwrap();
            app.first_render().unwrap();
            app
        }};
    }

    #[test]
    fn static_and_new_longbridge_sections() {
        for (app, label) in [
            (page!("avatar"), "Avatar 头像与分组"),
            (page!("badge"), "Default"),
            (page!("alert"), "提示信息"),
            (page!("icon"), "Plus"),
            (page!("separator"), "上方内容"),
            (page!("description-list"), "nsh-components"),
            (page!("kbd"), "Kbd 快捷键提示"),
            (page!("table"), "UIKit"),
            (page!("data-table"), "nsh-longbridge"),
            (page!("tree"), "选中节点：src/lib.rs"),
            (page!("shimmer"), "正在思考与检索上下文…"),
        ] {
            assert!(app.shows(label), "{label}");
        }
    }

    #[test]
    fn card_empty_and_stepper_actions() -> Result<(), String> {
        let mut app = page!("card");
        app.press("立即同步")?;
        app.wait_for("当前状态：已同步")?;

        let mut app = page!("empty");
        app.press("新建笔记")?;
        app.wait_for("已创建 1 次")?;

        let mut app = page!("pagination");
        app.wait_for("当前第 2 / 10 页")?;

        let mut app = page!("selection-bar");
        app.press("选中 +1")?;
        app.wait_for("已选 3 项 · 尚未执行批量动作")?;
        app.press("归档")?;
        app.wait_for("已选 3 项 · 已归档所选项")?;
        Ok(())
    }

    #[test]
    fn link_actions_and_disabled() -> Result<(), String> {
        use nsh_core::platform::Os;
        for os in [Os::Linux, Os::Windows, Os::MacOs] {
            let mut app = page!("link", os, 360., 640.);
            assert!(app.press("禁用链接").is_err());
            app.press("查看文档")?;
            app.press("小号链接")?;
            app.wait_for("已触发 2 次")?;
        }
        Ok(())
    }
}
