use nsh_components::{base, nsh_ui, ui};

#[test]
fn builders_keep_upstream_and_native_types() {
    let _: fn() -> nsh_ui::DialogElement = ui::dialog;
    let _: fn() -> nsh_ui::SheetElement = ui::sheet;
    let _: fn() -> nsh_ui::ToasterElement = ui::toaster;
    let opts = ui::native_dialog()
        .title("处理当前草稿")
        .cancel("cancel", "取消")
        .action("archive", "归档")
        .destructive("delete", "删除");
    assert_eq!(opts.actions.len(), 3);
    assert_eq!(opts.actions[2].role, base::AlertDialogRole::Destructive);
    let _: ui::ToastBuilder = ui::toast("静默保存")
        .haptics(false)
        .kind(ui::ToastKind::Success);
    let native_toast = ui::NativeToastOptions::new("已保存")
        .subtitle("稍后同步")
        .icon_spacing(22)
        .kind(ui::NativeToastKind::Success);
    assert_eq!(native_toast.title, "已保存");
    assert_eq!(native_toast.subtitle, "稍后同步");
    assert_eq!(native_toast.icon_spacing, Some(22));
    assert_eq!(ui::native_toast("默认").icon_spacing, None);
    assert_eq!(native_toast.icon_spacing(100).icon_spacing, Some(64));
}

#[test]
fn native_toast_handle_rejects_late_results_and_closes_only_its_message() {
    use nsh_core::prelude::*;
    use std::time::{Duration, SystemTime};
    #[component]
    fn Notifications() -> impl IntoElement {
        view()
            .child(ui::native_toaster())
            .child(ui::toaster())
            .child(
                view()
                    .on_press(|| {
                        let task = ui::native_toast("等待结果")
                            .kind(ui::NativeToastKind::Loading)
                            .show();
                        let saved = task
                            .replace(
                                ui::native_toast("最新结果")
                                    .subtitle("已写入")
                                    .kind(ui::NativeToastKind::Success)
                                    .haptics(false)
                                    .duration(Duration::from_secs(2)),
                            )
                            .unwrap();
                        task.dismiss();
                        assert!(saved.is_current());
                        assert!(task.replace(ui::native_toast("过期结果")).is_none());
                    })
                    .child("更新"),
            )
            .child(
                view()
                    .on_press(|| {
                        let current = ui::native_toast("等待取消")
                            .kind(ui::NativeToastKind::Loading)
                            .show();
                        ui::dismiss_native_toast();
                        assert!(!current.is_current());
                        let next = ui::native_toast("批量关闭").show();
                        ui::dismiss_all_native_toasts();
                        assert!(!next.is_current());
                        assert!(current.replace(ui::native_toast("已取消的结果")).is_none());
                    })
                    .child("取消"),
            )
    }
    let mut config = nsh_engine::EngineConfig::new(nsh_testing::windowed_root::<Notifications>());
    config.clock = nsh_engine::Clock::manual(SystemTime::now());
    let mut app = nsh_testing::Headless::start(config).unwrap();
    app.first_render().unwrap();
    app.press("text:更新").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(app.screen().id("text:最新结果").is_ok());
    assert!(app.screen().id("text:已写入").is_ok());
    app.run_for(Duration::from_secs(3)).unwrap();
    assert!(app.screen().id("text:最新结果").is_err());
    app.press("text:取消").unwrap();
    app.run_for(Duration::from_secs(1)).unwrap();
    assert!(app.screen().id("text:等待取消").is_err());
}

#[test]
fn android_sheet_stretch_follows_panel_background() {
    use nsh_core::{MountItem, platform::Os, prelude::*};
    use std::sync::{Arc, Mutex};

    #[component]
    fn Panel() -> impl IntoElement {
        let dark = signal(false);
        let custom = signal(false);
        ui::native_sheet()
            .open(true)
            .detents(vec![SheetDetent::Medium, SheetDetent::Large])
            .panel_background(move || {
                Some(rgb(if dark.get() { 0x112233 } else { 0xeeeeff }).into())
            })
            .stretch_background(move || custom.get().then(|| rgb(0xaa3366).into()))
            .child(
                view()
                    .on_press(move || custom.set(!custom.get_untracked()))
                    .child("独立底色"),
            )
            .child(
                view()
                    .on_press(move || dark.set(true))
                    .child(text("切换底色")),
            )
    }

    let mut cfg = nsh_engine::EngineConfig::new(nsh_testing::windowed_root::<Panel>());
    cfg.environment.os = Os::Android;
    let mut app = nsh_testing::Headless::start(cfg).unwrap();
    let colors = Arc::new(Mutex::new(Vec::new()));
    let observed = colors.clone();
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let MountItem::ViewStyle { style, .. } = item
                && matches!(style.background_color.0, 0xeeeeffff | 0x112233ff)
            {
                let fill = style.effects.as_ref().unwrap().box_shadows[0];
                assert!(fill.color == style.background_color || fill.color.0 == 0xaa3366ff);
                assert_eq!(fill.blur, px(0.));
                assert!(fill.offset_y >= px(41.9));
                observed.lock().unwrap().push(fill.color.0);
            }
        }
    });
    app.first_render().unwrap();
    app.press("text:切换底色").unwrap();
    assert_eq!(colors.lock().unwrap().last(), Some(&0x112233ff));
    app.press("text:独立底色").unwrap();
    assert_eq!(colors.lock().unwrap().last(), Some(&0xaa3366ff));
    app.press("text:独立底色").unwrap();
    let colors = colors.lock().unwrap();
    assert_eq!(colors.first(), Some(&0xeeeeffff));
    assert_eq!(colors.last(), Some(&0x112233ff));
}

