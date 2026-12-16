# nsh-components 项目技能

本目录独立收录 [Superpowers-ZH 1.9.1](https://www.npmjs.com/package/superpowers-zh/v/1.9.1) 的 21 个技能，保留[上游 MIT 许可](LICENSE.superpowers-zh)。源码来自 npm 发布包的 skills 目录，已核对 SHA-512。参考同版本 LonaNote 的 Git 只读适配，仓库运行时无需旁边的项目、全局插件或安装器。

- [根目录 AGENTS.md](../../AGENTS.md) 规定 Git 默认只读。只有用户明确要求时才可执行对应写操作。这条约束也适用于示例命令和子代理。分支或 worktree 技能只在相应任务中启用。
- [设计与计划](../../docs/superpowers/README.md) 放在 docs/superpowers 下。计划脚本向上查找同时含 Cargo.toml 和 docs/superpowers 的目录，临时账本位于 docs/superpowers/.sdd/。task-start 返回 local，task-done 仅在测试成功后记录完成。review-package 只读查询已有提交。
- 更新版本时比较发布包与本目录，保留 Git 约束、脚本路径、技能头部、审查模板和许可。检查任务提取、测试失败不记账、成功记账及从 examples/owned 和 examples/standalone 识别仓库根目录。不要让安装器覆盖本项目的 AGENTS.md。
