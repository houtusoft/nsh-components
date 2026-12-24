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
    fn GalleryHome() -> impl IntoElement {
        gallery::home()
    }

    #[test]
    fn android_home_and_catalog_start_below_the_toolbar() {
        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<GalleryHome>());
        cfg.environment.os = nsh_core::platform::Os::Android;
        cfg.header_heights = (px(56.), px(96.));
        cfg.viewport = nsh_core::Size::new(px(390.), px(840.));
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();
        for label in ["组件示例", "Button"] {
            let selector = format!("text:{label}");
            app.wait_for(&selector).unwrap();
            let id = app.screen().press_target(&selector).unwrap().unwrap();
            let node = app
                .screen()
                .layout_nodes()
                .into_iter()
                .find(|n| n.id == id)
                .unwrap();
            assert!(node.bounds.origin.y >= px(56.), "{label} {:?}", node.bounds);
            app.press(&selector).unwrap();
        }
    }

    #[component]
    fn BasicRows() -> impl IntoElement {
        use super::{ListModel, ListRow, ListSection};
        let mut checked = ListRow::new("daily", "每天");
        checked.checked = true;
        let model = signal(
            ListModel::default().section(
                ListSection::new("group", "设置")
                    .header_menu("排序方式", &["默认顺序", "按名称"], "默认顺序")
                    .row(ListRow::new("name", "名称").input("", false))
                    .row(
                        ListRow::new("alias", "别名")
                            .subtitle("说明")
                            .input("", false)
                            .menu(&["清空"]),
                    )
                    .row(checked)
                    .row(
                        ListRow::new("theme", "主题")
                            .picker(&["跟随系统", "深色"], "跟随系统")
                            .menu(&["复制标题"]),
                    )
                    .row(
                        ListRow::new("actions", "同步操作")
                            .dropdown(&["立即同步"])
                            .value("更多")
                            .menu(&["复制标题"]),
                    ),
            ),
        );
        view()
            .flex_1()
            .child(
                view()
                    .on_press(move || model.update(|m| m.editing = !m.editing))
                    .child(text("切换编辑")),
            )
            .child(native_list_with_options(
                model,
                true,
                NativeListOptions::default().native_controls(false),
                |_, _| {},
            ))
    }

    #[test]
    fn basic_choice_long_press_opens_only_the_target_menu() {
        for (target, expected) in [
            ("排序方式", "按名称"),
            ("跟随系统", "深色"),
            ("更多", "立即同步"),
            ("主题", "复制标题"),
        ] {
            let mut app =
                Headless::start(EngineConfig::new(nsh_testing::windowed_root::<BasicRows>()))
                    .unwrap();
            app.first_render().unwrap();
            app.long_press(&format!("text:{target}")).unwrap();
            app.wait_for(&format!("text:{expected}")).unwrap();
            assert_eq!(app.shows("复制标题"), expected == "复制标题");
            assert_eq!(app.shows("深色"), expected == "深色");
        }
    }

    #[test]
    fn basic_separators_use_consistent_whole_pixels() {
        for ratio in [1., 2., 3.] {
            let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<BasicRows>());
            cfg.environment.pixel_ratio = ratio;
            let mut app = Headless::start(cfg).unwrap();
            app.first_render().unwrap();
            let heights = app
                .screen()
                .layout_nodes()
                .into_iter()
                .map(|n| n.bounds.size)
                .filter(|s| s.width > px(100.) && s.height > px(0.) && s.height <= px(1.))
                .map(|s| s.height.0 * ratio)
                .collect::<Vec<_>>();
            assert_eq!(heights, vec![if ratio == 3. { 2. } else { 1. }; 4]);
        }
    }

    #[component]
    fn FeedbackRows() -> impl IntoElement {
        use super::{ListModel, ListRow, ListSection};
        let model = signal(
            ListModel::default().section(
                ListSection::new("group", "")
                    .row(ListRow::new("sync", "自动同步").switch(false))
                    .row(ListRow::new("action", "普通操作"))
                    .row(ListRow::new("daily", "每天"))
                    .row(ListRow::new("wheel", "频率").wheel(&["每周", "每月"], "每周"))
                    .row(ListRow::new("color", "颜色").color(0x2563eb)),
            ),
        );
        native_list_with_options(model, true, NativeListOptions::default(), move |id, _| {
            if id == "daily" {
                model.update(|m| {
                    let row = m.row_mut(id).unwrap();
                    row.checked = !row.checked;
                });
            }
        })
    }

    #[test]
    fn basic_taps_keep_feedback_after_release_and_check_changes() {
        use std::time::{Duration, SystemTime};
        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<FeedbackRows>());
        cfg.clock = nsh_core::time::Clock::manual(SystemTime::UNIX_EPOCH);
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();
        let daily = "text:每天";
        let row = app.screen().press_target(daily).unwrap().unwrap();
        let checks = |app: &Headless| {
            let y = app.screen().layout(daily).unwrap().unwrap().bounds.origin.y;
            app.screen()
                .layout_nodes()
                .into_iter()
                .filter(|n| n.kind == nsh_core::ViewKind::Canvas && n.bounds.origin.y == y)
                .count()
        };
        assert_eq!(checks(&app), 0);
        // Headless 运行平台动画到结束，用手动时钟核对行反馈的总时长。
        for (target, expected) in [
            ("text:自动同步", 0),
            ("text:普通操作", 0),
            (daily, 1),
            (daily, 0),
        ] {
            let before = app.clock().now();
            app.press(target).unwrap();
            let elapsed = app.clock().now().saturating_duration_since(before);
            assert_eq!(app.screen().press_target(daily).unwrap().unwrap(), row);
            assert_eq!(checks(&app), expected);
            assert!(
                (Duration::from_millis(220)..Duration::from_millis(270)).contains(&elapsed),
                "{target} {elapsed:?}"
            );
        }
    }

    #[test]
    fn mobile_color_rows_default_to_a_confirmable_sheet() {
        use nsh_core::platform::{Idiom, Os};
        for os in [Os::Ios, Os::Android] {
            let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<FeedbackRows>());
            cfg.environment.os = os;
            cfg.environment.idiom = Idiom::Phone;
            cfg.viewport = nsh_core::Size::new(px(390.), px(850.));
            let mut app = Headless::start(cfg).unwrap();
            app.first_render().unwrap();
            app.press("text:颜色").unwrap();
            app.wait_for("text:完成").unwrap();
            app.press("text:取消").unwrap();
            app.wait_for_gone("text:完成", std::time::Duration::from_secs(2))
                .unwrap();
            app.press("text:颜色").unwrap();
            app.wait_for("text:完成").unwrap();
            app.press("text:完成").unwrap();
            app.wait_for_gone("text:完成", std::time::Duration::from_secs(2))
                .unwrap();
        }
    }

    #[test]
    fn basic_picker_rows_keep_feedback_while_opening() {
        use std::time::{Duration, SystemTime};
        for (target, popup) in [
            ("频率", "text:每月"),
            ("每周", "text:每月"),
            ("颜色", "label:饱和度和亮度"),
        ] {
            let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<FeedbackRows>());
            cfg.clock = nsh_core::time::Clock::manual(SystemTime::UNIX_EPOCH);
            let mut app = Headless::start(cfg).unwrap();
            app.first_render().unwrap();
            let before = app.clock().now();
            app.press(&format!("text:{target}")).unwrap();
            let elapsed = app.clock().now().saturating_duration_since(before);
            assert!(
                elapsed >= Duration::from_millis(220),
                "{target} {elapsed:?}"
            );
            app.wait_for(popup).unwrap();
        }
    }

    #[component]
    fn SeparatorRows() -> impl IntoElement {
        use super::{ListModel, ListRow, ListSection};
        let model = signal(
            ListModel::default().section(
                ListSection::new("group", "")
                    .row(ListRow::new("icon", "有图标").symbol("info.circle"))
                    .row(ListRow::new("plain", "无图标"))
                    .row(ListRow::new("last", "末行")),
            ),
        );
        let flush = signal(false);
        view()
            .flex_1()
            .child(view().on_press(move || flush.set(true)).child(text("贴边")))
            .child(super::native_list(model, true, |_, _| {}))
            .child(native_list_with_options(
                model,
                true,
                NativeListOptions::default()
                    .separator_inset_left(move || if flush.get() { px(0.) } else { px(8.) })
                    .separator_inset_right(move || if flush.get() { px(0.) } else { px(24.) }),
                |_, _| {},
            ))
    }

    #[test]
    fn basic_separators_align_with_titles_and_accept_independent_insets() {
        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<SeparatorRows>());
        cfg.viewport = nsh_core::Size::new(px(400.), px(800.));
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();
        let insets = |app: &Headless| {
            let mut lines = app
                .screen()
                .layout_nodes()
                .into_iter()
                .map(|n| n.bounds)
                .filter(|b| {
                    b.size.width > px(100.) && b.size.height > px(0.) && b.size.height <= px(1.)
                })
                .collect::<Vec<_>>();
            lines.sort_by(|a, b| a.origin.y.0.total_cmp(&b.origin.y.0));
            lines
                .into_iter()
                .map(|b| (b.origin.x.0 - 16., 384. - b.origin.x.0 - b.size.width.0))
                .collect::<Vec<_>>()
        };
        assert_eq!(insets(&app), [(56., 16.), (16., 16.), (8., 24.), (8., 24.)]);
        app.press("text:贴边").unwrap();
        assert_eq!(insets(&app), [(56., 16.), (16., 16.), (0., 0.), (0., 0.)]);
    }

    #[test]
    fn basic_centers_content_when_editing_hides_accessories() {
        let mut app =
            Headless::start(EngineConfig::new(nsh_testing::windowed_root::<BasicRows>())).unwrap();
        app.first_render().unwrap();
        let positions = |app: &Headless| {
            let bounds = |s: &str| app.screen().layout(s).unwrap().unwrap().bounds;
            [
                bounds("text:名称"),
                bounds("text:别名"),
                bounds("text:说明"),
                bounds("text:每天"),
            ]
        };
        let before = positions(&app);
        let checked = before[3];
        let check = app
            .screen()
            .layout_nodes()
            .into_iter()
            .find(|n| {
                n.kind == nsh_core::ViewKind::Canvas
                    && n.bounds.origin.y >= checked.origin.y
                    && n.bounds.origin.y < checked.origin.y + checked.size.height
            })
            .expect("普通单选行应有对勾")
            .bounds;
        assert_eq!(check.size, nsh_core::Size::new(px(22.), px(22.)));
        assert_eq!(check.origin.y, checked.origin.y);
        app.press("text:切换编辑").unwrap();
        let after = positions(&app);
        assert_eq!(before.map(|b| b.origin.y), after.map(|b| b.origin.y));
    }

    #[component]
    fn NavigationList() -> impl IntoElement {
        let model = signal(
            super::ListModel::default().section(
                super::ListSection::new("pages", "")
                    .row(super::ListRow::new("a", "第一页").navigation())
                    .row(super::ListRow::new("b", "第二页").navigation()),
            ),
        );
        view()
            .flex_1()
            .child(
                view()
                    .on_press(move || model.update(|m| m.opened = None))
                    .child(text("返回")),
            )
            .child(
                view()
                    .on_press(move || model.update(|m| m.sections[0].rows.reverse()))
                    .child(text("倒序")),
            )
            .child(super::native_list(model, true, move |id, _| {
                if id == "b" {
                    model.update(|m| m.opened = Some(id.into()));
                }
            }))
    }

    #[test]
    fn basic_navigation_tracks_accepted_id_until_return() {
        let cfg = EngineConfig::new(nsh_testing::windowed_root::<NavigationList>());
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();
        let background = |app: &Headless| {
            app.screen()
                .view_style("label:第二页")
                .unwrap()
                .and_then(|style| style.background_color)
        };
        let normal = background(&app);
        app.press("text:第一页").unwrap();
        assert!(!app.screen().selected("label:第一页").unwrap());
        app.press("text:第二页").unwrap();
        assert!(app.screen().selected("label:第二页").unwrap());
        assert_ne!(background(&app), normal);
        app.press("text:倒序").unwrap();
        assert!(app.screen().selected("label:第二页").unwrap());
        assert!(!app.screen().selected("label:第一页").unwrap());
        app.press("text:返回").unwrap();
        assert!(!app.screen().selected("label:第二页").unwrap());
        assert_eq!(background(&app), normal);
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
    fn mobile_basic_mounts_system_menus_only_for_available_rows() {
        for os in [nsh_core::platform::Os::Ios, nsh_core::platform::Os::Android] {
            let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<RefreshList>());
            cfg.environment.os = os;
            let mut app = Headless::start(cfg).unwrap();
            app.first_render().unwrap();
            let menus = |app: &Headless| {
                app.screen()
                    .layout_nodes()
                    .iter()
                    .filter(|node| node.kind == nsh_core::ViewKind::Native)
                    .count()
            };
            // 三个工作区行、强调色与自动同步。禁用行和未指定菜单的选择行不挂载。
            assert_eq!(menus(&app), 5);
            app.press("text:切换编辑").unwrap();
            assert_eq!(menus(&app), 0);
            app.press("text:切换编辑").unwrap();
            assert_eq!(menus(&app), 5);
        }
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
        app.press("text:切换编辑").unwrap();
        app.press("text:结束刷新").unwrap();
        app.wait(std::time::Duration::from_millis(300)).unwrap();
        app.press("text:切换编辑").unwrap();
        pull(&mut app, 500.);
        app.wait_for("text:刷新次数 2").unwrap();
        app.press("text:结束刷新").unwrap();
        app.wait(std::time::Duration::from_millis(300)).unwrap();
        app.press("text:切换编辑").unwrap();
        pull(&mut app, 500.);
        app.wait(std::time::Duration::from_millis(300)).unwrap();
        assert!(app.shows("刷新次数 2"));
        app.press("text:切换编辑").unwrap();
        pull(&mut app, 500.);
        app.wait_for("text:刷新次数 3").unwrap();
    }

    #[test]
    fn form_menu_and_whole_row_controls() {
        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<ListsPage>());
        cfg.environment.os = nsh_core::platform::Os::MacOs;
        cfg.environment.idiom = nsh_core::platform::Idiom::Desktop;
        cfg.viewport = nsh_core::Size::new(px(390.), px(1800.));
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();
        let field = app.screen().id("label:工作区名称").unwrap();
        app.type_text("label:工作区名称", "Hello").unwrap();
        assert_eq!(app.screen().id("label:工作区名称").unwrap(), field);
        assert!(
            app.screen()
                .input_text("label:工作区名称")
                .unwrap()
                .unwrap()
                .contains("Hello")
        );
        assert_eq!(
            app.screen().input_text("label:别名").unwrap(),
            app.screen().input_text("label:工作区名称").unwrap()
        );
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
        let switch = app.screen().id("label:自动同步").unwrap();
        app.press("text:自动同步").unwrap();
        app.wait_for("text:最近动作：自动同步 · 关闭").unwrap();
        assert_eq!(app.screen().id("label:自动同步").unwrap(), switch);
        app.press("text:自动同步").unwrap();
        app.wait_for("text:最近动作：自动同步 · 开启").unwrap();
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
    fn basic_action_highlight_spans_the_independent_trailing_menu() {
        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<ListsPage>());
        cfg.environment.os = nsh_core::platform::Os::MacOs;
        cfg.environment.idiom = nsh_core::platform::Idiom::Desktop;
        cfg.viewport = nsh_core::Size::new(px(390.), px(1500.));
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();
        let screen = app.screen();
        let button = screen.press_target("text:最爱的歌曲").unwrap().unwrap();
        let bounds = screen
            .layout_nodes()
            .into_iter()
            .find(|n| n.id == button)
            .unwrap()
            .bounds;
        let menu = screen.layout("text:⋯").unwrap().unwrap().bounds;
        assert!(bounds.origin.x + bounds.size.width >= menu.origin.x + menu.size.width);
        app.press("text:⋯").unwrap();
        app.wait_for("text:播放全部").unwrap();
        assert!(!app.shows("最近动作：点击最爱的歌曲"));
        app.press("text:播放全部").unwrap();
        app.wait_for("text:最近动作：最爱的歌曲 · 播放全部")
            .unwrap();
        app.press("text:最爱的歌曲").unwrap();
        app.wait_for("text:最近动作：点击最爱的歌曲").unwrap();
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
        app.press("text:添加末行").unwrap();
        app.wait_for("text:新增行").unwrap();
        app.press("text:编辑").unwrap();
        app.press("text:新增行").unwrap();
        app.wait_for("text:已选 1 项").unwrap();
        app.press("text:删除末行").unwrap();
        app.wait_for("text:已选 0 项").unwrap();
        assert!(!app.shows("新增行"));
        app.press("text:完成").unwrap();
        app.press("text:导航").unwrap();
        app.wait_for("text:工作区详情").unwrap();
        app.press("text:返回").unwrap();
        app.press("text:选项").unwrap();
        assert!(!app.shows("浮窗"));
        app.press("text:拒绝导航").unwrap();
        app.press("text:详情").unwrap();
        app.wait_for("text:最近动作：已拒绝导航").unwrap();
        // 颜色行与取色面板联动
        app.press("text:#2563eb").unwrap();
        app.wait_for("label:#ef4444").unwrap();
        app.press("label:#ef4444").unwrap();
        app.wait_for("text:最近动作：强调色 · #ef4444").unwrap();
        app.press_key("escape").unwrap();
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
        let background = |app: &Headless, label: &str| {
            app.screen()
                .view_style(label)
                .unwrap()
                .and_then(|style| style.background_color)
        };
        let nav = "label:导航";
        let member = "label:成员";
        let normal = background(&app, nav);
        let id = app.screen().id(nav).unwrap();
        app.press("text:成员").unwrap();
        app.wait_for("text:已选 1 项").unwrap();
        let selected = background(&app, member);
        assert_ne!(selected, normal);
        assert_eq!(background(&app, nav), normal);
        app.press("text:导航").unwrap();
        app.wait_for("text:已选 2 项").unwrap();
        assert!(app.screen().selected(nav).unwrap());
        assert_eq!(background(&app, nav), selected);
        assert_eq!(background(&app, member), selected);
        app.press("text:全选").unwrap();
        app.wait_for("text:已选 15 项").unwrap();
        assert_eq!(background(&app, "label:详情"), selected);
        app.press("text:导航").unwrap();
        app.wait_for("text:已选 14 项").unwrap();
        assert!(!app.screen().selected(nav).unwrap());
        assert_eq!(background(&app, nav), normal);
        assert_eq!(background(&app, member), selected);
        app.press("text:全选").unwrap();
        app.press("text:取消全选").unwrap();
        app.wait_for("text:已选 0 项").unwrap();
        assert_eq!(app.screen().id(nav).unwrap(), id);
        assert_eq!(background(&app, member), normal);
        app.press("text:成员").unwrap();
        app.wait_for("text:已选 1 项").unwrap();
        app.press("text:完成").unwrap();
        assert_eq!(background(&app, member), normal);
        app.press("text:编辑").unwrap();
        app.wait_for("text:已选 0 项").unwrap();
    }
}

