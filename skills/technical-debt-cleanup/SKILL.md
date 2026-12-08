---
name: technical-debt-cleanup
description: Use when debt must be paid down deliberately — inventories debt, ranks by blast radius, and pays it in small verifiable commits instead of one giant rewrite.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 技术债清理 / Technical Debt Cleanup

## 硬规则

1. **先盘点再动手**。产出清单：位置、类型、影响面、修复成本、是否阻塞后续里程碑。
2. **按爆炸半径排序**：数据正确性 > 安全 > 架构错位 > 可读性 > 风格。
3. **一次清一类**。不要在同一提交里既改架构又改命名。
4. **每个清理项都必须有验证手段**（测试、门禁、性能数字），否则无法证明清掉了。
5. **禁止"大重写"**。大重写会同时引入新旧两套缺陷。
6. **拒绝伪债**：不是所有不喜欢的代码都是技术债。只有"现在改比以后改贵"的才算。
7. **清理完更新 README 与 ADR**，否则下一任维护者会把同样的债再欠一遍。

## 债务清单模板

```markdown
| # | 位置 | 类型 | 影响 | 成本 | 优先级 |
|---|---|---|---|---|---|
| 1 | apps/desktop 声明未使用的 scp-domain | 死依赖 | 编译慢、误导 | 低 | P0 |
| 2 | 0001_init 只建 app_meta | 刻意留白（非遗债） | - | - | 不做 |
```

## 检查清单

- [ ] 有书面清单
- [ ] 按爆炸半径排序
- [ ] 每项有验证方式
- [ ] 单提交单主题
- [ ] README/ADR 已同步

## 验证

```bash
cargo check --workspace 2>&1 | grep -E "unused|never"
bash tools/check_headers.sh && bash tools/check_docs.sh
cargo test --workspace
```

## 本项目已记录的债

| 债务 | 状态 |
|---|---|
| 桌面壳未接 Tauri 窗口 | 计划中（M0 收尾） |
| 凭证存储 `scp-security` 未实现 | 计划中（M0） |
| 前端脚手架缺失，CI frontend job 空转 | 计划中（M0） |
