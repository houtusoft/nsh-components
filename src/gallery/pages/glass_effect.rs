use crate::gallery::{note, page_bg, row, section};
use crate::theme::theme;
use crate::ui::{self, GlassEffect};
use nsh_core::{element::platform_name, prelude::*};

const GLASS_STYLES: [GlassEffect; 3] =
    [GlassEffect::Regular, GlassEffect::Clear, GlassEffect::None];
const GLASS_STYLE_KEYS: [&str; 3] = ["regular", "clear", "none"];
const GLASS_STYLE_LABELS: [&str; 3] = ["Regular", "Clear", "None"];
const GLASS_TINT_LABELS: [&str; 6] = ["无", "主色", "海洋蓝", "樱花粉", "翡翠绿", "琥珀橙"];
const GLASS_TINT_ALPHAS: [f32; 3] = [0.18, 0.32, 0.50];
const GLASS_RADIUS_VALUES: [f32; 2] = [16., 24.];
const GLASS_RADIUS_LABELS: [&str; 3] = ["16pt", "24pt", "胶囊"];

fn glass_tint_base(idx: usize) -> Option<AdaptiveColor> {
    match idx {
        1 => Some(theme().primary),
        2 => Some(rgb(0x0ea5e9).into()),
        3 => Some(rgb(0xec4899).into()),
        4 => Some(rgb(0x10b981).into()),
        5 => Some(rgb(0xf59e0b).into()),
        _ => None,
    }
}

fn glass_tint_color(idx: usize, alpha_idx: usize) -> Option<AdaptiveColor> {
    let alpha = GLASS_TINT_ALPHAS[alpha_idx.min(GLASS_TINT_ALPHAS.len() - 1)];
    glass_tint_base(idx).map(|c| c.opacity(alpha))
}

fn apply_glass_surface(
    style: GlassEffect,
    interactive: bool,
    tint_idx: usize,
    alpha_idx: usize,
    radius_idx: usize,
    force_capsule: bool,
) -> View {
    let base = ui::glass_effect(style, interactive);
    let shaped = if force_capsule || radius_idx == 2 {
        base.rounded_full()
    } else {
        base.rounded(px(GLASS_RADIUS_VALUES[radius_idx.min(1)]))
    };
    if style == GlassEffect::None {
        return shaped;
    }
    let tint = glass_tint_color(tint_idx, alpha_idx);
    if ui::ios_glass_available() {
        shaped.glass_tint_color(tint)
    } else if let Some(color) = tint {
        let base_color = glass_tint_base(tint_idx).unwrap_or(color);
        shaped
            .bg(color)
            .border_1()
            .border_color(base_color.opacity(0.45))
    } else {
        shaped
    }
}

