<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# tools

## 1. 模块信息

| 项 | 内容 |
|---|---|
| 所属层 | 工程工具（非产品代码） |
| 责任 | 规范的可执行校验：文件头、模块 README、skill 索引、版本一致性 |
| 上游调用方 | 开发者、`.githooks/pre-commit`、CI |
| 下游依赖 | bash 3.2+、find/grep/mktemp（macOS 与 Linux 通用）、`check_version.sh --fix` 用 python3 写回 JSON/TOML |
| 状态 | M0 已落地 |

## 2. 组成结构

```text
tools/
├── check_headers.sh   文件头校验 / --fix 自动补头（AGENTS.md 第 3 章）
├── check_docs.sh      模块 README + skill 索引校验（AGENTS.md 第 20、21 章）
└── check_version.sh   VERSION 与 Cargo.toml / package.json / tauri.conf.json 一致性校验

根目录 VERSION 是发布版本的唯一标记；check_version.sh 的 --fix 会以它为准写回另外三处。
```

## 3. 架构设计

**用 bash 而不是 Python/Rust。** 这些脚本必须在任何机器上零依赖跑起来——
CI、同事的 Mac、干净容器。Python 版本差异和虚拟环境会让"规范校验"本身成为故障源。

**幂等 + 只补不改。** `--fix` 只对缺失头的文件插入头部，已有头一律不动，
重复执行不产生 diff。这样可以在 pre-commit 里安全地跑，也可以手动救急。

**校验逻辑与注释语法解耦。** `comment_prefix()` 按扩展名返回注释符（`//` / `--` / `#` / `html`），
新增语言只需加一行 case 分支，不用改主流程。

**跳过清单写死在 `find` 的 prune 里。** `.git`、`target`、`node_modules`、`dist`、`.idea`、`gen`、`vendor`
这些目录永远不参与校验，避免扫描构建产物拖慢提交。

## 4. 服务流程

```text
开发者改代码
   │
   ├─ git commit
   │    └─ .githooks/pre-commit
   │         ├─ tools/check_headers.sh       缺头 → 拒绝提交
   │         └─ cargo fmt --all -- --check   格式不符 → 拒绝提交
   │
   └─ push
        └─ CI: headers job
             ├─ tools/check_headers.sh
             ├─ test -f LICENSE && grep 'Apache License'
             └─ bash tools/check_docs.sh
```

`check_docs.sh` 的判定规则：

1. 找到所有含 `Cargo.toml` 的目录 + `migrations` / `tools` / `skills`。
2. 每个目录必须有 `README.md`，且含五个固定标题（模块信息 / 组成结构 / 架构设计 / 服务流程 / 边界与不做）。
3. 每个 `skills/<name>/SKILL.md` 必须存在，且 `<name>` 以反引号形式登记在 `skills/README.md`。

## 5. 边界与不做

- **不**承担业务逻辑，不生成产品代码。
- **不**自动修复 README 内容——文档要人写，只做缺失检测。
- **不**依赖网络。
- **不**在 `--fix` 时"顺手"格式化其他内容（不做自动排序、不改标点）。
