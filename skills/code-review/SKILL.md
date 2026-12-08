---
name: code-review
description: Use when reviewing a diff in this repository — project-specific checklist covering layering, statistics contracts, migrations, secrets, dead code, and comment quality.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 代码评审 / Code Review（本项目口径）

通用评审方法见上游 skill `code-reviewer`。本 skill 只列**本项目额外必须查的项**。

## 评审顺序

1. **层次**：改动是否落在正确 crate？有没有前端算统计、Tauri 命令写规则、domain 依赖 DB？
2. **契约**：改动了 DTO / 迁移 / 算法版本号吗？三者任一改动都要问"谁依赖它"。
3. **数据**：SQL 参数绑定？迁移只增不删？分析结果是否可复现？
4. **安全**：有没有明文凭证、敏感日志、无超时请求？
5. **卫生**：死代码、注释掉的代码、无理由 `allow`、无意义命名。
6. **文档**：模块 README 是否同步？注释是否解释"为什么"？

## 阻断级问题（直接打回）

- [ ] 修改了已发布的迁移文件
- [ ] 改了统计公式却没有 golden test 与 `algorithm_version` 递增
- [ ] 前端出现统计公式
- [ ] `unwrap()` / `panic!()` 进入生产路径
- [ ] 密钥、令牌进入代码或测试
- [ ] 未使用依赖 / `#[allow(dead_code)]` / 注释掉的代码块
- [ ] 新增文件缺文件头
- [ ] 声称完成但门禁未跑

## 建议级问题（可后续处理）

- 命名可更好（`util`、`data2`）
- 注释复述代码
- 函数偏长但结构清晰

## 评论写法

- 指出**问题 + 影响 + 建议改法**，不要只说"这里不好"。
- 引用具体行号与文件路径。
- 有争议时给依据（AGENTS.md 条款号 / 架构文档章节 / skill 名称）。

## 验证

```bash
git diff --stat origin/master...HEAD
cargo fmt --all -- --check && cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
bash tools/check_headers.sh && bash tools/check_docs.sh
```
