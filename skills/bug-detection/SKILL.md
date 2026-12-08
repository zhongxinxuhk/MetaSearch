---
name: bug-detection
description: Use when hunting a defect or hardening a risky area — applies a reproducible-first workflow and a ranked list of failure patterns common to this codebase.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 缺陷排查 / Bug Detection

## 流程

1. **复现**：写出最小复现步骤或失败测试。不能复现就不改代码。
2. **定位**：二分注释 / `tracing::debug!` / `git bisect`，不要凭直觉改。
3. **解释**：用一句话说明根因。说不清就是还没找到。
4. **修复**：修根因，不打补丁。
5. **锁死**：加回归测试（见 `regression-testing`）。

## 本项目高频缺陷模式

| 模式 | 现象 | 检查点 |
|---|---|---|
| 浮点相等比较 | 统计结果偶发不等 | 用容差，禁止 `==` |
| 时区处理 | 时间偏移 8/10 小时 | 存 UTC，展示层转本地 |
| 迁移未重编译 | 改了 SQL 但行为没变 | `sqlx::migrate!` 是编译期嵌入 |
| 并发写竞争 | 偶发 `database is locked` | WAL + busy_timeout + 事务粒度 |
| 取消未处理 | 取消后残留部分文件 | 检查 `CancellationToken` |
| 路径拼接 | Windows 上路径错 | 用 `Path::join`，禁硬编码 `/` |
| 空集/单研究 | 统计 panic 或 NaN | 补极端用例 |
| 编码 | CSV 中文乱码 | 显式指定 UTF-8/GBK 探测 |

## 判定标准

一个缺陷算修好，必须同时满足：

- [ ] 有失败测试先红后绿，或等价的可复现验证
- [ ] 根因写在提交信息里
- [ ] 没有为绕开问题而放宽断言

## 验证

```bash
cargo test --workspace
cargo test --workspace -- --test-threads=1   # 排查并发相关
RUST_LOG=debug cargo run --bin scp-desktop
```
