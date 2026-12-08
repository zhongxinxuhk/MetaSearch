<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# scp-export

## 1. 模块信息

| 项 | 内容 |
|---|---|
| 所属层 | 应用基础设施（导出） |
| 责任 | 把四表数据写成 xlsx 工作簿 |
| 上游调用方 | `scp-application`（唯一入口） |
| 下游依赖 | `scp-study`、`rust_xlsxwriter`、`thiserror` |
| 状态 | M1 已落地（四 sheet，表 2 两级表头） |
| 对应规范 | `docs/design/协作学习元分析_数据表与流程设计.md` 第 5 节 |

## 2. 组成结构

```text
crates/scp-export/
├── Cargo.toml
└── src/
    ├── lib.rs            重导出
    ├── error.rs          ExportError
    └── study_workbook.rs 四 sheet 写出
```

## 3. 架构设计

**导出格式对齐需求文档。** 表 1 渲染成原文的 9 列（样本数量合并为「实验组/对照组」），
表 2 保留两级表头。这样导出结果可以直接贴进论文附录，不需要二次整理。

**`rust_xlsxwriter` 0.9 的接口限制。** 该版本写值必须带 `&Format`，
且**没有**合并单元格与冻结窗格接口。因此表 2 的两级表头用
「第 0 行分组名 + 第 1 行细分列名」表达，不做单元格合并。

**数值按原值写出。** 不四舍五入、不做单位换算——导出文件是分析输入的镜像，
擅自改变精度会让「从导出文件复现分析」失败。

**空值写空单元格。** 不写 `0` 也不写 `N/A`：`0` 会被误读成真实测量值。

**文章 ID 映射成人可读引用。** 表 2 导出时用「作者（年份）」替换 `article_id`，
否则导出的表格没人看得懂。

## 4. 服务流程

```text
study_export_xlsx(project_id)
  → AppService 读四表
  → 落点：project.root_path/exports/；未绑定则用应用数据目录 exports/
  → 文件名：<项目标题>_<时间戳>.xlsx（标题清洗为安全文件名）
  → write_study_workbook
  → 返回路径给前端显示
```

四个 sheet：`检索记录`、`PRISMA计数`、`表1 纳入文献`、`表2 对比数据`。

## 5. 边界与不做

- **不**查库、不做业务判断（数据由调用方准备好传入）。
- **不**做 PDF / Word 导出（当前只 xlsx）。
- **不**覆盖已有文件而不提示——文件名带时间戳，天然避免覆盖。
- **不**把凭证、绝对路径写进工作簿。

## 6. 变更记录

| 日期 | 变更 |
|---|---|
| 2026-12-08 | M1 初版：四 sheet 工作簿 + 1 个写出测试 |
