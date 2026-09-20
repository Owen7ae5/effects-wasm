#!/usr/bin/env bash
# 一键开发：按需构建 WASM，再启动 www 静态服务器。
#
# 用法：  ./scripts/dev.sh [端口]
# www/pkg 缺失，或 src/、Cargo.toml 比已构建的 wasm 新时，先执行 build.sh；
# 否则跳过构建直接起服务。默认端口 8080。

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
WASM="${ROOT}/www/pkg/effects_wasm_bg.wasm"

if [ ! -f "${WASM}" ] || \
   [ -n "$(find "${ROOT}/src" -name '*.rs' -newer "${WASM}" -print -quit)" ] || \
   [ "${ROOT}/Cargo.toml" -nt "${WASM}" ] || \
   [ "${ROOT}/Cargo.lock" -nt "${WASM}" ]; then
  "${ROOT}/scripts/build.sh"
else
  echo "pkg 已是最新，跳过构建。"
fi

exec "${ROOT}/scripts/serve.sh" "$@"
