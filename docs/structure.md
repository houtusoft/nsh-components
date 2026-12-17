# 项目结构

根目录同时是 Cargo workspace 和唯一可发布的库。workspace 另有两个禁止发布的示例应用。业务项目只增加 `nsh-components` 一个直接依赖，保留原有 NSH 应用入口。

```text
nsh-components/
├── Cargo.toml                 库清单、功能开关和 workspace
├── Cargo.lock                 开发与示例共用的解析结果
├── src/
│   ├── lib.rs                 公开入口、上游重导出、NSH 模块标识
│   ├── ui/mod.rs              面向调用方的组件构造函数
│   ├── theme/mod.rs           NSH 主题与令牌入口
│   └── gallery/mod.rs         可选的示例页面
├── tests/public_api.rs        使用库外可见类型检查公开入口
├── examples/
│   ├── check.py               两套应用的配置和目录检查
│   ├── owned/                 自有原生工程，使用 nsh_build
│   │   ├── Cargo.toml         path = "../.."，启用 gallery 和 full
│   │   ├── nsh.json           应用标识与 Rust 根组件
│   │   ├── src/lib.rs         应用注册、窗口与内容挂载
│   │   └── platform/          ios 和 android 原生工程
│   └── standalone/            官方 CLI，无自有原生工程
│       ├── Cargo.toml         与 owned 直接依赖同一根包
│       ├── nsh.json           独立的应用标识
│       └── src/lib.rs         独立注册入口，挂载相同 Gallery
├── docs/superpowers/          设计文档和实施计划
├── .agents/skills/            独立的项目技能
└── AGENTS.md                  AI 协作约定
```

## 依赖方向

```text
owned、standalone 或业务应用
  └── nsh-components
        ├── gallery（可选）→ ui → theme
        ├── base → nsh-base
        └── core → nsh-core
```

- 页面与少量示例数据放在 `src/gallery/`。该模块通过库公开 API 组合内容。窗口、应用级导航、偏好和大资源留在应用侧。嵌入时由业务宿主管理这些能力。
- 根包的模块入口声明为 `#[native_module("nsh-components")]`，以便 NSH CLI 发现。当前入口没有注册任何平台原生控件。Builder、状态、样式集中在 Rust 侧。
- 根包只向下依赖 NSH。核心模块不能引用 gallery。新增示例专用依赖必须标记为 optional，并由 gallery 激活。发布包内保留 gallery 源码，使 crates.io、Git 和路径引用具有同样的功能。
- 项目源码与公开文档均在本仓库维护。技能和开发说明不作为构建输入。

## 示例宿主

两个目录都是独立的 NSH 应用根目录。它们各有自己的 crate、模块名、应用 ID 和生成目录，使用同一份 `gallery::home()`。standalone 通过官方 CLI 生成目标入口，不引用 owned 的代码、资源或构建脚本。nsh_build 的托管 Debug 模式也使用这个应用作对照，缓存必须可删除且不在应用中创建 platform。

`examples/owned/platform/` 由 nsh_build 初始化，作为示例应用源码维护。应用 ID、签名、权限、部署版本和构建号由原生工程管理。调整应用标识时同时核对 nsh.json 和两个工程。两端的 `nsh/manifest.json` 记录模板协议和受管脚本摘要，升级时通过工具校验。保留 Gradle Wrapper 及脚本的执行权限。

各应用的 `.nsh/`、`target/`、`dist/` 和 Android 的 build 目录都可重新生成。两个原生工程、IDE 配置和示例应用不进入主库发布包。业务宿主只需按自身流程构建。

## 后续扩展

首个原生控件到来时建立 `src/native/`，按目标编译平台适配。需要 Objective-C 时再增加 `native/ios/` 和 `build.rs`，验证模拟器、真机和最终链接。库的原生实现随主包交付，禁止将组件逻辑只写在示例宿主内。

Rust 组件、示例与平台回归稳定后，再在同一主包增加可选 TSX 适配。未实现的能力见[完整设计](superpowers/specs/2026-12-17-nsh-components-design.md)。
