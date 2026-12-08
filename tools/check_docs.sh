#!/usr/bin/env bash
# Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
# SPDX-License-Identifier: Apache-2.0
# Repository: https://github.com/zhongxinxuhk/scientific-computing-platform
#
# 模块文档与 skill 索引校验。规范见 AGENTS.md 第 20、21 章。
#
# 校验内容：
#   1. 每个 Rust 模块目录（含 Cargo.toml）与能力目录必须有 README.md；
#   2. README.md 必须含五段固定标题（模块信息 / 组成结构 / 架构设计 / 服务流程 / 边界与不做）；
#   3. skills/<name>/SKILL.md 必须存在，且 <name> 已登记在 skills/README.md。
#
# 用法：
#   tools/check_docs.sh

set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 2

REQUIRED_HEADINGS=(
  "## 1. 模块信息"
  "## 2. 组成结构"
  "## 3. 架构设计"
  "## 4. 服务流程"
  "## 5. 边界与不做"
)

problems=0

fail() {
  echo "  ✗ $1"
  problems=$((problems + 1))
}

# ---- 1. 模块目录清单 ----
module_dirs=()

while IFS= read -r manifest; do
  dir="$(dirname "$manifest")"
  # 根目录的 README 是项目入口页，不按模块 README 六段结构校验
  if [ "$dir" = "." ]; then
    continue
  fi
  module_dirs+=("$dir")
done < <(find . -name Cargo.toml -not -path "./target/*" -not -path "./.git/*" -not -path "*/node_modules/*" | sort)

for dir in migrations tools skills schemas docs/flows apps/frontend; do
  if [ -d "$dir" ]; then
    module_dirs+=("$dir")
  fi
done

echo "== 模块 README 校验（共 ${#module_dirs[@]} 个目录）"

for dir in "${module_dirs[@]}"; do
  rel="${dir#./}"
  readme="$rel/README.md"
  if [ ! -f "$readme" ]; then
    fail "缺少 README.md：$rel"
    continue
  fi
  for heading in "${REQUIRED_HEADINGS[@]}"; do
    if ! grep -qF "$heading" "$readme"; then
      fail "$readme 缺少章节：${heading#\#\# }"
    fi
  done
done

# ---- 2. skills 索引校验 ----
echo "== Skills 索引校验"

if [ ! -f "skills/README.md" ]; then
  fail "缺少 skills/README.md 索引"
else
  for skill_md in skills/*/SKILL.md; do
    [ -e "$skill_md" ] || continue
    name="$(basename "$(dirname "$skill_md")")"
    if ! grep -qF "\`$name\`" skills/README.md; then
      fail "skill 未登记在索引中：$name"
    fi
  done

  for skill_dir in skills/*/; do
    [ -d "$skill_dir" ] || continue
    name="$(basename "$skill_dir")"
    if [ ! -f "$skill_dir/SKILL.md" ]; then
      fail "skill 目录缺少 SKILL.md：$name"
    fi
  done
fi

echo "----"
if [ "$problems" -gt 0 ]; then
  echo "问题数：$problems"
  exit 1
fi
echo "模块文档与 skill 索引全部合规"
exit 0