#[test]
fn native_sheet_hosts_the_single_toast_stack_until_closed() {
    use nsh_core::{
        platform::{Idiom, Os},
        prelude::*,
    };
    use std::time::Duration;

    #[component]
    fn ToastSheet() -> impl IntoElement {
        let open = signal(true);
        view()
            .flex_1()
            .child(
                ui::native_sheet()
                    .open(open)
                    .accessibility_label("通知面板")
                    .on_open_change(move |next: &bool| open.set(*next))
                    .child(
                        view()
                            .on_press(|| {
                                ui::toast("操作完成").show();
                            })
                            .child("显示提示"),
                    )
                    .child(view().on_press(move || open.set(false)).child("收起面板")),
            )
            .child(ui::toaster())
    }

    for os in [Os::Android, Os::Ios] {
        let mut cfg = nsh_engine::EngineConfig::new(nsh_testing::windowed_root::<ToastSheet>());
        cfg.clock = nsh_engine::Clock::manual(std::time::SystemTime::now());
        cfg.environment.os = os;
        cfg.environment.idiom = Idiom::Phone;
        let mut app = nsh_testing::Headless::start(cfg).unwrap();
        app.first_render().unwrap();
        let settle = Duration::from_millis(600);
        app.run_for(settle).unwrap();
        app.press("text:显示提示").unwrap();
        app.run_for(settle).unwrap();
        let screen = app.screen();
        assert_eq!(
            screen
                .texts()
                .iter()
                .filter(|t| t.trim() == "操作完成")
                .count(),
            1
        );
        let modal = screen.id("role:dialog[通知面板]").unwrap();
        let mut at = screen.id("role:alert[操作完成]").unwrap();
        let nodes = screen.layout_nodes();
        while at != modal {
            let node = nodes.iter().find(|n| n.id == at).expect("提示应挂在面板内");
            assert_ne!(node.parent, at, "{os:?}");
            at = node.parent;
        }
        app.press("text:收起面板").unwrap();
        app.run_for(settle).unwrap();
        assert!(app.screen().id("text:显示提示").is_err(), "{os:?}");
        assert!(
            app.screen().id("role:alert[操作完成]").is_ok(),
            "{os:?} {:?}",
            app.screen().texts()
        );
    }
}

#[cfg(feature = "gallery")]
mod gallery_tests {
    use nsh_components::{gallery, ui};
    use nsh_core::{
        Size,
        platform::{Idiom, Os},
        prelude::*,
    };
    use nsh_engine::EngineConfig;
    use nsh_testing::Headless;

