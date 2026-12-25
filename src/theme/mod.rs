//! 复用 NSH 与 `nsh-longbridge` 的主题令牌。组件库不主动覆盖宿主的主题设置。

mod launch;

pub use launch::{
    LaunchAppearanceOptions, install_launch_appearance, set_appearance, sync_launch_appearance,
};
pub use nsh_base::{DEFAULT_THEME, Theme, ThemeError, theme, theme_overrides, tokens_of};
pub use nsh_core::element::{Tokens, set_color_scheme, set_tokens, tokens};
pub use nsh_core::platform::Appearance;
pub use nsh_longbridge::theme::{
    HostConvention, HostConventions, ScopeTokens, Theme as LongbridgeTheme, ThemeAppearance,
    ThemeScope, ThemeScopeElement, ThemeScopeProps, default_theme_json, provide_theme_scope,
    provide_theme_scope_with, theme as longbridge_theme, theme_scope,
};

use nsh_core::{
    color::{Hsla, rgb},
    element::AdaptiveColor,
};

/// 9 套预设强调色名称与 RGB 种子。
pub const PRESETS: [(&str, u32); 9] = [
    ("mono", 0x52525b),
    ("ocean", 0x2563eb),
    ("sakura", 0xdb2777),
    ("lavender", 0x7c3aed),
    ("sunset", 0xd97706),
    ("forest", 0x059669),
    ("ruby", 0xe11d48),
    ("golden", 0xca8a04),
    ("aqua", 0x0891b2),
];

/// 组件库默认全局基础圆角（22pt）。
/// `nsh-longbridge` 会自动派生 `radius-sm`（18pt）、`radius-md`（20pt，按钮/输入框）、
/// `radius-lg`（22pt，弹窗/浮层）与 `radius-xl`（26pt，卡片）。
pub const DEFAULT_RADIUS: f32 = 22.0;

/// 全局基础圆角预设（驱动 NSH `radius` 种子令牌，组件库默认 22pt；`radius-sm/md/lg/xl` 与各组件圆角自动派生）。
pub const RADIUS_PRESETS: [(&str, f32); 6] = [
    ("0pt（直角）", 0.0),
    ("6pt", 6.0),
    ("10pt", 10.0),
    ("14pt", 14.0),
    ("18pt", 18.0),
    ("22pt", 22.0),
];

/// 组件库默认局部令牌覆盖（将基础圆角 `radius` 设为 [`DEFAULT_RADIUS`]）。
/// 同时让 Dialog 与 AlertDialog 从中心展开。需要显式指定动效时在合并后覆盖。
pub fn default_overrides() -> Tokens {
    let mut result = Tokens::default();
    result.set_number("radius", DEFAULT_RADIUS);
    result.set_number("dialog-from-press", 0.);
    result.mark_unitless("dialog-from-press");
    result
}

/// 组件库默认完整令牌（基于 NSH 默认主题并将 `radius` 设为 [`DEFAULT_RADIUS`]）。
pub fn default_tokens() -> Tokens {
    let base = tokens_of(None).expect("builtin nsh-base default theme must parse");
    default_overrides().over(&base)
}

/// 以低 24 位 RGB 生成局部语义覆盖。用返回值的 `over` 合并宿主原始令牌，
/// 自动驱动 `nsh-longbridge` 与本库扩展组件的明暗主色与焦点环。
pub fn from_seed(seed: u32) -> Tokens {
    let color: Hsla = rgb(seed & 0xffffff).into();
    let black: Hsla = rgb(0).into();
    let white: Hsla = rgb(0xffffff).into();
    // 沿 OKLab 明度方向调整，尽量保留种子色，并让焦点环在中性背景上可见。
    // 注意：nsh_core::Hsla::mix_oklab(other, factor) 的 factor 表示 self 的占比（1.0 为纯 self，0.0 为纯 other）。
    let tone = |bg: Hsla, end: Hsla| {
        (0..=100)
            .map(|i| color.mix_oklab(end, 1.0 - i as f32 / 100.))
            .find(|c| c.contrast_ratio(bg) >= 3.5)
            .unwrap_or(end)
    };
    let primary = AdaptiveColor::new(tone(white, black), tone(black, white));
    let accent = AdaptiveColor::new(color.mix_oklab(white, 0.14), color.mix_oklab(black, 0.32));
    let ink = |c: Hsla| {
        if c.contrast_ratio(white) > c.contrast_ratio(black) {
            white
        } else {
            black
        }
    };
    let mut result = Tokens::default();
    for (name, c) in [("primary", primary), ("accent", accent)] {
        result.set_color(name, c);
        result.set_color(
            &format!("{name}-foreground"),
            AdaptiveColor::new(ink(c.light), ink(c.dark)),
        );
    }
    result.set_color("ring", primary);
    result
}
