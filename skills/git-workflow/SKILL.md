---
name: git-workflow
description: Use for branching, commit messages, and history hygiene — enforces conventional commits, one-purpose commits, and no history rewriting on shared branches.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# Git 工作流 / Git Workflow

## 分支

- 默认分支 `master`（历史原因）。新分支从 `master` 切出：
  `feat/<milestone>-<topic>`、`fix/<topic>`、`docs/<topic>`、`refactor/<topic>`、`perf/<topic>`、`test/<topic>`、`chore/<topic>`。
- **禁止**从上一个功能分支再切新分支（会带进未合并的改动）。

## 提交信息

```
<type>(<scope>): <subject>

<body: 为什么这么改>
```

`type` ∈ `feat|fix|docs|style|refactor|perf|test|build|ci|chore|revert`。
`scope` 用 crate 名或目录，如 `scp-kernel`、`skills`、`ci`。

示例：

```
feat(scp-kernel): 接入启动装配与生命周期驱动

首次启动走 Install → FirstLaunch → InitSuccess，
重启复用 install_id 并从 Installed 恢复。
```

## 硬规则

1. **一个提交一件事**。格式化、重命名、功能改动三者分开。
2. **禁止 `--no-verify`**。钩子失败就修问题。
3. **禁止对共享分支 `push --force`**，禁止改写已推送历史。
4. **禁止提交**：`target/`、`node_modules/`、构建产物、密钥、`.env`、本地数据库。
5. **破坏性操作先说明影响面**（`reset --hard`、批量删除、批量重命名）。
6. **文件清理走回收站**，不用 `rm -rf` 一把梭。
7. **提交信息写"为什么"**，diff 已经能看"做了什么"。

## 常用

```bash
git switch -c feat/m0-tauri-shell master
git add -p                       # 分块暂存，避免混提交
git commit -m "feat(desktop): 接入 Tauri 窗口与命令注册"
git log --oneline -10
git diff --stat origin/master...HEAD
```

## 检查清单

- [ ] 分支从 `master` 切出
- [ ] 提交信息符合格式
- [ ] 无混提交
- [ ] 未提交敏感文件
- [ ] 未跳过钩子

## 验证

```bash
git status --short
git log --oneline -5
git diff --cached --stat
```
