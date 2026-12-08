---
name: pdf-document-processing
description: Use when parsing PDFs or extracting evidence — enforces bounded concurrency, explicit failure classification, and page/section anchoring for every extracted value.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# PDF 与全文处理 / PDF Processing

## 硬规则

1. **解析必须 `spawn_blocking`**，并设并发上限（可配，默认 ≤ 2×CPU）。
2. **失败必须可诊断**，分三类：
   - `NoTextLayer`（扫描件，需 OCR）
   - `LowQuality`（文本层乱码/断字严重）
   - `Corrupted`（文件损坏/加密）
   **禁止静默返回空字符串**。
3. **每段提取必须带定位**：页码 + 段落/字符偏移，供人工核对。
4. **文件按内容寻址**：SHA-256 命名，天然去重且可校验。
5. **不修改用户原文件**；只读，产物写应用数据目录。
6. **必须处理取消**：大批量解析中途取消不留下半成品。
7. **版权合规**：只处理开放许可或用户合法授权的全文。
8. **不承诺 100% 还原**（架构文档 1.2 节），解析质量必须可视化呈现。

## 处理链路

```text
导入 PDF → sha256 → 存入文件库
   → 文本层检测 → 有则抽取，无则标 NoTextLayer
   → 分页分段（页码 + 偏移）
   → 结构识别（标题/摘要/方法/结果/表格）
   → 供提取与证据锚点使用
```

## 检查清单

- [ ] `spawn_blocking` + 并发上限
- [ ] 三类失败显式
- [ ] 提取值带页码/偏移
- [ ] 内容寻址存储
- [ ] 可取消
- [ ] 原文件未改动

## 验证

```bash
cargo test -p scp-document
ls -lh "$SCP_DATA_DIR/objects" 2>/dev/null | head
```

## 反例

```rust
// 反例：失败返回空串，用户以为没数据
let text = extract(&path).unwrap_or_default();

// 正例：分类失败
match extract(&path) {
    Ok(t) if t.trim().is_empty() => Err(PdfError::NoTextLayer),
    Ok(t) => Ok(t),
    Err(e) => Err(PdfError::from(e)),
}
```