fn glass_backdrop_layers() -> View {
    view()
        .absolute()
        .inset_0()
        .overflow_hidden()
        .bg(rgb(0x0f172a))
        .child(
            view()
                .absolute()
                .top(px(-28.))
                .left(px(-20.))
                .size(px(160.))
                .rounded_full()
                .bg(rgb(0xec4899).opacity(0.75)),
        )
        .child(
            view()
                .absolute()
                .top(px(10.))
                .right(px(-24.))
                .size(px(170.))
                .rounded_full()
                .bg(rgb(0x0ea5e9).opacity(0.75)),
        )
        .child(
            view()
                .absolute()
                .bottom(px(-32.))
                .left(px(88.))
                .size(px(150.))
                .rounded_full()
                .bg(rgb(0x10b981).opacity(0.72)),
        )
        .child(
            view()
                .flex_row()
                .justify_between()
                .px_4()
                .pt(px(10.))
                .child(
                    text("LIQUID GLASS")
                        .text_size(px(11.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(0xffffff).opacity(0.8)),
                )
                .child(
                    text("REFRACTION")
                        .text_size(px(11.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(0xfde68a).opacity(0.9)),
                ),
        )
}

fn glass_contrast_cards(query: &str) -> impl IntoElement + use<> {
    let cards: [(&str, &str, &str, u32, u32); 6] = [
        (
            "极光青蓝",
            "观察高饱和冷色在 Regular 与 Clear 下的模糊差异",
            "冷色对比",
            0x0284c7,
            0x38bdf8,
        ),
        (
            "落日玫红",
            "滚动经过悬浮工具栏时可对比 tint 着色叠加效果",
            "暖色对比",
            0xbe185d,
            0xf472b6,
        ),
        (
            "翡翠森林",
            "浅色与深色背景下都能保留玻璃高光与边缘折射",
            "高对比",
            0x047857,
            0x34d399,
        ),
        (
            "琥珀金橙",
            "切换 16pt / 24pt / 胶囊观察圆角轮廓过渡",
            "暖金层次",
            0xb45309,
            0xfbbf24,
        ),
        (
            "午夜靛蓝",
            "模拟深色媒体封面经过悬浮控制栏底部",
            "深色背景",
            0x312e81,
            0x818cf8,
        ),
        (
            "极简浅灰",
            "用于观察浅色文本与浅色背景叠加时的可读性",
            "浅色对比",
            0xe2e8f0,
            0x94a3b8,
        ),
    ];
    let matches = cards
        .into_iter()
        .enumerate()
        .filter(|(_, (title, desc, tag, ..))| [title, desc, tag].iter().any(|s| s.contains(query)))
        .collect::<Vec<_>>();
    ui::card_content()
        .gap_3()
        .when(matches.is_empty(), |v| v.child(note("没有匹配的色卡")))
        .children(
            matches
                .into_iter()
                .map(|(i, (title, desc, tag, base_hex, accent_hex))| {
                    let light = base_hex == 0xe2e8f0;
                    let fg = if light { rgb(0x0f172a) } else { rgb(0xffffff) };
                    let sub_fg = if light {
                        rgb(0x334155)
                    } else {
                        rgb(0xffffff).opacity(0.84)
                    };
                    view()
                        .relative()
                        .overflow_hidden()
                        .rounded(px(14.))
                        .bg(rgb(base_hex))
                        .p_4()
                        .gap_2()
                        .child(
                            view()
                                .absolute()
                                .right(px(-20.))
                                .bottom(px(-28.))
                                .size(px(96.))
                                .rounded_full()
                                .bg(rgb(accent_hex).opacity(0.55)),
                        )
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .child(
                                    text(format!("{}. {title}", i + 1))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(fg),
                                )
                                .child(
                                    view()
                                        .rounded_full()
                                        .px_2()
                                        .py(px(2.))
                                        .bg(if light {
                                            rgb(0x0f172a).opacity(0.1)
                                        } else {
                                            rgb(0xffffff).opacity(0.22)
                                        })
                                        .child(text(tag).text_size(px(11.)).text_color(fg)),
                                ),
                        )
                        .child(text(desc).text_size(px(13.)).text_color(sub_fg))
                }),
        )
}

#[component]
fn GlassEffectPage(cx: Scope<NoEvent>) -> impl IntoElement {
    let preview_mode = signal(SharedString::from("bottom"));
    let control_tab = signal(SharedString::from("material"));
    let style_idx = signal(0usize);
    let interactive = signal(true);
    let tint_idx = signal(0usize);
    let tint_alpha_idx = signal(1usize);
    let radius_idx = signal(1usize);
    let query = signal(String::new());
    let playing = signal(false);
    let editor = signal(String::new());
    let toolbar = signal(false);
    let pending_hide = stored(None::<Spawned<()>>);
    // iOS 在动画起点就可能报告最终高度。保留工具栏到收起动画末段；
    // 交互式收起逐帧给出高度，重新弹出则取消上次的隐藏任务。
    effect(move || {
        let height = nsh_core::element::keyboard_height();
        let duration = nsh_core::element::keyboard_duration();
        if let Some(job) = pending_hide.replace(None) {
            job.cancel();
        }
        if height > px(0.) {
            toolbar.set(true);
        } else if duration > 0. && toolbar.get_untracked() {
            pending_hide.replace(Some(set_timeout(
                std::time::Duration::from_millis((duration * 0.85) as u64),
                move || toolbar.set(false),
            )));
        } else {
            toolbar.set(false);
        }
    });
    let last = signal("尚未操作".to_string());

    let available = ui::ios_glass_available();
    let kind = move || GLASS_STYLES[style_idx.get().min(2)];
    let style_summary = move || {
        let style_label = GLASS_STYLE_LABELS[style_idx.get().min(2)];
        let interact = if interactive.get() {
            "可交互"
        } else {
            "静态"
        };
        let tint_label = if tint_idx.get() == 0 {
            "无 tint"
        } else {
            GLASS_TINT_LABELS[tint_idx.get().min(GLASS_TINT_LABELS.len() - 1)]
        };
        let radius_label = GLASS_RADIUS_LABELS[radius_idx.get().min(2)];
        format!("{style_label} · {interact} · {tint_label} · {radius_label}")
    };

    view()
        .flex_1()
        .relative()
        .bg(page_bg)
        .child(
            ui::follow_sheet_header(ui::page_scroll(scroll()))
                .flex_1()
                .content_inset(move || {
                    let insets = cx.insets();
                    EdgeInsets {
                        top: insets.top,
                        right: px(0.),
                        bottom: insets.bottom,
                        left: px(0.),
                    }
                })
                .child(
                    view()
                        .pt(move || {
                            if preview_mode.get().as_ref() == "top" {
                                px(92.)
                            } else {
                                px(12.)
                            }
                        })
                        .pb(move || {
                            if preview_mode.get().as_ref() == "hidden" {
                                px(32.)
                            } else {
                                px(132.)
                            }
                        })
                        .pl(move || cx.insets().left + px(16.))
                        .pr(move || cx.insets().right + px(16.))
                        .gap_4()
                        .child(note(
                            "切换预览模式、材质与 tintColor，并滚动下方高对比卡片观察液态玻璃折射效果。",
                        ))
                        .child(
                            section("预览与环境状态").child(
                                ui::card_content()
                                    .gap_3()
                                    .child(
                                        view()
                                            .flex_row()
                                            .flex_wrap()
                                            .items_center()
                                            .gap_2()
                                            .child(
                                                ui::badge()
                                                    .variant(if available {
                                                        ui::BadgeVariant::Default
                                                    } else {
                                                        ui::BadgeVariant::Secondary
                                                    })
                                                    .child(if available {
                                                        "Liquid Glass 可用"
                                                    } else {
                                                        "降级卡片表面"
                                                    }),
                                            )
                                            .child(
                                                ui::badge()
                                                    .variant(ui::BadgeVariant::Outline)
                                                    .child(format!("平台：{}", platform_name())),
                                            )
                                            .child(
                                                ui::badge()
                                                    .variant(ui::BadgeVariant::Outline)
                                                    .child(if available {
                                                        "API：UIGlassEffect"
                                                    } else {
                                                        "API：Fallback"
                                                    }),
                                            ),
                                    )
                                    .child(
                                        ui::tabs()
                                            .value(move || Some(preview_mode.get()))
                                            .on_change(move |v: &SharedString| {
                                                preview_mode.set(v.clone())
                                            })
                                            .child(
                                                ui::tabs_list().size(ui::Size::Sm)
                                                    .child(
                                                        ui::tabs_trigger()
                                                            .value("bottom")
                                                            .child("底栏"),
                                                    )
                                                    .child(
                                                        ui::tabs_trigger()
                                                            .value("top")
                                                            .child("顶栏"),
                                                    )
                                                    .child(
                                                        ui::tabs_trigger()
                                                            .value("capsule")
                                                            .child("胶囊组"),
                                                    )
                                                    .child(
                                                        ui::tabs_trigger()
                                                            .value("search")
                                                            .child("搜索"),
                                                    )
                                                    .child(
                                                        ui::tabs_trigger()
                                                            .value("keyboard")
                                                            .child("键盘"),
                                                    )
                                                    .child(
                                                        ui::tabs_trigger().value("hidden").child("隐藏"),
                                                    ),
                                            ),
                                    )
                                    .child(when(move ||preview_mode.get().as_ref()=="keyboard",move ||{
                                        ui::search_field(editor,"输入文字以显示键盘工具栏",move |_|nsh_core::element::dismiss_keyboard(),||{})
                                    }))
                                    .child(
                                        view()
                                            .gap_1()
                                            .child(
                                                text(move || {
                                                    format!("当前配置：{}", style_summary())
                                                })
                                                .text_size(px(13.))
                                                .text_color(|| theme().muted_foreground),
                                            )
                                            .child(
                                                text(move || {
                                                    format!("最近操作：{}", last.get())
                                                })
                                                .text_size(px(13.))
                                                .font_weight(FontWeight::MEDIUM),
                                            ),
                                    ),
                            ),
                        )
                        .child(
                            section("材质与外观").child(
                                ui::card_content().gap_3().child(
                                    ui::tabs()
                                        .value(move || Some(control_tab.get()))
                                        .on_change(move |v: &SharedString| {
                                            control_tab.set(v.clone())
                                        })
                                        .child(
                                            ui::tabs_list()
                                                .variant(ui::TabsVariant::Line)
                                                .child(
                                                    ui::tabs_trigger()
                                                        .value("material")
                                                        .child("材质"),
                                                )
                                                .child(
                                                    ui::tabs_trigger()
                                                        .value("tint")
                                                        .child("着色"),
                                                )
                                                .child(
                                                    ui::tabs_trigger()
                                                        .value("shape")
                                                        .child("形状"),
                                                ),
                                        )
                                        .child(
                                            ui::tabs_content().value("material").child(
                                                view()
                                                    .pt_2()
                                                    .gap_3()
                                                    .child(
                                                        ui::toggle_group()
                                                            .variant(ui::ToggleVariant::Outline)
                                                            .size(ui::Size::Sm)
                                                            .value(move || {
                                                                Some(vec![SharedString::from(
                                                                    GLASS_STYLE_KEYS[style_idx
                                                                        .get()
                                                                        .min(2)],
                                                                )])
                                                            })
                                                            .on_change(
                                                                move |v: &Vec<SharedString>| {
                                                                    if let Some(first) = v.first()
                                                                        && let Some(idx) =
                                                                            GLASS_STYLE_KEYS
                                                                                .iter()
                                                                                .position(|k| {
                                                                                    *k == first
                                                                                        .as_ref()
                                                                                })
                                                                    {
                                                                        style_idx.set(idx);
                                                                    }
                                                                },
                                                            )
                                                            .accessibility_label("玻璃材质")
                                                            .child(
                                                                ui::toggle_group_item()
                                                                    .value("regular")
                                                                    .child("Regular"),
                                                            )
                                                            .child(
                                                                ui::toggle_group_item()
                                                                    .value("clear")
                                                                    .child("Clear"),
                                                            )
                                                            .child(
                                                                ui::toggle_group_item()
                                                                    .value("none")
                                                                    .child("None"),
                                                            ),
                                                    )
                                                    .child(
                                                        ui::switch()
                                                            .checked(interactive)
                                                            .on_change(move |v: &bool| {
                                                                interactive.set(*v)
                                                            })
                                                            .child("可交互玻璃（interactive）"),
                                                    )
                                                    .child(text(move || match style_idx.get() {
                                                        0 => "Regular：标准磨砂液态玻璃，兼顾透视与文本可读性。",
                                                        1 => "Clear：高透亮玻璃材质，更突出背景色彩与折射。",
                                                        _ => "None：关闭玻璃材质，仅保留普通透明容器。",
                                                    }).text_size(px(12.)).text_color(|| theme().muted_foreground)),
                                            ),
                                        )
                                        .child(
                                            ui::tabs_content().value("tint").child(
                                                view()
                                                    .pt_2()
                                                    .gap_3()
                                                    .child(
                                                        view()
                                                            .flex_row()
                                                            .flex_wrap()
                                                            .gap_2()
                                                            .children((0..GLASS_TINT_LABELS.len()).map(|idx| {
                                                                let label = GLASS_TINT_LABELS[idx];
                                                                let swatch = glass_tint_base(idx);
                                                                view()
                                                                    .flex_row()
                                                                    .items_center()
                                                                    .gap_1()
                                                                    .px_3()
                                                                    .py(px(6.))
                                                                    .rounded_full()
                                                                    .border_1()
                                                                    .border_color(move || {
                                                                        if tint_idx.get() == idx {
                                                                            theme().primary
                                                                        } else {
                                                                            theme().border
                                                                        }
                                                                    })
                                                                    .bg(move || {
                                                                        if tint_idx.get() == idx {
                                                                            theme().primary.opacity(0.12)
                                                                        } else {
                                                                            theme().background
                                                                        }
                                                                    })
                                                                    .on_press(move |_: &()| tint_idx.set(idx))
                                                                    .child(
                                                                        view()
                                                                            .size(px(12.))
                                                                            .rounded_full()
                                                                            .border_1()
                                                                            .border_color(|| theme().border)
                                                                            .bg(move || {
                                                                                swatch.unwrap_or_else(|| {
                                                                                    theme().background
                                                                                })
                                                                            }),
                                                                    )
                                                                    .child(text(label).text_size(px(13.)))
                                                            })),
                                                    )
                                                    .child(
                                                        ui::toggle_group()
                                                            .variant(ui::ToggleVariant::Outline)
                                                            .size(ui::Size::Sm)
                                                            .value(move || {
                                                                Some(vec![SharedString::from(
                                                                    match tint_alpha_idx.get() {
                                                                        0 => "light",
                                                                        1 => "medium",
                                                                        _ => "strong",
                                                                    },
                                                                )])
                                                            })
                                                            .on_change(
                                                                move |v: &Vec<SharedString>| {
                                                                    if let Some(first) = v.first() {
                                                                        tint_alpha_idx.set(
                                                                            match first.as_ref() {
                                                                                "light" => 0,
                                                                                "medium" => 1,
                                                                                _ => 2,
                                                                            },
                                                                        );
                                                                    }
                                                                },
                                                            )
                                                            .accessibility_label("着色浓度")
                                                            .child(
                                                                ui::toggle_group_item()
                                                                    .value("light")
                                                                    .child("浅 18%"),
                                                            )
                                                            .child(
                                                                ui::toggle_group_item()
                                                                    .value("medium")
                                                                    .child("中 32%"),
                                                            )
                                                            .child(
                                                                ui::toggle_group_item()
                                                                    .value("strong")
                                                                    .child("强 50%"),
                                                            ),
                                                    )
                                                    .child(note(
                                                        "tintColor 通过 NSH .glass_tint_color() 实时传入原生 UIGlassEffect；材质为 None 时不生效。",
                                                    )),
                                            ),
                                        )
                                        .child(
                                            ui::tabs_content().value("shape").child(
                                                view()
                                                    .pt_2()
                                                    .gap_3()
                                                    .child(
                                                        ui::toggle_group()
                                                            .variant(ui::ToggleVariant::Outline)
                                                            .size(ui::Size::Sm)
                                                            .value(move || {
                                                                Some(vec![SharedString::from(
                                                                    match radius_idx.get() {
                                                                        0 => "r16",
                                                                        1 => "r24",
                                                                        _ => "pill",
                                                                    },
                                                                )])
                                                            })
                                                            .on_change(
                                                                move |v: &Vec<SharedString>| {
                                                                    if let Some(first) = v.first() {
                                                                        radius_idx.set(
                                                                            match first.as_ref() {
                                                                                "r16" => 0,
                                                                                "r24" => 1,
                                                                                _ => 2,
                                                                            },
                                                                        );
                                                                    }
                                                                },
                                                            )
                                                            .accessibility_label("玻璃圆角")
                                                            .child(
                                                                ui::toggle_group_item()
                                                                    .value("r16")
                                                                    .child("16pt"),
                                                            )
                                                            .child(
                                                                ui::toggle_group_item()
                                                                    .value("r24")
                                                                    .child("24pt"),
                                                            )
                                                            .child(
                                                                ui::toggle_group_item()
                                                                    .value("pill")
                                                                    .child("胶囊"),
                                                            ),
                                                    )
                                                    .child(note(
                                                        "iOS 26 通过 UICornerConfiguration 同步玻璃圆角，按压交互形变时保持同心边缘。",
                                                    )),
                                            ),
                                        ),
                                ),
                            ),
                        )
                        .child(
                            section("内联材质预览").child(
                                view()
                                    .relative()
                                    .overflow_hidden()
                                    .rounded(px(18.))
                                    .h(px(148.))
                                    .items_center()
                                    .justify_center()
                                    .px_4()
                                    .child(glass_backdrop_layers())
                                    .child(dynamic(move || {
                                        apply_glass_surface(
                                            kind(),
                                            interactive.get(),
                                            tint_idx.get(),
                                            tint_alpha_idx.get(),
                                            radius_idx.get(),
                                            false,
                                        )
                                        .w_full()
                                        .px_4()
                                        .py_3()
                                        .gap_1()
                                        .child(
                                            text(format!(
                                                "内联 {} 玻璃预览",
                                                GLASS_STYLE_LABELS[style_idx.get().min(2)]
                                            ))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(if kind() == GlassEffect::None {
                                                AdaptiveColor::from(rgb(0xffffff))
                                            } else {
                                                theme().foreground
                                            }),
                                        )
                                        .child(
                                            text(style_summary())
                                                .text_size(px(12.))
                                                .text_color(if kind() == GlassEffect::None {
                                                    AdaptiveColor::from(rgb(0xffffff).opacity(0.85))
                                                } else {
                                                    theme().muted_foreground
                                                }),
                                        )
                                    })),
                            ),
                        )
                        .child(section("滚动背景对比内容").child(dynamic(move || {
                            if preview_mode.get().as_ref() == "search" {
                                glass_contrast_cards(query.get().trim())
                            } else {
                                glass_contrast_cards("")
                            }
                        }))),
                ),
        )
        .child(dynamic(move || {
            let mode = preview_mode.get();
            if mode.as_ref() == "hidden" {
                return view();
            }
            if mode.as_ref()=="keyboard" {
                return view().absolute().bottom(px(0.)).left(px(16.)).right(px(16.)).mb_keyboard_plus(px(8.))
                    .child(when(toolbar,move || {
                        apply_glass_surface(kind(),interactive.get(),tint_idx.get(),tint_alpha_idx.get(),radius_idx.get(),true)
                            .flex_row().items_center().justify_between().px_4().py_1()
                            .child(text(move ||format!("{} 个字符",editor.get().chars().count())))
                            .child(ui::button().variant(ui::ButtonVariant::Ghost).on_press(move |_: &_|editor.set(String::new())).child("清空"))
                            .child(ui::button().variant(ui::ButtonVariant::Ghost).on_press(move |_: &_|nsh_core::element::dismiss_keyboard()).child("收起键盘"))
                    }));
            }
            if mode.as_ref() == "search" {
                // 同一底边取键盘与安全区的较大值，键盘高度由 NSH 在原生动画中更新。
                return view().absolute().bottom(px(0.)).left(px(16.)).right(px(16.))
                    .mb_keyboard_plus(px(8.))
                    .pb(move || (cx.insets().bottom - nsh_core::element::keyboard_height()).max(px(0.)))
                    .flex_row().items_center()
                    .child(
                        apply_glass_surface(kind(), interactive.get(), tint_idx.get(), tint_alpha_idx.get(), radius_idx.get(), false)
                            .flex_1().min_w_0().p_2()
                            .child(ui::search_field(
                                query, "搜索色卡",
                                move |_| nsh_core::element::dismiss_keyboard(),
                                || {},
                            ).bg(AdaptiveColor::TRANSPARENT).border(px(0.))),
                    )
                    // 只挂载右侧按钮，保持输入框的焦点、光标和搜索内容。
                    .child(when(toolbar, move || {
                        apply_glass_surface(kind(), interactive.get(), tint_idx.get(), tint_alpha_idx.get(), radius_idx.get(), true)
                            .ml_2().size(px(52.)).items_center().justify_center()
                            .child(ui::button()
                                .variant(ui::ButtonVariant::Ghost)
                                .icon_only(true)
                                .child(ui::icon().name(ui::IconName::X).w(px(26.)).h(px(26.)))
                                .w_full().h_full().rounded_full()
                                .accessibility_label("收起搜索键盘")
                                .on_press(|_: &_| nsh_core::element::dismiss_keyboard()))
                    }));
            }
            let is_top = mode.as_ref() == "top";
            let is_capsule = mode.as_ref() == "capsule";

            let play_btn = ui::system_button_with_size(
                if playing.get() { "暂停" } else { "播放" },
                ui::SystemButtonStyle::Glass,
                false,
                (96., 40.),
                Some(if playing.get() {
                    "pause.fill"
                } else {
                    "play.fill"
                }),
                move || {
                    let next = !playing.get();
                    playing.set(next);
                    last.set(if next { "暂停" } else { "播放" }.into());
                },
            );
            let fav_btn = ui::system_button_with_size(
                "收藏",
                ui::SystemButtonStyle::ProminentGlass,
                false,
                (96., 40.),
                Some("heart.fill"),
                move || last.set("已收藏".into()),
            );

            let surface = apply_glass_surface(
                kind(),
                interactive.get(),
                tint_idx.get(),
                tint_alpha_idx.get(),
                radius_idx.get(),
                is_capsule,
            );

            let bar = if is_capsule {
                surface
                    .flex_row()
                    .items_center()
                    .justify_center()
                    .px_3()
                    .py_2()
                    .gap_2()
                    .child(play_btn)
                    .child(fav_btn)
            } else {
                surface
                    .w_full()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .px_4()
                    .py_3()
                    .gap_2()
                    .child(
                        view()
                            .flex_1()
                            .min_w_0()
                            .child(
                                text(if is_top { "顶部控制栏" } else { "悬浮控制栏" })
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_size(px(14.)),
                            )
                            .child(
                                text(GLASS_STYLE_LABELS[style_idx.get().min(2)])
                                    .text_size(px(11.))
                                    .text_color(|| theme().muted_foreground),
                            ),
                    )
                    .child(row().gap_2().child(play_btn).child(fav_btn))
            };

            let container = view().absolute().left(px(16.)).right(px(16.));
            let positioned = if is_top {
                container.top(move || cx.insets().top + px(8.))
            } else {
                container.bottom(move || cx.insets().bottom + px(16.))
            };
            if is_capsule {
                positioned.items_center().child(bar)
            } else {
                positioned.child(bar)
            }
        }))
}

pub fn render() -> impl IntoElement {
    glass_effect_page().flex_1()
}

/// 嵌入在「组件总览」中的内联液态玻璃预览（不含外层 `scroll()` 与底部悬浮遮罩）。
pub fn render_inline() -> impl IntoElement {
    let style_idx = signal(0usize);
    let interactive = signal(true);
    let kind = move || GLASS_STYLES[style_idx.get().min(2)];

    section("iOS 26 液态玻璃（UIGlassEffect）").child(
        ui::card_content()
            .gap_3()
            .child(note(if ui::ios_glass_available() {
                "当前设备支持 Liquid Glass 原生材质。"
            } else {
                "当前平台不支持 UIGlassEffect，已自动降级为卡片表面。"
            }))
            .child(
                ui::toggle_group()
                    .variant(ui::ToggleVariant::Outline)
                    .size(ui::Size::Sm)
                    .value(move || {
                        Some(vec![SharedString::from(
                            GLASS_STYLE_KEYS[style_idx.get().min(2)],
                        )])
                    })
                    .on_change(move |v: &Vec<SharedString>| {
                        if let Some(first) = v.first()
                            && let Some(idx) =
                                GLASS_STYLE_KEYS.iter().position(|k| *k == first.as_ref())
                        {
                            style_idx.set(idx);
                        }
                    })
                    .accessibility_label("玻璃材质")
                    .child(ui::toggle_group_item().value("regular").child("Regular"))
                    .child(ui::toggle_group_item().value("clear").child("Clear"))
                    .child(ui::toggle_group_item().value("none").child("None")),
            )
            .child(
                ui::switch()
                    .checked(interactive)
                    .on_change(move |v: &bool| interactive.set(*v))
                    .child("可交互玻璃（interactive）"),
            )
            .child(
                view()
                    .relative()
                    .overflow_hidden()
                    .rounded(px(16.))
                    .h(px(96.))
                    .items_center()
                    .justify_center()
                    .px_3()
                    .child(glass_backdrop_layers())
                    .child(dynamic(move || {
                        ui::glass_effect(kind(), interactive.get())
                            .w_full()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .px_4()
                            .py_3()
                            .child(text("内联液态玻璃表面预览").text_color(
                                if kind() == GlassEffect::None {
                                    AdaptiveColor::from(rgb(0xffffff))
                                } else {
                                    theme().foreground
                                },
                            ))
                    })),
            ),
    )
}
