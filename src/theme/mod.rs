//! 复用 NSH 与 `nsh-longbridge` 的主题令牌。组件库不主动覆盖宿主的主题设置。

pub use nsh_base::{DEFAULT_THEME, Theme, ThemeError, theme, theme_overrides, tokens_of};
pub use nsh_core::element::{Tokens, set_color_scheme, set_tokens, tokens};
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

/// 以低 24 位 RGB 生成局部语义覆盖。用返回值的 `over` 合并宿主原始令牌，
/// 自动驱动 `nsh-longbridge` 与本库扩展组件的明暗主色与焦点环。
pub fn from_seed(seed: u32) -> Tokens {
    let color: Hsla = rgb(seed & 0xffffff).into();
    let black: Hsla = rgb(0).into();
    let white: Hsla = rgb(0xffffff).into();
    // 沿 OKLab 明度方向调整，尽量保留种子色，并让焦点环在中性背景上可见。
    let tone = |bg: Hsla, end: Hsla| {
        (0..=100)
            .map(|i| color.mix_oklab(end, i as f32 / 100.))
            .find(|c| c.contrast_ratio(bg) >= 3.5)
            .unwrap_or(end)
    };
    let primary = AdaptiveColor::new(tone(white, black), tone(black, white));
    let accent = AdaptiveColor::new(white.mix_oklab(color, 0.14), black.mix_oklab(color, 0.32));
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
