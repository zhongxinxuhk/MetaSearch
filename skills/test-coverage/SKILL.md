---
name: test-coverage
description: Use when adding a module or judging whether tests are enough — defines required layers per crate and forbids coverage theatre.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 测试覆盖 / Test Coverage

## 每层最低要求

| 层 | 必测内容 |
|---|---|
| `scp-domain` | 所有状态迁移（合法 + 非法）、所有 ID 解析失败路径 |
| `scp-db-sqlite` | 迁移幂等、元信息读写覆盖、健康检查失败分支 |
| `scp-kernel` | 首次启动 / 二次启动、目录创建失败、健康聚合 |
| `scp-application` | 每个用例的正常路径 + 至少一个错误路径，DTO 可序列化 |
| `metastats-*` | golden tests 必须覆盖：零事件、单研究、缺失 SD、全同质、完全异质 |
| 前端 | 关键交互与错误态；不追求覆盖率数字 |

## 硬规则

1. **覆盖率数字不是目标**。80% 覆盖率但没测错误分支等于没测。
2. **每个 `Result` 分支至少一条用例**。
3. **禁止 `#[ignore]` 掉失败测试**。修测试就是修缺陷。
4. **禁止为了让测试过而放宽断言**。
5. **测试不许依赖真实网络 / 真实用户目录 / 真实凭证**；用 `tempfile` + fixture。
6. **一个测试只验一个行为**，名字写清"什么条件下得到什么结果"。
7. **测试代码也受注释规范约束**：断言前的注释说明"为什么这个值是对的"。

## 检查清单

- [ ] 新增公开函数有单测
- [ ] 错误分支有覆盖
- [ ] 无被忽略的失败测试
- [ ] 断言未被放宽
- [ ] 无外部依赖

## 验证

```bash
cargo test --workspace
cargo test --workspace -- --nocapture 2>&1 | grep -c "test result: ok"
# 可选覆盖率（需安装 cargo-llvm-cov）
cargo llvm-cov --workspace --summary-only 2>/dev/null
```
