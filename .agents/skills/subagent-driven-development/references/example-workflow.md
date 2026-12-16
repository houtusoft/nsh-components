> **nsh-components 项目约定**　允许自行执行只读 Git 查询。只有用户明确要求时，才执行相应的有副作用的 Git 操作，包括通过脚本、工具或子代理进行的操作。默认在当前目录和分支工作，跳过未授权的写入步骤。详见 `AGENTS.md`。

## 示例工作流

```
你：我正在用子智能体驱动开发来执行这个计划。

[准备：工作树已核实]
[把计划文件读一遍：docs/superpowers/plans/feature-plan.md]
[解析工作区：bash scripts/sdd-workspace docs/superpowers/plans/feature-plan.md —— 里面没有账本，全新开始]
[为所有任务创建待办]

任务 1：Hook 安装脚本

[对任务 1 运行 task-brief；分派实现者，附带简报 + 报告路径 + 上下文]

实现者："开始之前——这个 hook 应该装在用户级还是系统级？"

你："用户级（~/.config/superpowers/hooks/）"

实现者：[稍后]
  - 实现了 install-hook 命令
  - 加了测试，5/5 通过
  - 自审：发现漏了 --force 标志，已补上
  - 已记录变更

[提供文件快照、当前文件和测试记录，按本轮范围审查]
任务审查者：规格 ✅ —— 所有需求都满足，没有多余的东西。
  优点：测试覆盖良好，代码整洁。问题：无。任务质量：通过。

[账本：Task 1: complete (local files, review clean)]

任务 2：恢复模式

[对任务 2 运行 task-brief；分派实现者，附带简报 + 报告路径 + 上下文]

实现者：[无疑问]
  - 加了 verify/repair 模式
  - 8/8 测试通过
  - 已记录变更

[提供文件快照、当前文件和测试记录，按本轮范围审查]
任务审查者：规格 ❌：
  - 缺失：进度上报（规格说"每 100 项上报一次"）
  问题（Important）：魔法数字（100）

[第 1 轮修复：唤回原实现者，带上这两条发现]
实现者：加了进度上报，把 PROGRESS_INTERVAL 提成了常量。
  重跑了 test/recovery.test.js —— 10/10 通过。修复报告已追加。

[提供文件快照、当前文件和测试记录，按本轮范围审查]
复审者：缺失进度上报 —— ADDRESSED（src/recovery.js:41）。
  魔法数字 —— ADDRESSED（src/recovery.js:7）。新破坏：无。
  结论：所有发现均已解决。

[账本：Task 2: fix round 1/5 (2 addressed, 0 open; local files)]
[账本：Task 2: complete (local files, review clean)]

...

[所有任务之后]
[提供文件快照、当前文件和测试记录，按本轮范围审查]
最终审查者：所有需求都满足。延后的 Minor 已甄别：没有阻塞合并的。

[汇报结果，保留本计划的验证记录]

搞定！报告结果和遗留事项。
```
