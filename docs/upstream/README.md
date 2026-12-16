# 上游历史归档

2026-12-16 从 [fuzhengwei/WaLiAPI](https://github.com/fuzhengwei/WaLiAPI) 获取公开历史。上游使用 MIT 许可证，原版权信息见 [LICENSE](../../LICENSE)。历史贡献归原作者所有。上游主线及全部 797 个提交已通过标签独立归档，与 LLMAPI main 无共同提交。本次是一次性快照，不自动跟随上游，也不追溯改变 LLMAPI 既有版本的开发和审批记录。

| 内容 | 数量 | 在本仓库中如何查找 |
|---|---:|---|
| 不同提交 | 797 | [原始与归档哈希对照](commits.tsv)，含 145 个合并提交 |
| 上游主线 | 721 | [upstream-branches/main](https://github.com/nicedream18/LLMAPI/tree/upstream-branches/main)，包含在 797 个归档提交中 |
| 分支（归档标签） | 62 | 标签前缀 `upstream-branches/`，包含上游主线 |
| 标签 | 82 | 标签前缀 `upstream/`，与本项目发布标签分离 |
| PR 引用 | 117 | 标签 `upstream-pr/<编号>/head` 共 115 个，另有两个 GitHub 临时合并快照 `/merge` |
| 议题和评审 | 56 个 Issue、115 个 PR | [原始讨论与归档提交](reviews.md)，其中 92 个 PR 在上游已合并 |
| 发行记录 | 36 | [发布说明及附件入口](releases.md)，共 593 个附件，保留上游下载地址 |

数量有包含关系。主线以外的 76 个提交可通过归档引用访问，未把未合入上游主线的工作算作已合并功能。[全部 261 个引用对照](refs.tsv)可逐项核验。Issue、评论、审批、运行日志和发行附件仍在原项目，不复制身份、权限或项目密钥。归档中的旧工作流仅供历史查阅。

## 来源与完整性

- 上游主线原始提交为 [3fcc40f](https://github.com/fuzhengwei/WaLiAPI/commit/3fcc40f0afad2c2223cf90c59ab302a700df7388)，对应[归档提交 dec5952](https://github.com/nicedream18/LLMAPI/commit/dec595243ba7c9b17c1ee2d667bff7e5d76f4698)。
- 历史中的 Google OAuth 客户端 ID 与密钥已替换为占位符。627 个提交的哈希未变，另 170 个因内容或父哈希改变而重算，其中 37 个受影响提交移除了失效签名。原始签名请回上游核验。
- 已逐条比对作者、提交者、时间、提交说明和父提交顺序。保留历史原名及原文中的议题编号，编号含义以上游为准。历史快照不用于生产部署。
- LLMAPI [v0.4.5](https://github.com/nicedream18/LLMAPI/releases/tag/v0.4.5) 仍指向 [0e2bc5b](https://github.com/nicedream18/LLMAPI/commit/0e2bc5b)。接入上游前的开发基线 [1e3646b](https://github.com/nicedream18/LLMAPI/commit/1e3646bfc07b688a0c7fde335bcc7da992c3c854) 及其之前的本项目提交保持原样。

## 查阅方式

在完整克隆中运行下列命令。第一条日志只看本仓库主线，第二条显示归档的上游分支标签历史。需要对照评审时，最后一条可查看上游 PR 122 的源提交。

```bash
git fetch origin --tags
git log --first-parent --oneline origin/main
git log --graph --oneline refs/tags/upstream-branches/main
git show --stat refs/tags/upstream-pr/122/head
```
