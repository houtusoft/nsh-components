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
fn editing_selection_survives_section_reordering_and_skips_unavailable_rows() {
    let mut m = workspace();
    m.editing = true;
    for id in ["members", "skip", "off", "accent", "auto"] {
        if m.accepts(id, &ListAction::Select(true)) {
            m.selected.insert(id.into());
        }
    }
    assert_eq!(
        m.selected,
        ["members", "accent", "auto"].map(String::from).into()
    );

    m.sections.reverse();
    m.sections[0].rows.reverse();
    for id in ["auto", "accent", "members"] {
        assert!(!m.accepts(id, &ListAction::Select(true)));
        assert!(m.accepts(id, &ListAction::Select(false)));
        m.selected.remove(id);
    }
    assert!(m.selected.is_empty());
    m.editing = false;
    assert!(!m.accepts("auto", &ListAction::Select(true)));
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

#[test]
fn header_menu_uses_section_identity_and_current_options() {
    let mut m = workspace();
    m.sections
        .push(ListSection::new("nav", "与行同名").header_menu("排序", &["默认", "倒序"], "默认"));
    let sort = ListAction::HeaderMenu("倒序".into());
    assert!(m.accepts("nav", &sort));
    assert!(!m.accepts("workspace", &sort));
    assert!(!m.accepts("nav", &ListAction::Menu("倒序".into())));
    assert!(!m.accepts("nav", &ListAction::HeaderMenu("未知".into())));
    m.editing = true;
    assert!(!m.accepts("nav", &sort));
    m.editing = false;
    assert!(m.accepts("nav", &sort));
    m.disabled = true;
    assert!(!m.accepts("nav", &sort));
    m.disabled = false;
    m.sections.pop();
    assert!(!m.accepts("nav", &sort));
}

#[test]
fn embedded_controls_only_use_explicit_row_menus() {
    let mut m = workspace().section(
        ListSection::new("form", "表单")
            .menu(&["分组菜单"])
            .row(ListRow::new("name", "名称").input("", false))
            .row(ListRow::new("note", "备注").input("", true)),
    );
    for (id, inherited) in [
        ("theme", "复制标题"),
        ("name", "分组菜单"),
        ("note", "分组菜单"),
    ] {
        assert!(!m.accepts(id, &ListAction::Menu(inherited.into())));
        m.row_mut(id).unwrap().menu = Some(vec!["重置".into()]);
        assert!(m.accepts(id, &ListAction::Menu("重置".into())));
    }
}

#[test]
fn row_controls_validate_current_options_and_haptics() {
    let mut m = workspace().section(
        ListSection::new("actions", "操作")
            .row(ListRow::new("sync", "同步操作").dropdown(&["立即同步"]))
            .row(ListRow::new("interval", "同步频率").wheel(&["每天", "每周"], "每天"))
            .row(
                ListRow::new("silent", "静音")
                    .switch(false)
                    .switch_haptics(false),
            ),
    );
    assert!(ListRow::default().switch_haptics);
    assert!(m.row_mut("auto").unwrap().switch_haptics);
    assert!(!m.row_mut("silent").unwrap().switch_haptics);
    let run = ListAction::Dropdown("立即同步".into());
    let choose = ListAction::Choose("每周".into());
    assert!(m.accepts("sync", &run));
    assert!(m.accepts("interval", &choose));
    assert!(!m.accepts("sync", &ListAction::Choose("立即同步".into())));
    assert!(!m.accepts("interval", &ListAction::Dropdown("每周".into())));
    assert!(!m.accepts("sync", &ListAction::Menu("复制标题".into())));
    assert!(!m.accepts("interval", &ListAction::Menu("复制标题".into())));
    m.editing = true;
    assert!(!m.accepts("sync", &run));
    assert!(!m.accepts("interval", &choose));
    m.editing = false;
    m.row_mut("sync").unwrap().disabled = true;
    m.row_mut("interval").unwrap().kind = ListKind::Wheel(vec!["每天".into()]);
    assert!(!m.accepts("sync", &run));
    assert!(!m.accepts("interval", &choose));
}

#[cfg(feature = "gallery")]
mod gallery_test {
    use super::{NativeListOptions, native_list_with_options, workspace};
    use nsh_components::{core::prelude::*, gallery};
    use nsh_engine::EngineConfig;
    use nsh_testing::Headless;

    #[component]
    fn ListsPage() -> impl IntoElement {
        gallery::page("native-list")
    }

    #[component]
    fn RefreshList() -> impl IntoElement {
        let count = signal(0u32);
        let release = signal(false);
        let model = signal(workspace());
        let options = NativeListOptions::default()
            .delays_content_touches(false)
            .on_refresh(move || async move {
                count.update(|n| *n += 1);
                while !release.get_untracked() {
                    timer(std::time::Duration::from_millis(16)).await;
                }
                release.set(false);
            });
        view()
            .flex_1()
            .child(
                view()
                    .on_press(move |_: &()| release.set(true))
                    .child(text("结束刷新")),
            )
            .child(text(move || format!("刷新次数 {}", count.get())))
            .child(
                view()
                    .on_press(move |_: &()| model.update(|m| m.editing = !m.editing))
                    .child(text("切换编辑")),
            )
            .child(native_list_with_options(model, true, options, |_, _| {}))
    }

    #[test]
    fn pull_refreshes_once_per_task() {
        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<RefreshList>());
        cfg.viewport = nsh_core::Size::new(px(390.), px(360.));
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();
        let pull = |app: &mut Headless, dy| {
            app.drag(
                "text:成员",
                point(px(0.), px(dy)),
                nsh_testing::DragOptions::default(),
            )
            .unwrap();
        };
        pull(&mut app, 30.);
        assert!(app.shows("刷新次数 0"));
        pull(&mut app, 500.);
        app.wait_for("text:刷新次数 1").unwrap();
        pull(&mut app, 500.);
        assert!(app.shows("刷新次数 1"));
        app.press("text:结束刷新").unwrap();
        app.wait(std::time::Duration::from_millis(300)).unwrap();
        app.press("text:切换编辑").unwrap();
        pull(&mut app, 500.);
        app.wait(std::time::Duration::from_millis(300)).unwrap();
        assert!(app.shows("刷新次数 1"));
        app.press("text:切换编辑").unwrap();
        pull(&mut app, 500.);
        app.wait_for("text:刷新次数 2").unwrap();
    }

    #[test]
    fn form_menu_and_whole_row_controls() {
        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<ListsPage>());
        cfg.environment.os = nsh_core::platform::Os::MacOs;
        cfg.environment.idiom = nsh_core::platform::Idiom::Desktop;
        cfg.viewport = nsh_core::Size::new(px(390.), px(1800.));
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();
        app.right_click("text:工作区名称").unwrap();
        assert!(!app.screen().texts().contains(&"恢复默认名称"));
        assert!(!app.screen().texts().contains(&"复制标题"));
        app.right_click("text:别名").unwrap();
        app.press("text:清空名称").unwrap();
        app.wait_for("text:最近动作：别名 · 清空名称").unwrap();
        app.right_click("text:别名").unwrap();
        app.press("text:恢复默认名称").unwrap();
        app.wait_for("text:最近动作：别名 · 恢复默认名称").unwrap();
        for title in [
            "主题模式",
            "同步操作",
            "同步频率",
            "工作区备注",
            "仅一个 Item",
        ] {
            app.right_click(&format!("text:{title}")).unwrap();
            app.press("text:复制标题").unwrap();
            app.wait_for_gone("text:复制标题", std::time::Duration::from_secs(1))
                .unwrap();
            app.wait_for(&format!("text:最近动作：{title} · 复制标题"))
                .unwrap();
        }
        app.press("text:自动同步").unwrap();
        app.wait_for("text:最近动作：自动同步 · 关闭").unwrap();
        app.press("text:主题模式").unwrap();
        app.press("text:深色").unwrap();
        app.wait_for("text:最近动作：深色").unwrap();
        app.press("text:同步频率").unwrap();
        app.press("text:每小时").unwrap();
        app.wait_for("text:最近动作：每小时").unwrap();
        app.press("text:同步操作").unwrap();
        app.press("text:立即同步").unwrap();
        app.wait_for("text:最近动作：同步操作 · 立即同步").unwrap();
        assert!(app.screen().texts().contains(&"更多"));
    }

    #[test]
    fn section_sort_reorders_navigation_rows() {
        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<ListsPage>());
        cfg.environment.os = nsh_core::platform::Os::MacOs;
        cfg.environment.idiom = nsh_core::platform::Idiom::Desktop;
        cfg.viewport = nsh_core::Size::new(px(390.), px(900.));
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();
        app.press("text:排序方式").unwrap();
        app.press("text:成员优先").unwrap();
        let texts = app.screen().texts();
        let position = |label| texts.iter().position(|&t| t == label).unwrap();
        assert!(position("成员") < position("导航"));
        app.press("text:成员").unwrap();
        app.wait_for("text:工作区成员").unwrap();
    }

    #[test]
    fn push_return_reject_edit_and_color_row() {
        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<ListsPage>());
        cfg.environment.os = nsh_core::platform::Os::MacOs;
        cfg.environment.idiom = nsh_core::platform::Idiom::Desktop;
        cfg.viewport = nsh_core::Size::new(px(420.), px(1600.));
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();
        app.press("text:导航").unwrap();
        app.wait_for("text:工作区详情").unwrap();
        app.press("text:返回").unwrap();
        app.press("text:选项").unwrap();
        app.press("text:拒绝导航").unwrap();
        app.press("text:详情").unwrap();
        app.wait_for("text:最近动作：已拒绝导航").unwrap();
        // 颜色行与取色面板联动
        app.press("text:#2563eb").unwrap();
        app.wait_for("label:#ef4444").unwrap();
        app.press("label:#ef4444").unwrap();
        app.wait_for("text:最近动作：强调色 · #ef4444").unwrap();
        app.press_key("escape").unwrap();
        app.press("text:选项").unwrap();
        app.press("text:取色方式").unwrap();
        app.press("text:Sheet").unwrap();
        app.press("text:#ef4444").unwrap();
        app.wait_for("text:完成").unwrap();
        app.press("label:#22c55e").unwrap();
        app.wait_for("text:最近动作：强调色 · #ef4444").unwrap();
        app.press("text:取消").unwrap();
        app.press("text:#ef4444").unwrap();
        app.press("label:#22c55e").unwrap();
        app.press("text:完成").unwrap();
        app.wait_for("text:最近动作：强调色 · #22c55e").unwrap();
        // 编辑多选与取消选择
        app.press("text:编辑").unwrap();
        app.press("text:成员").unwrap();
        app.wait_for("text:已选 1 项").unwrap();
        app.press("text:导航").unwrap();
        app.wait_for("text:已选 2 项").unwrap();
        app.press("text:全选").unwrap();
        app.wait_for("text:已选 14 项").unwrap();
        app.press("text:导航").unwrap();
        app.wait_for("text:已选 13 项").unwrap();
        app.press("text:全选").unwrap();
        app.press("text:取消全选").unwrap();
        app.wait_for("text:已选 0 项").unwrap();
        app.press("text:成员").unwrap();
        app.wait_for("text:已选 1 项").unwrap();
        app.press("text:完成").unwrap();
        app.press("text:编辑").unwrap();
        app.wait_for("text:已选 0 项").unwrap();
    }
}
