set windows-shell := ["pwsh.exe", "-NoLogo", "-Command"]

# 禁止 Playwright 自动下载自带 Chromium，统一复用本机已安装的 Google Chrome
export PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD := "1"

# 跨平台 Python 解释器名（仅维护任务使用；Windows 默认 python，类 Unix 默认 python3）
python := if os_family() == "windows" { "python" } else { "python3" }

# 默认按声明顺序列出全部任务
[private]
default:
    @just --list --unsorted

# ==================== Rust（crates/） ====================

# 运行 aic-cli（例：just cli data items 电池、just cli bp check "data/blueprints/builtin/wuling_*.json"）
[group('Rust')]
cli *args:
    cargo run -p aic-cli -- {{ args }}

# 以 Release 运行 aic-cli（长时仿真与批量校验更快）
[group('Rust')]
cli-release *args:
    cargo run --release -p aic-cli -- {{ args }}

# 启动本地 HTTP 接口服务（默认 127.0.0.1:3001；data_dir 默认仓库根，纯前端模式不可结束应用）
[group('Rust')]
server *args:
    cargo run -p aic-server -- {{ args }}

# Release 构建上游可执行文件（aic-cli + aic-server），供 web 与 desktop 复用
[group('Rust')]
rust-build:
    cargo build --release -p aic-cli -p aic-server

# 从 aic-data 生成前端静态游戏目录（web/src/generated，复用 Release 构建产物）
[group('Rust')]
catalog: rust-build
    cargo run --release -q -p aic-cli -- data export --out web/src/generated

# 校验前端静态目录是否与游戏数据一致（不写入文件）
[group('Rust')]
catalog-check: rust-build
    cargo run --release -q -p aic-cli -- data export --out web/src/generated --check

# Rust 工作区 Clippy 静态检查（零告警）
[group('Rust')]
clippy:
    cargo clippy --workspace --all-targets -- -D warnings

# 运行工作区全部单元与集成测试
[group('Rust')]
test:
    cargo test --workspace

# ==================== Web（web/） ====================

# 安装 web/ 前端依赖
[group('Web')]
install-web:
    cd web && pnpm install

# 启动前端开发服务器（另开终端运行 just server）
[group('Web')]
web: catalog
    cd web && pnpm dev

# 前端类型检查、ESLint 与单元测试
[group('Web')]
web-check: catalog
    cd web && pnpm typecheck && pnpm lint && pnpm test

# 构建前端生产产物（web/dist，Vite production 模式）
[group('Web')]
web-build: catalog
    cd web && pnpm build

# 运行真实浏览器端到端测试（本机 Chrome + 隔离临时目录的真实 aic-server，不并入日常 check；可追加 Playwright 参数如 --headed）
[group('Web')]
e2e *args: web-build
    cd web && pnpm exec playwright test {{ args }}

# 弹窗实时观看四号谷地全区（4 座基地）空白存档逐件搭建动画测试（自适应屏幕，每步约 0.1 秒）
[group('Web')]
e2e-demo-valley: web-build
    cd web && AIC_STEP_DELAY_MS=100 pnpm exec playwright test e2e/valley-iv-build-demo.spec.ts --headed --workers=1

# ==================== Desktop（desktop/） ====================

# 安装 desktop/ 桌面壳依赖
[group('Desktop')]
install-desktop:
    cd desktop && pnpm install

# 启动桌面端开发窗口（web 生产构建 + Rust Release 产物 + Tauri Dev Release；data_dir 默认仓库根）
[group('Desktop')]
desktop-dev: web-build desktop-stage
    cd desktop && pnpm tauri dev --release

# 正式打包桌面安装包（web 生产构建 + Rust Release 产物 + Tauri Build；运行后 data_dir 为系统应用数据目录）
[group('Desktop')]
desktop-build: web-build desktop-stage
    cd desktop && pnpm build

# 桌面壳 Clippy 检查（独立工作区）
[group('Desktop')]
desktop-check: desktop-stage
    cargo clippy --manifest-path desktop/Cargo.toml --all-targets -- -D warnings

# ==================== Repository ====================

# 首次准备：安装 web/ 与 desktop/ 前端依赖（字体可选，需要时运行 just fonts）
[group('Repository')]
setup: install

# 安装 web/ 与 desktop/ 前端依赖
[group('Repository')]
install: install-web install-desktop

# 统一格式化 Rust 代码（工作区 + 桌面壳）与 justfile
[group('Repository')]
fmt:
    cargo fmt --all
    cargo fmt --manifest-path desktop/Cargo.toml
    just --fmt

# 提交前检查：格式、Clippy、测试、前端检查与构建、桌面壳检查
[group('Repository')]
check: fmt-check clippy test web-check web-build desktop-check

# 清理编译产物（Rust target、web/dist、desktop/bin；保留依赖与下载资源）
[group('Repository')]
[unix]
clean:
    cargo clean
    cargo clean --manifest-path desktop/Cargo.toml
    rm -rf web/dist
    rm -rf desktop/bin

# 清理编译产物（Rust target、web/dist、desktop/bin；保留依赖与下载资源）
[group('Repository')]
[windows]
clean:
    cargo clean
    cargo clean --manifest-path desktop/Cargo.toml
    Remove-Item -Recurse -Force -ErrorAction SilentlyContinue web/dist
    Remove-Item -Recurse -Force -ErrorAction SilentlyContinue desktop/bin

# ==================== Maintenance ====================

# 下载或更新 refs/ 外部参考仓库（不入 Git；--update 更新，--only <名> 只处理其一）
[group('Maintenance')]
fetch-refs *args:
    {{ python }} scripts/fetch_refs.py {{ args }}

# 可选：下载或刷新自托管字体（MiSans + JetBrains Mono，已存在时跳过；--force 强制刷新）
# 不属于日常构建链路；缺少字体时前端使用系统回退字体，仍可正常构建和运行。
[group('Maintenance')]
fonts *args:
    {{ python }} scripts/fetch_fonts.py {{ args }}

# ==================== 内部步骤（不在 just --list 中显示） ====================

# 格式检查（check 使用，只报差异不修改）
[private]
fmt-check:
    cargo fmt --all -- --check
    cargo fmt --manifest-path desktop/Cargo.toml -- --check
    just --fmt --check

# 搬运 Release 版可执行文件至 desktop/bin/（供 Tauri externalBin 使用）
[private]
desktop-stage: rust-build
    node desktop/scripts/stage-bin.mjs --release
