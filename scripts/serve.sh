#!/usr/bin/env bash
# 启动测试页静态服务器，并在命令行关闭 / Ctrl+C 时自动终止。
#
# 用法：  ./scripts/serve.sh [端口]
# 默认端口 8080。

set -euo pipefail

PORT="${1:-8080}"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)/www"

# 退出（含 SIGINT/SIGTERM/SIGHUP，即终端关闭）时杀掉本进程组的所有子进程。
cleanup() {
  trap - EXIT INT TERM HUP
  kill 0 2>/dev/null || true
}
trap cleanup EXIT INT TERM HUP

# 若端口被占用，先释放（清理上一次的残留）。
if lsof -ti "tcp:${PORT}" >/dev/null 2>&1; then
  echo "端口 ${PORT} 被占用，正在释放…"
  lsof -ti "tcp:${PORT}" | xargs kill 2>/dev/null || true
  sleep 0.5
fi

echo "服务目录: ${ROOT}"
echo "访问地址: http://localhost:${PORT}"
echo "按 Ctrl+C 或关闭此终端即可自动停止服务。"

# 前台运行：终端关闭会发送 SIGHUP，触发上面的 cleanup。
cd "${ROOT}"
exec python3 -m http.server "${PORT}"
