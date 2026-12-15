set windows-shell := ["pwsh.exe", "-NoLogo", "-Command"]

# 跨平台 Python 解释器名（Windows 默认 python，类 Unix 默认 python3）
python := if os_family() == "windows" { "python" } else { "python3" }

# 默认按声明顺序列出全部任务
[private]
default:
    @just --list --unsorted

# ==================== 环境准备 ====================

# 首次准备：安装 web/ 与 desktop/ 的前端依赖并下载字体
[group('环境准备')]
setup: install fonts

# 安装 web/ 与 desktop/ 的前端依赖
[group('环境准备')]
install: install-web install-desktop

# 从 aic-data 生成前端静态游戏目录（web/src/generated）
[group('环境准备')]
catalog:
    cargo run -q -p aic-cli -- data export --out web/src/generated

# 下载或刷新自托管字体（MiSans + JetBrains Mono，已存在时跳过；--force 强制刷新）
[group('环境准备')]
fonts *args:
    {{ python }} scripts/fetch_fonts.py {{ args }}

# ==================== 开发运行 ====================

# 启动本地 HTTP 接口服务（默认 127.0.0.1:3001）
[group('开发运行')]
server *args:
    cargo run -p aic-server -- {{ args }}

# 启动前端开发服务器（另开终端运行 just server）
[group('开发运行')]
web: fonts catalog
    cd web && pnpm dev

# 启动桌面端开发窗口（前端构建 + 二进制搬运 + Tauri Dev）
[group('开发运行')]
desktop-dev: web-build desktop-stage
    cd desktop && pnpm dev

# 运行 aic-cli（例：just cli data items 电池、just cli bp check "blueprints/builtin/wuling_*.json"）
[group('开发运行')]
cli *args:
    cargo run -p aic-cli -- {{ args }}

# 以 Release 运行 aic-cli（长时仿真与批量校验更快）
[group('开发运行')]
cli-release *args:
    cargo run --release -p aic-cli -- {{ args }}

# ==================== 检查与格式化 ====================

# 统一格式化 Rust 代码（工作区 + 桌面壳）与 justfile
[group('检查与格式化')]
fmt:
    cargo fmt --all
    cargo fmt --manifest-path desktop/Cargo.toml
    just --fmt

# 提交前检查：格式、Clippy、测试、桌面壳与前端检查及构建
[group('检查与格式化')]
check: fmt-check clippy test desktop-check web-check web-build

# Rust 工作区 Clippy 静态检查（零告警）
[group('检查与格式化')]
clippy:
    cargo clippy --workspace --all-targets -- -D warnings

# 运行工作区全部单元与集成测试
[group('检查与格式化')]
test:
    cargo test --workspace

# 前端类型检查、ESLint 与单元测试
[group('检查与格式化')]
web-check: catalog
    cd web && pnpm typecheck && pnpm lint && pnpm test

# 桌面壳 Clippy 检查（独立工作区）
[group('检查与格式化')]
desktop-check:
    cargo clippy --manifest-path desktop/Cargo.toml --all-targets -- -D warnings

# 校验前端静态目录是否与游戏数据一致（不写入文件）
[group('检查与格式化')]
catalog-check:
    cargo run -q -p aic-cli -- data export --out web/src/generated --check

# ==================== 构建产物 ====================

# 构建前端静态产物（web/dist）
[group('构建产物')]
web-build: fonts catalog
    cd web && pnpm build

# 正式打包三端安装包（前端构建 + Release 二进制搬运 + Tauri Build）
[group('构建产物')]
desktop-build: web-build desktop-stage-release
    cd desktop && pnpm build

# ==================== 维护 ====================

# 下载或更新 refs/ 外部参考仓库（不入 Git；--update 更新，--only <名> 只处理其一）
[group('维护')]
fetch-refs *args:
    {{ python }} scripts/fetch_refs.py {{ args }}

# ==================== 内部步骤（不在 just --list 中显示） ====================

# 安装 web/ 前端依赖
[private]
install-web:
    cd web && pnpm install

# 安装 desktop/ 桌面壳依赖
[private]
install-desktop:
    cd desktop && pnpm install

# 格式检查（check 使用，只报差异不修改）
[private]
fmt-check:
    cargo fmt --all -- --check
    cargo fmt --manifest-path desktop/Cargo.toml -- --check
    just --fmt --check

# Debug 编译随附可执行文件（aic-cli + aic-server）
[private]
build-bins:
    cargo build -p aic-cli -p aic-server

# Release 编译随附可执行文件（aic-cli + aic-server）
[private]
build-bins-release:
    cargo build --release -p aic-cli -p aic-server

# 搬运 Debug 版可执行文件至 desktop/bin/（供 Tauri externalBin 使用）
[private]
desktop-stage: build-bins
    node desktop/scripts/stage-bin.mjs --debug

# 搬运 Release 版可执行文件至 desktop/bin/（供 Tauri externalBin 使用）
[private]
desktop-stage-release: build-bins-release
    node desktop/scripts/stage-bin.mjs --release
