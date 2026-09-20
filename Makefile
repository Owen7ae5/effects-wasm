.PHONY: help build serve dev test clean

help: ## 显示可用命令
	@grep -E '^[a-zA-Z_-]+:.*?## ' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*?## "}; {printf "  make %-6s %s\n", $$1, $$2}'

build: ## wasm-pack 构建并同步到 www/pkg
	./scripts/build.sh

serve: ## 启动 www 静态服务器（PORT=xxxx 改端口，默认 8080）
	./scripts/serve.sh $(PORT)

dev: ## 按需构建 + 启动服务器（PORT=xxxx 改端口）
	./scripts/dev.sh $(PORT)

test: ## wasm-pack 无头浏览器测试
	wasm-pack test --headless --firefox

clean: ## 清理 cargo 与 wasm 构建产物
	cargo clean
	rm -rf pkg www/pkg
