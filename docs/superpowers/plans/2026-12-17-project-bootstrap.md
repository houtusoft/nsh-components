# nsh-components 单库工程初始化计划

> 历史记录。本文中的 example/ 已迁移到 examples/owned/，另有 examples/standalone/。最新路径见[开发指南](../../development.md)。

> 面向 AI 代理的工作者可使用 executing-plans 或 subagent-driven-development 逐任务验证。遵守本仓库 Git 授权约定。

**目标**　一个可发布的 Rust 包提供可选 gallery，示例应用通过相对路径复用它。

**架构**　workspace 默认构建根库。example 独立负责 NSH 应用入口。技能与文档随仓库维护。

**技术栈**　Rust 2024、Cargo、NSH 0.9.0、Superpowers-ZH 1.9.1。

**规格**　[组件库设计](../specs/2026-12-17-nsh-components-design.md)。本计划仅覆盖初始化，原生控件、完整目录、主色生成和最终 TSX 接口后续分阶段实施。

## 全局约束

只发布根包。默认不编译 gallery。Git 默认只读，源码与说明使用中文。无需其他本地仓库。

## 审查重点

- 关闭 gallery 时库可单独使用。
- full 不隐式开启 gallery。
- 发布物包含可选源码，排除应用、技能和内部文档。
- 示例应用通过 NSH 生成入口，使用同一套类型。
- 技能脚本从子目录也能找到仓库，失败的测试不得记为完成。

### 任务 1：独立协作环境

- [x] 在 `.agents/skills/` 安装 21 个技能和许可。检查 Git 写入约束与 `docs/superpowers/` 路径。
- [x] 编写 `AGENTS.md`、`README.md`、`docs/structure.md`、`docs/development.md` 和文档索引。核对相对链接。
- [x] 用临时计划测试任务提取、失败与成功记录，子目录定位必须返回仓库根目录。

### 任务 2：单库与可选示例

- [x] 在 `tests/public_api.rs` 验证公开主题类型和 gallery 入口，先确认工程未创建时无法通过。
- [x] 创建根 `Cargo.toml`、`src/lib.rs`、`src/ui/mod.rs`、`src/theme/mod.rs` 和 `src/gallery/mod.rs`，提供 `gallery::home() -> impl IntoElement`。
- [x] 分别运行 `cargo test -p nsh-components` 和开启 gallery 的测试。检查 full 的依赖图和 `cargo package --allow-dirty --list`。

### 任务 3：独立示例应用

- [x] 配置 `example/Cargo.toml`、`example/nsh.json`、`example/src/lib.rs`，注册 App，直接调用主包 gallery。
- [x] 运行 `cargo check -p nsh-components-example`、`cargo fmt --all --check` 和 example 下的 `nsh build`。记录平台验证范围。


## 验证记录

2026-12-17 在 macOS 使用 NSH 0.9.0（24aaed6）验证。默认库的公开 API 测试 1 项通过，gallery 构建 2 项通过。full 和 example 通过 cargo check，workspace 格式和全功能 Clippy 检查通过。example 下的 nsh build 成功，生成的 iOS 入口包含根包的模块发现调用。

从打包后的 crate 解包创建独立消费者，默认或仅 full 时访问 gallery 按预期报缺少模块，gallery 和 gallery 加 full 均能编译。发布清单共 11 项，未包含 example、开发文档或技能。已验证所有技能入口的 Git 规则、子目录定位、任务提取和成功与失败记账。

尚未运行桌面窗口交互、移动端最终链接或真机测试。此阶段没有新增原生控件、TSX 导出或对 nsh_build 的修改。
