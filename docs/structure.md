# 项目结构

根目录同时是 Cargo workspace 和唯一可发布的库。workspace 另有一个禁止发布的示例应用。业务项目只增加 `nsh-components` 一个直接依赖，保留原有 NSH 应用入口。

```text
nsh-components/
├── Cargo.toml                 库清单、功能开关和 workspace（NSH 0.11 + nsh-ui）
├── Cargo.lock                 开发与示例共用的解析结果
├── build.rs                   iOS Objective-C 静态编译（table.m / basic.m / Select.m / launch.m）
├── src/
│   ├── lib.rs                 公开入口、上游重导出（core/base/nsh_ui）、NSH 模块注册
│   ├── theme/                 NSH 主题、OKLab 派生令牌、默认圆角与移动端启动外观同步（mod.rs / launch.rs / launch.m）
│   ├── ui/                    按组件组织的公开入口（经 `mod.rs` 扁平重导出为 `ui::*`）
│   │   ├── mod.rs             重导出全部 nsh-ui 组件 + 导出本库原生/扩展组件与跨平台 `app_window`
│   │   ├── color_picker.rs    ColorPicker（遵循 nsh-ui 令牌，可嵌入 NativeList）
│   │   ├── dropdown.rs        Dropdown 操作菜单（Basic、UIKit UIMenu、Android PopupWindow）
│   │   ├── glass_effect.rs    GlassEffect（iOS 26 UIGlassEffect 与降级）
│   │   ├── haptics.rs         公开 haptics 模块、滑块分档限流与旧款 iPhone 的 AudioServices 降级
│   │   ├── link.rs            Link 轻量主题超链接
│   │   ├── native_dialog.rs   NativeDialog 系统原生弹窗 / ActionSheet
│   │   ├── native_list/       NativeList 跨平台模型、Basic 分组列表（NSH Item）、取色弹层与 iOS UICollectionView List（mod.rs / basic.rs / basic.m / color.rs / ios.rs / table.m）
│   │   ├── native_select/     NativeSelect（iOS Dropdown/Wheel/Sheet、Android Dropdown/Dialog，mod.rs / ios.rs / android.rs / Select.m / Select.h，与 NativeList 共用 iOS 滚轮弹层）
│   │   ├── native_sheet.rs    NativeSheet（iOS 原生 PageSheet/FormSheet，非 iOS 回退通用 Sheet）
│   │   ├── toast/             Toaster 语义图标与移动端卡片横滑手势
│   │   ├── native_toast/      原生提示状态、UIKit 胶囊和 HUD、Android PopupWindow
│   │   ├── search_field.rs    SearchField（InputGroup 预设）
│   │   ├── tabs.rs            水平 Tabs（nsh-base 选中跟踪、nsh-ui 主题令牌、胶囊与下划线）
│   │   └── system_controls/   移动端系统按钮、开关、滑块及 iOS 滚动触摸延迟扩展（ios/scroll_touch.rs）
│   └── gallery/               可选的 65 项组件示例（对标 rn-ui-kit 调试首页，原生 nav_stack + NativeList + NativeSheet）
│       ├── mod.rs             画廊入口 `home()` / `page()` 与通用卡片辅助函数
│       ├── catalog.rs         65 项组件目录清单与路由分发
│       ├── sections.rs        主题切换、关于、组件总览等调试分区
│       └── pages/             一组件一文件的 65 个示例页面（与 catalog key 一一对应）
├── tests/                     公开 API、主题、NativeList 与 Headless 交互集成测试
├── examples/
│   ├── check.py               示例配置和目录检查
│   └── gallery/               自有原生工程，使用 nsh-build
│       ├── Cargo.toml         path = "../.."，启用 gallery 和 full
│       ├── nsh.json           应用标识与 Rust 根组件
│       ├── src/lib.rs         应用注册、窗口与内容挂载
│       └── platform/          ios 和 android 原生工程
├── docs/                      结构、开发指南、验收记录与设计文档
├── .agents/skills/            独立的项目技能
└── AGENTS.md                  AI 协作约定
```

## 依赖方向

```text
Gallery 示例应用或业务应用
  └── nsh-components
        ├── gallery（可选）→ ui → theme
        ├── ui → nsh-ui / nsh-base / 平台原生适配（iOS objc2+ObjC / Android JNI）
        ├── nsh_ui → nsh-ui
        ├── base → nsh-base
        └── core → nsh-core
```

- 页面与少量示例数据放在 `src/gallery/`。该模块通过库公开 API 组合内容，使用原生 `nsh_base::nav_stack` + `nav_page` 与 `ui::native_list` 构建首页导航。窗口、应用级偏好和大资源留在应用侧。
- 根包的模块入口声明为 `#[native_module("nsh-components")]`，按编译目标在 iOS / Android 上注册平台原生组件（`nsh-components/list`、`nsh-components/switch`、`nsh-components/slider`、`nsh-components/button`、`nsh-components/select`、`nsh-components/toast`）。
- 根包只向下依赖 NSH 与 `nsh-ui`。核心模块不能引用 gallery。当前锁定官方 Git 提交，发布到 crates.io 前需切换到兼容的已发布版本。
- 项目源码与公开文档均在本仓库维护。技能和开发说明不作为构建输入。

## 示例宿主

`examples/gallery/` 是唯一的 NSH 示例应用，负责创建窗口并挂载主库 `src/gallery/` 提供的 `gallery::home()`。业务应用可独立启用 `gallery`，无需依赖示例应用。

`examples/gallery/platform/` 由 `nsh-build` 初始化，作为示例应用源码维护。应用 ID、签名、权限、部署版本和构建号由原生工程管理。调整应用标识时同时核对 `nsh.json` 和两个工程。两端的 `nsh/manifest.json` 记录模板协议和受管脚本摘要，升级时通过工具校验。保留 Gradle Wrapper 及脚本的执行权限。

示例应用的 `.nsh/`、`target/`、`dist/` 和 Android 的 build 目录都可重新生成。两个原生工程、IDE 配置和示例应用不进入主库发布包。业务宿主只需按自身流程构建。

## 后续扩展

- 原生 Toast 通过 `ui::native_toaster()` 挂载窗口锚点。iOS 的 `Banner.m` 将原生视图添加到锚点所在窗口，Android 的 NativeSheet 在面板中挂载独立出口。移动端按表面维护独立计时的消息栈，iOS 按消息 ID 复用视图，Android 只为最上层创建窗口。桌面使用已有 Toaster 的固定 ID。
- 桌面系统菜单可通过 NSH 0.11 原生能力 `nsh_core::element::menus` 与 `nsh_core::element::desktop::set_menu_bar` 直接接入。
- Rust 组件、示例与平台回归稳定后，再在同一主包增加可选 TSX 适配。未实现的能力见[完整设计](superpowers/specs/2026-12-17-nsh-components-design.md)。
