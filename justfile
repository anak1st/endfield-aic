set windows-shell := ["pwsh.exe", "-NoLogo", "-Command"]

python := if os_family() == "windows" { "python" } else { "python3" }

# 默认列出全部可用任务
default:
  @just --list

# ==================== Rust 核心工作区 ====================

# 快速语法与类型检查
check:
  cargo check --workspace

# 严格 Clippy 静态检查（零告警）
clippy:
  cargo clippy --workspace --all-targets -- -D warnings

# 运行全部工作区单元与集成测试
test:
  cargo test --workspace

# 运行命令行工具（例：just cli data items）
cli *args:
  cargo run -p aic-cli -- {{args}}

# 启动本地 HTTP 领域接口服务（例：just server --port 3001）
server *args:
  cargo run -p aic-server -- {{args}}

# Debug 编译随附可执行文件（aic-cli + aic-server）
build-bins:
  cargo build -p aic-cli -p aic-server

# Release 编译随附可执行文件（aic-cli + aic-server）
build-bins-release:
  cargo build --release -p aic-cli -p aic-server

# ==================== 外部参考与静态素材 ====================

# 下载或更新外部参考仓库至 refs/（不入 Git）
fetch-refs *args:
  {{python}} scripts/fetch_refs.py {{args}}

# 从 refs/ 提取建筑参考俯视图至 web/public/assets/topdown/reference/
extract-assets *args:
  {{python}} scripts/extract_assets.py {{args}}

# 下载或刷新自托管字体（Noto Sans SC / Rajdhani）
fonts:
  {{python}} scripts/fetch_fonts.py

# 一键下载参考仓库并提取建筑参考俯视图
setup-assets: fetch-refs extract-assets

# ==================== Web 前端（web/） ====================

# 启动前端开发服务器（配合 just server 使用）
web: fonts
  cd web && pnpm dev

# 前端 TypeScript 类型检查
web-typecheck:
  cd web && pnpm typecheck

# 前端 ESLint 静态检查
web-lint:
  cd web && pnpm lint

# 前端纯函数单元测试（Vitest）
web-test:
  cd web && pnpm test

# 构建前端生产静态产物（web/dist）
web-build: fonts
  cd web && pnpm build

# ==================== 独立桌面壳（desktop/） ====================

# 搬运 Debug 版可执行文件至 desktop/bin/（供 Tauri externalBin 使用）
desktop-stage: build-bins
  node desktop/scripts/stage-bin.mjs --debug

# 搬运 Release 版可执行文件至 desktop/bin/（供 Tauri externalBin 使用）
desktop-stage-release: build-bins-release
  node desktop/scripts/stage-bin.mjs --release

# 桌面壳 Rust 编译与 Clippy 检查
desktop-check:
  cargo clippy --manifest-path desktop/Cargo.toml --all-targets -- -D warnings

# 由 cuprium_bright_cube 原画生成 Windows ICO 与 Linux hicolor PNG 图标（需 Pillow）
icons:
  {{python}} scripts/make_icons.py

# 编排开发态完整流水线并启动桌面窗口（前端构建 + 二进制编译搬运 + Tauri Dev）
desktop-dev: web-build desktop-stage
  cd desktop && pnpm dev

# 编排正式打包流水线并产出跨平台安装包（前端构建 + Release 二进制编译搬运 + Tauri Build）
desktop-build: web-build desktop-stage-release
  cd desktop && pnpm build

# ==================== 全仓统一门禁 ====================

# 提交前全仓校验（Rust Clippy/Test + 桌面壳检查 + 前端类型检查与构建）
check-all: clippy test desktop-check web-typecheck web-lint web-test web-build
