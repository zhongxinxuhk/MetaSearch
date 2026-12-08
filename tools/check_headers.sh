#!/usr/bin/env bash
# Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
# SPDX-License-Identifier: Apache-2.0
# Repository: https://github.com/zhongxinxuhk/scientific-computing-platform
#
# 文件头校验 / 补齐工具。规范见 AGENTS.md 第 3 章。
#
# 用法：
#   tools/check_headers.sh          # 只校验，缺头即退出码 1（CI 用这个）
#   tools/check_headers.sh --fix    # 就地补头（只补缺失文件，不覆盖已有头）
#
# 设计约束：
#   - 兼容 macOS 自带 bash 3.2 与 GNU bash 5，不依赖 mapfile / 关联数组。
#   - 只处理「支持行注释」的文本源码；JSON 等不可注释格式按 AGENTS.md 3.3 走元数据字段。
#   - 幂等：已含三行头的文件不会被重复插入。

set -uo pipefail

COPYRIGHT='Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>'
SPDX='SPDX-License-Identifier: Apache-2.0'
REPO='Repository: https://github.com/zhongxinxuhk/scientific-computing-platform'

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

MODE='check'
for arg in "$@"; do
  case "$arg" in
    --fix) MODE='fix' ;;
    -h|--help)
      head -22 "${BASH_SOURCE[0]}"
      exit 0
      ;;
    *)
      echo "未知参数: ${arg}（仅支持 --fix / --help）" >&2
      exit 2
      ;;
  esac
done

# 输出注释前缀；空字符串表示该类型不纳入校验。
comment_prefix() {
  case "$1" in
    rs|ts|tsx|js|jsx|mjs|cjs|css|scss|less|sass|proto) echo '//' ;;
    sql) echo '--' ;;
    toml|yaml|yml|sh|bash|zsh|py|conf|ini|cfg) echo '#' ;;
    html|htm|svg|xml|vue) echo 'html' ;;
    *) echo '' ;;
  esac
}

has_header() {
  # 只在前 8 行内查找，避免正文误命中
  head -8 "$1" 2>/dev/null | grep -qF "$COPYRIGHT" \
    && head -8 "$1" 2>/dev/null | grep -qF "$SPDX" \
    && head -8 "$1" 2>/dev/null | grep -qF "$REPO"
}

emit_header() {
  case "$1" in
    '//') printf '// %s\n// %s\n// %s\n\n' "$COPYRIGHT" "$SPDX" "$REPO" ;;
    '--') printf -- '-- %s\n-- %s\n-- %s\n\n' "$COPYRIGHT" "$SPDX" "$REPO" ;;
    '#')  printf '# %s\n# %s\n# %s\n\n' "$COPYRIGHT" "$SPDX" "$REPO" ;;
    'html')
      printf '<!-- %s -->\n<!-- %s -->\n<!-- %s -->\n\n' "$COPYRIGHT" "$SPDX" "$REPO"
      ;;
  esac
}

missing=0
fixed=0
skipped=0

while IFS= read -r -d '' path; do
  rel="${path#"$ROOT"/}"
  base="$(basename "$path")"
  ext="${base##*.}"
  if [ "$ext" = "$base" ]; then
    ext=''
  fi

  # 生成物锁文件不加头（AGENTS.md 3.3）：它们由工具重写，加头会被下次 install 抹掉
  case "$base" in
    Cargo.lock|pnpm-lock.yaml|package-lock.json|yarn.lock|*.lock) continue ;;
  esac

  prefix="$(comment_prefix "$ext")"
  if [ -z "$prefix" ]; then
    continue
  fi

  # 本脚本自身与第三方目录不参与
  case "$rel" in
    tools/check_headers.sh) continue ;;
  esac

  if has_header "$path"; then
    skipped=$((skipped + 1))
    continue
  fi

  if [ "$MODE" = 'fix' ]; then
    tmp="$(mktemp "${TMPDIR:-/tmp}/hdr.XXXXXX")" || exit 2
    { emit_header "$prefix"; cat "$path"; } >"$tmp" && mv "$tmp" "$path"
    echo "已补头: $rel"
    fixed=$((fixed + 1))
  else
    echo "缺文件头: $rel"
    missing=$((missing + 1))
  fi
done < <(find "$ROOT" -type d \( -name .git -o -name target -o -name node_modules -o -name dist \
  -o -name build -o -name .pnpm-store -o -name coverage -o -name .idea -o -name gen \
  -o -name vendor \) -prune -o -type f -print0)

if [ "$MODE" = 'fix' ]; then
  echo "----"
  echo "补头: $fixed    已有头: $skipped"
  exit 0
fi

echo "----"
echo "缺文件头: $missing    已有头: $skipped"
if [ "$missing" -gt 0 ]; then
  echo "修复方式: tools/check_headers.sh --fix"
  exit 1
fi
exit 0
