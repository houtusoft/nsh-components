use nsh_components::{
    core::{MountItem, Size, platform::Os, prelude::*},
    ui,
};
use nsh_engine::EngineConfig;
use nsh_testing::Headless;
use std::sync::{Arc, Mutex};

fn start<C: Component<Props = ()>>(os: Os) -> Headless {
    let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<C>());
    cfg.environment.os = os;
    cfg.viewport = Size::new(px(390.), px(844.));
    let mut app = Headless::start(cfg).unwrap();
    app.first_render().unwrap();
    app
}

#[component]
fn Segments() -> impl IntoElement {
    ui::tabs().default_value("a").haptics(false).child(
        ui::tabs_list()
            .size(ui::Size::Sm)
            .child(ui::tabs_trigger().value("a").child("甲"))
            .child(ui::tabs_trigger().disabled(true).value("b").child("乙"))
            .child(ui::tabs_trigger().value("c").child("丙")),
    )
}

#[test]
fn both_directions_move_the_same_indicator_without_remounting() {
    for os in [Os::Android, Os::Ios] {
        let mut app = start::<Segments>(os);
        let moved = Arc::new(Mutex::new(Vec::new()));
        let frames = moved.clone();
        app.observe(move |_, batch| {
            for item in &batch.items {
                match item {
                    MountItem::Create { .. }
                    | MountItem::Delete { .. }
                    | MountItem::Remove { .. } => panic!("切换标签时不应重建或移除节点"),
                    MountItem::Frame { id, frame } => {
                        assert!(frame.size.width.0 > 0. && frame.size.height.0 > 0.);
                        frames.lock().unwrap().push((*id, frame.origin.x.0));
                    }
                    _ => {}
                }
            }
        });
        for name in ["丙", "甲", "丙", "甲"] {
            app.press(&format!("text:{name}")).unwrap();
            assert!(
                app.screen()
                    .accessibility_state(&format!("role:tab[{name}]"))
                    .unwrap()
                    .selected
            );
        }
        let moves = moved.lock().unwrap();
        assert_eq!(moves.len(), 4, "{moves:?}");
        assert!(moves.iter().all(|(id, _)| *id == moves[0].0));
        assert!(moves[0].1 > moves[1].1);
        assert_eq!(moves[..2], moves[2..]);
    }
}

#[test]
fn keyboard_skips_disabled_tabs() {
    let mut app = start::<Segments>(Os::MacOs);
    app.press_key("tab").unwrap();
    for (key, label) in [
        ("right", "丙"),
        ("home", "甲"),
        ("end", "丙"),
        ("left", "甲"),
    ] {
        app.press_key(key).unwrap();
        assert!(
            app.screen()
                .accessibility_state(&format!("role:tab[{label}]"))
                .unwrap()
                .selected
        );
    }
}

#[component]
fn Controlled() -> impl IntoElement {
    let requests = signal(0);
    ui::tabs()
        .value("a")
        .on_change(move |_: &SharedString| requests.set(requests.get_untracked() + 1))
        .child(
            ui::tabs_list()
                .variant(ui::TabsVariant::Line)
                .child(ui::tabs_trigger().value("a").child("保留"))
                .child(ui::tabs_trigger().value("b").child("请求")),
        )
        .child(
            ui::tabs_content()
                .value("a")
                .child(text(move || format!("次数 {}", requests.get()))),
        )
        .child(ui::tabs_content().value("b").child("已切换"))
}

#[test]
fn controlled_tabs_wait_for_value_and_ignore_repeat_presses() {
    let mut app = start::<Controlled>(Os::Ios);
    app.press("text:保留").unwrap();
    assert!(app.screen().shows("次数 0"));
    app.press("text:请求").unwrap();
    app.wait_for("次数 1").unwrap();
    assert!(
        app.screen()
            .accessibility_state("role:tab[保留]")
            .unwrap()
            .selected
    );
    assert!(!app.screen().shows("已切换"));
}

#[component]
fn ThemedLine() -> impl IntoElement {
    use nsh_components::theme;
    view()
        .child(
            ui::tabs().default_value("a").child(
                ui::tabs_list()
                    .variant(ui::TabsVariant::Line)
                    .child(ui::tabs_trigger().value("a").child("甲"))
                    .child(ui::tabs_trigger().value("b").child("乙")),
            ),
        )
        .children(
            [("粉色", 0xdb2777), ("蓝色", 0x2563eb)].map(|(label, seed)| {
                view()
                    .on_press(move || {
                        theme::set_tokens(theme::from_seed(seed).over(&theme::default_tokens()));
                    })
                    .child(label)
            }),
        )
}

#[test]
fn line_indicator_tracks_primary_without_remounting() {
    let mut app = start::<ThemedLine>(Os::Ios);
    let updates = Arc::new(Mutex::new(Vec::new()));
    let colors = updates.clone();
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let MountItem::ViewStyle { id, style } = item
                && style.background_color.0 != 0
            {
                colors.lock().unwrap().push((*id, style.background_color.0));
            }
        }
    });
    app.press("text:粉色").unwrap();
    app.press("text:乙").unwrap();
    app.press("text:蓝色").unwrap();
    let updates = updates.lock().unwrap();
    assert_eq!(updates.len(), 2, "{updates:?}");
    assert_eq!(updates[0].0, updates[1].0);
    assert_eq!(updates[0].1, 0xdb2777ff);
    assert_eq!(updates[1].1, 0x2563ebff);
}
