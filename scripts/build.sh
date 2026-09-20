#!/usr/bin/env bash
# 构建 WASM 包并同步到 www/pkg，供静态服务器（serve.sh）直接加载。
#
# 用法：  ./scripts/build.sh [传给 wasm-pack 的额外参数]
# 默认构建 release 版到根目录 pkg/，再同步实体副本到 www/pkg。

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${ROOT}"

# 1) 构建到根目录 pkg/（wasm-pack 默认输出位置）。
wasm-pack build --target web --release "$@"

# 2) 同步到 www/pkg。
#    www 是静态服务器根目录，gpu.js 里 import "../pkg/..." 解析为 www/pkg。
DEST="${ROOT}/www/pkg"
# 历史上 www/pkg 可能是指向 ../pkg 的软链：先移除，避免同步时写回源目录。
[ -L "${DEST}" ] && rm -f "${DEST}"
mkdir -p "${DEST}"
rsync -a --delete "${ROOT}/pkg/" "${DEST}/"

echo "✅ 已构建并同步到 www/pkg（删除该目录会导致页面加载失败，请勿手动删除）"
