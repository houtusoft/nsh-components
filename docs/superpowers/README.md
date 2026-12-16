# 设计与计划

- [组件库设计](specs/2026-12-17-nsh-components-design.md) 涵盖单库结构、组件目录、原生交互、打包兼容与最终 TSX 接口。
- [工程初始化计划](plans/2026-12-17-project-bootstrap.md) 只覆盖仓库、公开入口和可构建的最小示例。

现在由 examples/owned 验证自有工程，由 examples/standalone 验证无自有工程。初始化计划的验证记录仅对应当时的工程状态。当前实现和待验收范围见[进度与验收](../status.md)。

新设计使用 `specs/YYYY-MM-DD-<topic>-design.md`，计划使用 `plans/YYYY-MM-DD-<feature-name>.md`。计划以相对链接指向规格，记录验收方式和未覆盖的平台。当前使用方法维护在[开发指南](../development.md)，模块状态维护在[项目结构](../structure.md)。

技能临时目录 `.sdd/` 和 `.brainstorm/` 由 Git 忽略，勿在其中保存需要长期维护的说明。
