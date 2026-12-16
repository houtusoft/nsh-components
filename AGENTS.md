# nsh-components 项目指引

开始工作前先读 [README](README.md)、[项目结构](docs/structure.md) 和 [开发指南](docs/development.md)。涉及架构、平台策略、主题或公开 API 时再读[组件库设计](docs/superpowers/specs/2026-12-17-nsh-components-design.md)。当前实现以源码与测试为准，设计稿包含后续目标。

## Git 与文件操作

- AI 默认只读访问 Git，可自行执行 `git status`、`git diff`、`git log`、`git show`、`git rev-parse` 等查询。允许在当前目录和当前分支直接修改任务相关文件、运行构建及测试，包括当前分支为 main 的情况。
- 仅当用户明确要求具体写操作时才执行该项。禁止自行暂存、提交、创建或切换分支、管理 worktree、修改 Git 配置、拉取、fetch、合并、变基、重置、清理、打标签、推送、创建 PR 或发布。授权一项不代表授权其他项。
- 该约定同样适用于技能、模板、脚本、子代理、GUI 与 API。遇到未授权的 Git 写入步骤，跳过该步骤，继续其他已授权工作。保留用户现有改动，禁止用恢复或清理命令覆盖工作区。未跟踪文件需单独查看，不能仅凭 git diff 判断范围。
- 不手改 `target/`、`.nsh/` 中的生成物，不保存密钥或签名材料。除非用户明确要求，不修改其他仓库。

## 工程约定

- 根包是唯一可发布库。两套示例使用相对路径，从主包公开 API 访问组件。组件代码不能依赖 examples 下的应用、gallery、LonaNote 或其他本地业务仓库。
- Rust 优先，使用 NSH Builder、事件和响应式状态。简单样式保留上游类型，复杂组件才增加额外 API。保留 base 和 core 入口。沿用 NSH Tokens，禁止强制主题 Provider 或挂载时重置宿主主题。
- gallery 默认关闭，示例依赖和资源一并按条件隔离。full 不隐含 gallery。增加新组件时同步维护示例、平台说明和测试。TSX 接口在 Rust 组件和回归测试稳定后统一设计，默认构建保持纯 Rust 使用路径。
- 两套应用共用 src/gallery，不复制页面。自有工程使用 `nsh_build --project-root examples/owned`，无自有工程在 `examples/standalone` 使用官方 CLI，不在该目录执行 init 或添加 platform。维护 examples/owned/platform 下的 Xcode 与 Gradle 工程，不重复初始化，不手改受管脚本及其校验清单。仅验证构建时避免向设备安装应用。构建与签名步骤见开发指南。
- 原生适配按编译目标隔离。iOS 优先 objc2，复杂 UIKit 允许由 Cargo 静态编译 Objective-C。Android 优先 JNI。保证主线程、挂载与释放、窗口归属、稳定 ID 和事件生命周期正确。禁止用共享渲染冒充原生效果。新增打包需求优先查官方 package.metadata.nsh。
- 代码注释、说明文档和审查反馈使用中文，保留技术术语与 API 原名。对外能力、依赖和验证方式有变化时同步更新文档和[进度与验收](docs/status.md)。

## 技能与验证

[Superpowers-ZH](.agents/skills/README.md) 独立存放在 `.agents/skills/`。设计与计划统一放在 [docs/superpowers](docs/superpowers/README.md)。本文件是仓库级规则入口，优先于技能中的默认工作流。按任务选择相关技能，用户已明确的决定无需重复询问。

交付前按[开发指南](docs/development.md)运行相关检查。区分编译、NSH 构建、交互测试和真实平台验证，说明未覆盖的范围。
