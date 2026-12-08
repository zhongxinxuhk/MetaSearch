---
name: regression-testing
description: Use after fixing any bug — requires a test that fails before the fix and passes after, kept permanently as the guard.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 回归测试 / Regression Testing

## 硬规则

1. **先红后绿**。修复前必须有一次运行失败的记录（贴输出），否则不知道测的是不是那个 bug。
2. **测试名描述缺陷**：`rejects_garbage`、`second_boot_reuses_install_id`，不写 `test1`。
3. **回归测试永久保留**，不因"以后不会再犯"而删除。
4. **统计类回归用 golden 文件**：输入快照 + 期望输出 + `algorithm_version`。
5. **性能回归用基准**，不靠感觉。
6. **升级依赖后跑全量**，第三方行为变化是最常见的回归来源。
7. **修复提交必须同时含测试与修复**，分开提交等于没护栏。

## 检查清单

- [ ] 有失败→通过的记录
- [ ] 测试名描述缺陷
- [ ] 测试进入常规 `cargo test`
- [ ] 统计相关有 golden 文件
- [ ] 提交同时含测试与修复

## 验证

```bash
# 修复前
git stash && cargo test -p <crate> <test_name>   # 期望 FAILED
git stash pop
# 修复后
cargo test -p <crate> <test_name>               # 期望 ok
cargo test --workspace
```

## 本项目已建立的回归护栏

| 缺陷/风险 | 护栏 |
|---|---|
| 二次启动生成新 `install_id` | `scp-kernel::tests::second_boot_reuses_install_id` |
| 迁移重复执行破坏数据 | `scp-db-sqlite::tests::migrate_is_idempotent_and_meta_roundtrips` |
| 非法状态迁移被静默接受 | `scp-domain::lifecycle::tests::rejects_illegal_transition_and_keeps_state` |
| 死依赖悄悄回潮 | `[workspace.lints.cargo] unused_dependencies = "deny"` |
