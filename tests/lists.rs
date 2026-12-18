use nsh_components::ui::*;

fn workspace() -> ListModel {
    ListModel::default()
        .menu(&["复制标题", "共享", "删除"])
        .section(
            ListSection::new("workspace", "工作区")
                .menu(&["工作区菜单"])
                .row(
                    ListRow::new("nav", "导航")
                        .navigation()
                        .menu(&["导航专属菜单"]),
                )
                .row(ListRow::new("members", "成员"))
                .row(ListRow::new("skip", "编辑时不可选择").selectable(false))
                .row(ListRow::new("off", "始终禁用").disabled(true)),
        )
        .section(
            ListSection::new("sync", "同步")
                .row(ListRow::new("accent", "强调色").color(0x2563eb))
                .row(ListRow::new("auto", "自动同步").switch(true))
                .row(
                    ListRow::new("theme", "主题模式")
                        .picker(&["浅色", "深色", "跟随系统"], "跟随系统"),
                ),
        )
}

#[test]
fn list_actions_follow_identity() {
    let mut m = workspace();
    assert_eq!(m.press("nav"), Some(ListAction::Open));
    assert_eq!(m.press("members"), Some(ListAction::Press));
    assert_eq!(m.press("off"), None);
    assert_eq!(m.press("auto"), Some(ListAction::Switch(false)));
    assert!(m.accepts("theme", &ListAction::Choose("深色".into())));
    assert!(!m.accepts("theme", &ListAction::Choose("未知".into())));
    assert!(m.accepts("accent", &ListAction::Color(0xef4444)));
    assert!(!m.accepts("members", &ListAction::Color(0xef4444)));
    m.editing = true;
    m.selected.insert("nav".into());
    m.sections[0].rows.reverse();
    assert_eq!(m.press("nav"), Some(ListAction::Select(false)));
    assert_eq!(m.press("members"), Some(ListAction::Select(true)));
    assert!(!m.accepts("accent", &ListAction::Color(0xef4444)));
    for id in ["skip", "off", "missing"] {
        assert_eq!(m.press(id), None);
    }
    m.sections[0].rows.pop();
    assert_eq!(m.press("nav"), None);
    m.disabled = true;
    assert_eq!(m.press("members"), None);
    assert!(!m.accepts("accent", &ListAction::Color(0xef4444)));
}

#[test]
fn menu_overrides_and_stale_events() {
    let mut m = workspace();
    let menu = |s: &str| ListAction::Menu(s.into());
    assert!(m.accepts("nav", &menu("导航专属菜单")));
    assert!(!m.accepts("nav", &menu("工作区菜单")));
    assert!(m.accepts("members", &menu("工作区菜单")));
    assert!(m.accepts("auto", &menu("复制标题")));
    assert!(!m.accepts("off", &menu("工作区菜单")));
    m.editing = true;
    assert!(!m.accepts("auto", &ListAction::Switch(false)));
    assert!(!m.accepts("nav", &ListAction::Open));
}

#[cfg(feature = "gallery")]
mod gallery_test {
    use nsh_components::{core::prelude::*, gallery};
    use nsh_engine::EngineConfig;
    use nsh_testing::Headless;

    #[component]
    fn ListsPage() -> impl IntoElement {
        gallery::page("native-list")
    }

    #[test]
    fn push_return_reject_edit_and_color_row() {
        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<ListsPage>());
        cfg.viewport = nsh_core::Size::new(px(420.), px(1600.));
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();
        app.press("text:导航").unwrap();
        app.wait_for("text:返回列表").unwrap();
        app.press("text:返回列表").unwrap();
        app.press("text:拒绝导航").unwrap();
        app.press("text:详情").unwrap();
        app.wait_for("text:最近动作：已拒绝导航").unwrap();
        // ColorPicker row integration
        app.press("text:#2563eb").unwrap();
        app.wait_for("label:#ef4444").unwrap();
        app.press("label:#ef4444").unwrap();
        app.wait_for("text:最近动作：强调色 · #ef4444").unwrap();
        app.press_key("escape").unwrap();
        // Edit mode multi-selection
        app.press("text:编辑模式 (0)").unwrap();
        app.press("text:成员").unwrap();
        app.wait_for("text:编辑模式 (1)").unwrap();
    }
}