#[test]
fn swatch_and_switch_style_do_not_change_action_semantics() {
    let picker = ListRow::new("theme", "主题")
        .picker(&["蓝", "白"], "白")
        .swatch("蓝", 0xff123456)
        .swatch("白", 0xffffff);
    assert_eq!(picker.swatches["蓝"], 0x123456);
    let toggle = ListRow::new("toggle", "同步").switch(true);
    assert_eq!(toggle.android_switch_style, AndroidSwitchStyle::Capsule);
    let list = ListModel::default().section(
        ListSection::new("s", "设置")
            .row(picker)
            .row(toggle.android_switch_style(AndroidSwitchStyle::Compact)),
    );
    assert!(list.accepts("theme", &ListAction::Choose("蓝".into())));
    assert!(!list.accepts("theme", &ListAction::Choose("红".into())));
    assert_eq!(list.press("toggle"), Some(ListAction::Switch(false)));
}

#[test]
fn trailing_menu_and_dialog_preserve_row_identity() {
    let mut model = ListModel::default().section(
        ListSection::new("group", "分组")
            .header_menu("排序", &["默认"], "默认")
            .header_menu_arrow(false)
            .row(
                ListRow::new("songs", "歌单")
                    .glyph("♥", 0xf43f69)
                    .trailing_menu("⋯", &["播放全部"]),
            )
            .row(
                ListRow::new("color", "主题")
                    .dialog_picker(&["红色", "蓝色"], "蓝色")
                    .dialog_title(false),
            ),
    );
    assert!(ListRow::default().dialog_title);
    let color = model.row_mut("color").unwrap();
    assert!(color.picker_dialog && !color.dialog_title);
    assert_eq!(color.title, "主题");
    assert!(model.sections[0].hide_header_arrow);
    assert_eq!(model.press("songs"), Some(ListAction::Press));
    let action = ListAction::Dropdown("播放全部".into());
    assert!(model.accepts("songs", &action));
    assert!(!model.accepts("songs", &ListAction::Dropdown("删除".into())));
    let choice = ListAction::Choose("红色".into());
    assert!(model.accepts("color", &choice));
    model.editing = true;
    assert!(!model.accepts("songs", &action));
    assert!(!model.accepts("color", &choice));
    assert_eq!(model.press("songs"), Some(ListAction::Select(true)));
}
