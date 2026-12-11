# Endfield AIC Desktop（独立交付壳）

`desktop/` 是独立于主 Rust 工作区的最终桌面交付壳（基于 Tauri 2），将 **进程内 `aic-server` + `web/dist` 前端 + 随附 `aic` CLI** 封装为单安装包产品。

- **隔离边界**：根目录 `Cargo.toml` 已通过 `exclude = ["desktop"]` 隔离，主仓库 `cargo test --workspace` 与 `cargo clippy --workspace` 不受平台系统库依赖影响；日常前端开发与测试仍在浏览器中进行（`just server` + `just web`）。
- **零双轨前端**：启动时在进程内绑定 `127.0.0.1:0` 随机空闲端口运行 `aic-server` 并托管静态前端，窗口直接加载该回环地址，与浏览器版共用 100% 同一套 `/api/*`（及后续 `/ws/*`）接口。

---

## 一、各平台前置环境

| 平台 | 编译前置依赖 |
| :--- | :--- |
| **macOS** | Xcode Command Line Tools（`xcode-select --install`）、Rust、Node.js + pnpm |
| **Windows** | Visual Studio Build Tools（C++ 桌面工作负载）、WebView2（Windows 10/11 通常预装）、Rust、Node.js + pnpm |
| **Linux (Debian/Ubuntu)** | `sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev`、Rust、Node.js + pnpm |

首次使用前在 `web/` 与 `desktop/` 分别执行一次依赖安装：

```bash
cd web && pnpm install
cd ../desktop && pnpm install
```

---

## 二、测试运行与构建安装包

### 1. 本地桌面壳试运行（Debug，自动编译 `web/dist` + `aic-cli`）

```bash
just desktop-dev
# 等价于：cd desktop && pnpm dev
```

### 2. 构建正式安装包（Release，自动产出安装包并内置 `aic` CLI）

```bash
just desktop-build
# 等价于：cd desktop && pnpm build
```

### 3. 各平台产物位置与安装方法

构建产物统一位于 `desktop/target/release/bundle/`：

| 平台 | 产物路径 | 安装与启动方式 |
| :--- | :--- | :--- |
| **macOS** | `bundle/macos/Endfield AIC.app`<br>`bundle/dmg/Endfield AIC_*.dmg` | 打开 `.dmg` 将 `Endfield AIC.app` 拖入 `/Applications`；未签名构建首次启动若提示来源未知，右键「打开」或在终端执行 `xattr -cr "/Applications/Endfield AIC.app"` |
| **Windows** | `bundle/nsis/Endfield AIC_*_x64-setup.exe`<br>`bundle/msi/Endfield AIC_*_x64_en-US.msi` | 双击 `.exe`（NSIS，推荐，默认当前用户安装免管理员权限）或 `.msi` 向导安装 |
| **Linux** | `bundle/deb/endfield-aic_*.deb`<br>`bundle/rpm/endfield-aic-*.rpm`<br>`bundle/appimage/endfield-aic_*.AppImage` | Debian/Ubuntu：`sudo apt install ./endfield-aic_*.deb`<br>Fedora/RHEL：`sudo dnf install ./endfield-aic-*.rpm`<br>通用便携：`chmod +x *.AppImage && ./endfield-aic_*.AppImage` |

---

## 三、随附 `aic` CLI 与两类数据目录位置

应用标识符为 `io.endfield.aic`，严格区分**随包内置只读资源**与**用户可写数据目录**：

### 1. 随包内置只读资源与随附 `aic` CLI（安装目录，升级时覆盖，切勿手改）

| 平台 | 随附 `aic` CLI 位置 | 内置蓝图（`blueprints/`）与前端（`web_dist/`） |
| :--- | :--- | :--- |
| **macOS** | `Endfield AIC.app/Contents/MacOS/aic` | `Endfield AIC.app/Contents/Resources/{blueprints,web_dist}` |
| **Windows (NSIS)** | `%LOCALAPPDATA%\Endfield AIC\aic.exe` | `%LOCALAPPDATA%\Endfield AIC\{blueprints,web_dist}` |
| **Linux (.deb/.rpm)** | `/usr/bin/aic`（或应用二进制同级目录） | `/usr/lib/Endfield AIC/{blueprints,web_dist}` |

> macOS 终端可直接软链：`ln -sf "/Applications/Endfield AIC.app/Contents/MacOS/aic" /usr/local/bin/aic`；Windows 可将安装目录加入用户 `PATH`。

### 2. 用户可写数据目录（由 Tauri `app_data_dir` 自动创建，升级保留）

首次启动时会自动初始化 `saves/`（地区存档）、`blueprints/`（用户自定义蓝图）、`textures/`（本地贴图包）三个子目录：

| 平台 | 用户数据根目录（`app_data_dir`） |
| :--- | :--- |
| **macOS** | `~/Library/Application Support/io.endfield.aic/` |
| **Windows** | `%APPDATA%\io.endfield.aic\`（即 `C:\Users\<用户名>\AppData\Roaming\io.endfield.aic\`） |
| **Linux** | `$XDG_DATA_HOME/io.endfield.aic/`（默认 `~/.local/share/io.endfield.aic/`） |