    fn mount<C: nsh_core::element::Component>() -> Headless
    where
        C::Props: Default,
    {
        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<C>());
        cfg.environment.os = Os::MacOs;
        cfg.environment.idiom = Idiom::Desktop;
        cfg.viewport = Size::new(px(800.), px(1200.));
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();
        app
    }

    #[component]
    fn Edit() -> impl IntoElement {
        gallery::page("dialog")
    }

    #[component]
    fn Confirm() -> impl IntoElement {
        gallery::page("alert-dialog")
    }

    #[component]
    fn ToastPage() -> impl IntoElement {
        view()
            .flex_1()
            .child(gallery::page("toaster"))
            .child(ui::toaster())
    }

    #[component]
    fn Sheets() -> impl IntoElement {
        gallery::page("sheet")
    }

    #[component]
    fn NativeSheets() -> impl IntoElement {
        gallery::page("native-sheet")
    }

    #[component]
    fn NativePage() -> impl IntoElement {
        gallery::page("native-dialog")
    }

    #[test]
    fn cancel_then_save() {
        let mut app = mount::<Edit>();
        app.press("编辑名称").unwrap();
        app.press("取消").unwrap();
        app.wait_for("已保存名称：尚未保存").unwrap();
        app.press("编辑名称").unwrap();
        app.press("保存").unwrap();
        app.wait_for("已保存名称：组件实验室").unwrap();
    }

    #[test]
    fn delete() {
        let mut app = mount::<Confirm>();
        app.press("打开 AlertDialog").unwrap();
        app.press("删除").unwrap();
        app.wait_for("最近结果：确认删除").unwrap();
    }

    #[test]
    fn toast_layer_and_async_examples() {
        let mut app = mount::<ToastPage>();
        app.press("成功提示").unwrap();
        app.wait_for("已保存到工作区").unwrap();
        app.press("加载后完成").unwrap();
        app.wait_for("索引已刷新").unwrap();
        app.press("关闭全部").unwrap();
        app.wait_for_gone("索引已刷新", std::time::Duration::from_secs(2))
            .unwrap();
        app.press("异步保存").unwrap();
        app.wait_for("工作区配置保存成功").unwrap();
        app.press("持续加载").unwrap();
        app.wait_for_gone("工作区配置保存成功", std::time::Duration::from_secs(2))
            .unwrap();
        app.press("关闭全部").unwrap();
        app.press("附带操作按钮").unwrap();
        app.wait_for("已归档 3 项内容").unwrap();
    }

    #[test]
    fn sheet_and_native_sheet() {
        let mut app = mount::<Sheets>();
        app.press("底部 Sheet").unwrap();
        app.wait_for("筛选条件").unwrap();
        app.press("完成").unwrap();
        app.wait_for_gone("筛选条件", std::time::Duration::from_secs(2))
            .unwrap();

        // 桌面端 / Android（无原生 Sheet）：NativeSheet 自动回退为通用 Sheet
        for (os, idiom) in [(Os::MacOs, Idiom::Desktop), (Os::Android, Idiom::Phone)] {
            let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<NativeSheets>());
            cfg.environment.os = os;
            cfg.environment.idiom = idiom;
            cfg.viewport = Size::new(px(520.), px(1200.));
            let mut app = Headless::start(cfg).unwrap();
            app.first_render().unwrap();
            app.wait_for("多档调节").unwrap();
            app.press("打开多档 Sheet").unwrap();
            app.wait_for("当前高度 40%").unwrap();
            app.press("关闭").unwrap();
            app.wait_for_gone("当前高度 40%", std::time::Duration::from_secs(2))
                .unwrap();
        }

        // iOS：NativeSheet 走系统原生 PageSheet 模态通道
        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<NativeSheets>());
        cfg.environment.os = Os::Ios;
        cfg.environment.idiom = Idiom::Phone;
        cfg.viewport = Size::new(px(420.), px(1200.));
        let mut ios = Headless::start(cfg).unwrap();
        ios.first_render().unwrap();
        ios.wait_for("多档调节").unwrap();
        ios.press("打开多档 Sheet").unwrap();
        ios.wait_for("当前高度 40%").unwrap();
        ios.press("关闭").unwrap();
        ios.wait_for_gone("当前高度 40%", std::time::Duration::from_secs(2))
            .unwrap();
    }

    #[test]
    fn dialog_origin_defaults_to_center_and_accepts_scope_override() {
        use nsh_components::{nsh_ui::components::dialog::DIALOG_FROM_PRESS, theme};
        #[component]
        fn DialogOrigin() -> impl IntoElement {
            let base = theme::longbridge_theme();
            let custom =
                theme::provide_theme_scope(theme::ScopeTokens::new().set("dialog-from-press", 1.0));
            text(move || {
                format!(
                    "默认 {} 局部 {}",
                    base.number(DIALOG_FROM_PRESS),
                    custom.number(DIALOG_FROM_PRESS)
                )
            })
        }
        let root = nsh_testing::windowed_root::<DialogOrigin>().tokens(theme::default_tokens());
        let mut app = Headless::start(EngineConfig::new(root)).unwrap();
        app.first_render().unwrap();
        assert!(app.screen().shows("默认 0 局部 1"));
    }

    #[test]
    fn android_sheet_percentage_and_nested_back() {
        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<NativeSheets>());
        cfg.environment.os = Os::Android;
        cfg.environment.idiom = Idiom::Phone;
        cfg.viewport = Size::new(px(520.), px(1200.));
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();
        app.press("65%").unwrap();
        app.press("打开百分比 Sheet").unwrap();
        app.wait_for("当前高度 65%").unwrap();
        app.press("调节面板高度").unwrap();
        app.wait_for("当前高度 90%").unwrap();
        app.back().unwrap();
        let timeout = std::time::Duration::from_secs(2);
        app.wait_for_gone("当前高度 90%", timeout).unwrap();
        app.press("打开嵌套 Sheet").unwrap();
        app.press("打开第二层").unwrap();
        app.wait_for("第二层 FormSheet").unwrap();
        app.back().unwrap();
        app.wait_for_gone("第二层 FormSheet", timeout).unwrap();
        app.wait_for("第一层 Sheet").unwrap();
        app.back().unwrap();
        app.wait_for_gone("第一层 Sheet", timeout).unwrap();
    }

    #[test]
    fn android_sheet_back_pops_before_closing() {
        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<NativeSheets>());
        cfg.environment.os = Os::Android;
        cfg.environment.idiom = Idiom::Phone;
        cfg.viewport = Size::new(px(520.), px(1200.));
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();
        app.press("打开 Stack Sheet").unwrap();
        app.wait_for("进入二级详情页").unwrap();
        assert!(!app.screen().shows("关闭"));
        app.press("进入二级详情页").unwrap();
        app.wait_for("Sheet 内二级页").unwrap();
        app.back().unwrap();
        app.wait_for("进入二级详情页").unwrap();
        app.back().unwrap();
        app.wait_for_gone("进入二级详情页", std::time::Duration::from_secs(2))
            .unwrap();
    }

    #[test]
    fn native_dismiss_then_reopen() {
        let mut app = mount::<NativePage>();
        app.answer_dialogs_myself();
        app.press("打开原生弹窗").unwrap();
        assert!(app.screen().dialogs()[0].cancelable);
        app.answer_dialog(nsh_testing::DialogAnswer::Dismiss)
            .unwrap();
        app.wait_for("最近结果：取消").unwrap();
        app.press("普通确认").unwrap();
        app.answer_dialog(nsh_testing::DialogAnswer::Press("保存".into()))
            .unwrap();
        app.wait_for("最近结果：保存").unwrap();
    }

    #[test]
    fn native_request() {
        let mut app = mount::<NativePage>();
        app.answer_dialogs_myself();
        app.press("打开原生弹窗").unwrap();
        assert_eq!(app.screen().dialogs().len(), 1);
        app.answer_dialog(nsh_testing::DialogAnswer::Press("归档".into()))
            .unwrap();
        app.wait_for("最近结果：归档").unwrap();
    }
}

