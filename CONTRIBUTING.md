# LLMAPI 变更与合并流程

## 从一次真实变更看流程

[需求 #1](https://github.com/nicedream18/LLMAPI/issues/1) 提出主分支保护要求。[PR #2](https://github.com/nicedream18/LLMAPI/pull/2) 在 `ci/main-gates` 分支实施，分别提交基线校验、自动检查和协作规范。打开 PR 的 **Commits** 查看变更顺序，**Checks** 核对运行日志，**Files changed** 核对差异。

2026-12-16 启用规则后，PR #2 首轮检查中 Baseline 已通过，另外两项尚未完成，GitHub 返回 `mergeStateStatus=BLOCKED`。[首轮运行记录](https://github.com/nicedream18/LLMAPI/actions/runs/49785218902) 对应当时的提交。合并以 PR 最新提交的检查结果为准。

**历史边界**　[v0.4.5](https://github.com/nicedream18/LLMAPI/releases/tag/v0.4.5) 指向 [0e2bc5b](https://github.com/nicedream18/LLMAPI/commit/0e2bc5b)。该版本发布在本流程启用前。其[跨平台构建](https://github.com/nicedream18/LLMAPI/actions/runs/49780028960)、[Linux 复验](https://github.com/nicedream18/LLMAPI/actions/runs/49783171859)及[公开下载复核](https://github.com/nicedream18/LLMAPI/actions/runs/49783481518)可单独查阅。仓库没有补造历史评审、工时或覆盖率数据。

## 提交改动

1. 用[变更或缺陷模板](https://github.com/nicedream18/LLMAPI/issues/new/choose)说明问题和验收条件，按需设置负责人和目标版本。未经脱敏的日志不可公开。
2. 从最新 main 建分支，例如 `git switch -c fix/42-stream-timeout origin/main`。每个提交聚焦一个可解释的改动，标题写明用途并关联议题，如 `test: 覆盖提交后断流 (#42)`。编号 42 仅为示例。
3. 在 PR 中填写 `Closes #编号`、测试证据与回退步骤。仅推进部分工作时写 `Refs #编号`，保留未完成项。
4. 解决评审对话，必要时把最新 main 合入分支并重跑。合并后核对主分支运行和 Issue 状态。发布时从已验证的提交打新标签，保留旧标签和校验文件。

## GitHub 强制执行的规则

[main 规则集](https://github.com/nicedream18/LLMAPI/rules/29688192)要求通过 PR，分支跟上 main，解决评审对话，且下列三个 GitHub Actions 检查全部成功。禁止强推和删除 main，未配置绕过者。当前只有一名有写权限的维护者，要求批准数为 0。增加独立维护者后可评估改为至少 1 人批准，并复查工作流文件的所有权。

| 必需检查 | 阻断条件 | 证据 |
|---|---|---|
| Baseline | 桌面三个版本号不一致、缺少任一锁文件、受限文件名入库、修改或删除 v0.4.5 已有 SQL、校验脚本测试失败 | [基线脚本](scripts/check_baseline.py) 和 [反例测试](scripts/test_baseline.py) |
| Desktop and Web | 冻结安装失败，桌面或 Web 管理端的 TypeScript 检查或 Vite 构建失败 | [工作流](.github/workflows/gates.yml) |
| Rust regression | rustfmt、锁定依赖编译或定向回归失败，或六个指定用例缺少通过记录 | [提交边界](src-tauri/src/core/stream_supervisor.rs) 和 [模拟上游测试](src-tauri/src/rollout_integration_tests.rs) |

议题关联、提交命名和回退说明依靠维护者核对。文件名检查无法检测任意代码中的密钥。定向回归不代表全量覆盖率或真实供应商验收。修改检查名称须同步更新规则集，防止 GitHub 一直等待不存在的检查。

## 本地复查

在仓库根目录运行。使用完整 Git 历史、Python 3.11+、Node 22、pnpm 11.17.0 和安装 rustfmt 的 Rust stable。Linux 系统依赖见工作流。基线脚本检查 Git 暂存区，请先暂存要提交的文件。

```bash
python3 scripts/check_baseline.py
python3 -B -m unittest discover -s scripts -p test_baseline.py
pnpm install --frozen-lockfile
pnpm build
pnpm --filter llmapi-web build
cd src-tauri
cargo fmt --all -- --check
cargo test --locked --lib -- core:: stream_failover security_quota_exceeded_zero_upstream stream_commit_barrier_zero_second_upstream_calls routing_g1_timeout_then_g2_success
```

发布候选版另跑 `cargo test --locked --tests`，按平台检查安装包、启动响应、版本号和 SHA-256。若出现回归，从最新 main 创建回退分支，通过 `git revert` 和 PR 撤销有问题的提交。回退合并提交前核对主线父提交。已发布的数据库迁移保留原文，另加修复迁移，先在副本上验证恢复。

## 查验当前状态

```bash
git log --graph --decorate --oneline --all -20
gh api repos/nicedream18/LLMAPI/rules/branches/main
gh pr view 2 --json state,mergeStateStatus,mergedAt,mergeCommit
gh pr checks 2
```

规则集属于 GitHub 仓库设置，单独克隆源码不会复制它。若实际规则发生变化，以接口返回值为准。
