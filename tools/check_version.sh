#!/usr/bin/env bash
# Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
# SPDX-License-Identifier: Apache-2.0
# Repository: https://github.com/zhongxinxuhk/scientific-computing-platform
#
# 版本一致性校验。规范：根目录 VERSION 是发布版本的唯一标记。
#
# 校验以下三处与 VERSION 完全一致：
#   1. Cargo.toml 的 [workspace.package] version（Rust 编译期 APP_VERSION 来源）
#   2. apps/frontend/package.json 的 version
#   3. apps/desktop/src-tauri/tauri.conf.json 的 version（安装包与更新比对依据）
#
# 用法：
#   tools/check_version.sh           # 只校验
#   tools/check_version.sh --fix     # 用 VERSION 覆盖另外三处

set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 2

MODE='check'
case "${1:-}" in
  --fix) MODE='fix' ;;
  '') ;;
  *)
    echo "未知参数：${1}（仅支持 --fix）" >&2
    exit 2
    ;;
esac

if [ ! -f VERSION ]; then
  echo "缺少 VERSION 文件（内容应为形如 0.1.0 的语义化版本）"
  exit 1
fi

WANT="$(tr -d '[:space:]' < VERSION)"
if [ -z "$WANT" ]; then
  echo "VERSION 为空"
  exit 1
fi

CARGO_TOML='Cargo.toml'
FRONTEND_PKG='apps/frontend/package.json'
TAURI_CONF='apps/desktop/src-tauri/tauri.conf.json'

cargo_version() {
  awk '/^\[workspace\.package\]/{f=1;next} /^\[/{f=0} f && $1=="version"{gsub(/[" ]/,"",$3);print $3;exit}' "$CARGO_TOML"
}

json_version() {
  grep -m1 '"version"' "$1" | sed 's/.*"version"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/'
}

problems=0

check_one() {
  local label="$1" actual="$2" file="$3"
  if [ -z "$actual" ]; then
    echo "  ✗ ${label}：无法从 ${file} 读出版本"
    problems=$((problems + 1))
    return
  fi
  if [ "$actual" != "$WANT" ]; then
    echo "  ✗ ${label}：VERSION=${WANT}，${file}=${actual}"
    problems=$((problems + 1))
    return
  fi
  echo "  ✓ ${label}：${actual}"
}

echo "== 版本一致性（VERSION = ${WANT}）"

if [ "$MODE" = 'fix' ]; then
  # 只改 version 行，不动其他字段
  python3 - "$WANT" "$CARGO_TOML" "$FRONTEND_PKG" "$TAURI_CONF" <<'PY'
import re, sys, pathlib

version, cargo, pkg, conf = sys.argv[1:5]

cargo_path = pathlib.Path(cargo)
text = cargo_path.read_text(encoding='utf-8')
text = re.sub(r'(?ms)(\[workspace\.package\].*?^version\s*=\s*")[^"]*(")',
              lambda m: m.group(1) + version + m.group(2), text, count=1)
cargo_path.write_text(text, encoding='utf-8')

for path in (pkg, conf):
    p = pathlib.Path(path)
    if not p.exists():
        continue
    body = p.read_text(encoding='utf-8')
    body = re.sub(r'("version"\s*:\s*")[^"]*(")', lambda m: m.group(1) + version + m.group(2), body, count=1)
    p.write_text(body, encoding='utf-8')
print("  已写回三处版本声明")
PY
fi

check_one 'Cargo workspace' "$(cargo_version)" "$CARGO_TOML"

for file in "$FRONTEND_PKG" "$TAURI_CONF"; do
  if [ -f "$file" ]; then
    check_one "JSON" "$(json_version "$file")" "$file"
  else
    echo "  - 跳过（尚未创建）：$file"
  fi
done

echo "----"
if [ "$problems" -gt 0 ]; then
  echo "版本不一致：${problems} 处。修复：tools/check_version.sh --fix"
  exit 1
fi
echo "版本一致：${WANT}"
exit 0
