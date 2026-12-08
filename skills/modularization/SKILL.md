---
name: modularization
description: Use when a module or file grows beyond one clear responsibility — splits by change reason, not by technical layer.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 模块化 / Modularization

## 硬规则

1. **按"变更原因"拆，不按"文件类型"拆**。不要建 `models.rs` + `services.rs` + `utils.rs` 这种假模块。
2. **单文件 ≤ 500 行**，单函数 ≤ 40 行（AGENTS.md 6.5）。
3. **一个模块一个公开入口**：`lib.rs` 只做声明与 `pub use`，实现放在具名子模块。
4. **模块内部默认私有**，只导出外部真正需要的类型与函数。
5. **`mod.rs` 与同名文件二选一**，全项目统一用 `<name>.rs` + `<name>/` 形式。
6. **新目录必须同提交建 README**（AGENTS.md 第 20 章）。
7. **跨模块调用走公开 API**，禁止 `pub(crate)` 泛滥导致的隐式耦合。

## 检查清单

- [ ] 模块名能一句话说清职责
- [ ] 无 `utils.rs` / `common.rs` 垃圾桶模块
- [ ] `lib.rs` 无实现代码
- [ ] 导出面最小
- [ ] 新目录有 README

## 验证

```bash
find crates apps -name "*.rs" -exec wc -l {} + | sort -rn | head
grep -rn "pub(crate)" crates --include=*.rs | wc -l
bash tools/check_docs.sh
```

## 反例

```text
// 反例：按技术层拆
src/
├── models.rs      // 所有结构体
├── services.rs    // 所有业务逻辑
└── utils.rs       // 什么都往里塞
```

```text
// 正例：按领域拆
src/
├── ids.rs         // 标识
├── lifecycle.rs   // 生命周期状态机
└── error.rs       // 错误
```