#[test]
fn toast_icons_follow_semantic_tokens_on_in_place_updates() {
    use nsh_components::theme;
    use nsh_core::{
        MountItem,
        canvas::{CanvasOp, Paint},
        prelude::*,
    };
    use std::sync::{Arc, Mutex};

    #[component]
    fn Kinds() -> impl IntoElement {
        let primary = signal("#7146cb");
        theme::provide_theme_scope(move || {
            theme::ScopeTokens::new()
                .set("primary", primary.get())
                .set("info", "#2355dd")
                .set("success", "#127744")
                .set("warning", "#bb6611")
                .set("destructive", "#dd2233")
        });
        let mut page = view().child(
            view()
                .on_press(move || primary.set("#086ea8"))
                .child("换色"),
        );
        for (name, kind) in [
            ("加载", ui::ToastKind::Loading),
            ("信息", ui::ToastKind::Info),
            ("成功", ui::ToastKind::Success),
            ("警告", ui::ToastKind::Warning),
            ("错误", ui::ToastKind::Error),
        ] {
            page = page.child(
                view()
                    .on_press(move || {
                        ui::toast("消息").id("message").kind(kind).show();
                    })
                    .child(name),
            );
        }
        page.child(ui::toaster())
    }
    let mut config = nsh_engine::EngineConfig::new(nsh_testing::windowed_root::<Kinds>());
    config.clock = nsh_engine::Clock::manual(std::time::SystemTime::now());
    let mut app = nsh_testing::Headless::start(config).unwrap();
    let colors = Arc::new(Mutex::new(Vec::new()));
    let observed = colors.clone();
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let MountItem::Canvas { drawing, .. } = item {
                for op in &drawing.ops {
                    if let CanvasOp::StrokeStyle(Paint::Color(color)) = op {
                        observed.lock().unwrap().push(color.0);
                    }
                }
            }
        }
    });
    app.first_render().unwrap();
    for (name, color) in [
        ("加载", 0x7146cbff),
        ("换色", 0x086ea8ff),
        ("信息", 0x2355ddff),
        ("成功", 0x127744ff),
        ("警告", 0xbb6611ff),
        ("错误", 0xdd2233ff),
    ] {
        colors.lock().unwrap().clear();
        app.press(&format!("text:{name}")).unwrap();
        app.run_for(std::time::Duration::from_millis(250)).unwrap();
        let seen = colors.lock().unwrap();
        assert!(
            seen.contains(&color),
            "{name} {seen:x?} {:?}",
            app.screen().texts()
        );
    }
}
