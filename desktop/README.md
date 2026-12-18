# Endfield AIC Desktop（独立交付壳）

`desktop/` 是独立于主 Rust 工作区的最终桌面交付壳（基于 Tauri 2），将 **随包 `aic-server` 子进程 + `web/dist` 前端 + `aic-cli` / `aic-server` 可执行文件** 封装为单安装包产品。

- **隔离边界**：根目录 `Cargo.toml` 已通过 `exclude = ["desktop"]` 隔离，主仓库 `cargo test --workspace` 与 `cargo clippy --workspace` 不受平台系统库依赖影响；日常前端开发与测试仍在浏览器中进行（`just server` + `just web`）。
- **零双轨前端**：启动时以子进程方式拉起同目录随包的 `aic-server`（随机空闲端口）并托管静态前端，窗口直接加载该回环地址，与浏览器版共用 100% 同一套 `/api/*` HTTP 与 `/api/session/ws` WebSocket 接口。

---

## 一、各平台前置环境

| 平台 | 编译前置依赖 |
| :--- | :--- |
| **macOS** | Xcode Command Line Tools（`xcode-select --install`）、Rust、Node.js + pnpm |
| **Windows** | Visual Studio Build Tools（C++ 桌面工作负载）、WebView2（Windows 10/11 通常预装）、Rust、Node.js + pnpm |
| **Linux (Debian/Ubuntu)** | `sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev`、Rust、Node.js + pnpm |

首次使用前在仓库根目录准备依赖（等价于分别在 `web/` 与 `desktop/` 执行 `pnpm install`，并补齐前端字体）：

```bash
just setup
```

---

## 二、测试运行与构建安装包

### 1. 本地桌面壳试运行（由根 `justfile` 统一编排：构建 `web/dist` + Release 编译搬运 `aic-cli` / `aic-server` + 启动 `tauri dev --release`）

```bash
just desktop-dev
```

> 开发期热更新只指 `just web` 的 Vite HMR。桌面端不做 Rust 热更新：`aic-server` 是启动前构建并搬运到 `desktop/bin/` 的 sidecar；修改 Rust（包括 `crates/aic-server`）或前端代码后，请结束并重新执行 `just desktop-dev`。桌面窗口加载的是 `web/dist` 生产构建，不连 Vite dev server。

### 2. 构建正式安装包（由根 `justfile` 统一编排：构建 `web/dist` + Release 编译搬运 + 执行 `tauri build`）

```bash
just desktop-build
```

> 说明：`desktop/package.json` 仅负责调用 `tauri dev` / `tauri build`，`desktop/scripts/stage-bin.mjs` 仅负责跨平台搬运已编译好的 Release 二进制至 `desktop/bin/`，完整跨子包构建顺序统一由仓库根目录 `justfile` 编排。`desktop-dev` 与 `desktop-build` 均复用 `rust-build` 的 Release 可执行文件和 `web-build` 的生产产物，不会混用 debug 与 release。桌面壳不链接 `aic-server` 库，运行时通过 `current_exe()` 同目录找到随包 `aic-server` 并管理其生命周期；纯前端浏览器模式禁止结束应用，只有桌面宿主模式（服务启动带 `--exit-on-quit`）才启用“结束游戏”。

### 3. 各平台产物位置与安装方法

构建产物统一位于 `desktop/target/release/bundle/`：

| 平台 | 产物路径 | 安装与启动方式 |
| :--- | :--- | :--- |
| **macOS** | `bundle/macos/Endfield AIC.app`<br>`bundle/dmg/Endfield AIC_*.dmg` | 打开 `.dmg` 将 `Endfield AIC.app` 拖入 `/Applications`；未签名构建首次启动若提示来源未知，右键「打开」或在终端执行 `xattr -cr "/Applications/Endfield AIC.app"` |
| **Windows** | `bundle/nsis/Endfield AIC_*_x64-setup.exe`<br>`bundle/msi/Endfield AIC_*_x64_en-US.msi` | 双击 `.exe`（NSIS，推荐，默认当前用户安装免管理员权限）或 `.msi` 向导安装 |
| **Linux** | `bundle/deb/endfield-aic_*.deb`<br>`bundle/rpm/endfield-aic-*.rpm`<br>`bundle/appimage/endfield-aic_*.AppImage` | Debian/Ubuntu：`sudo apt install ./endfield-aic_*.deb`<br>Fedora/RHEL：`sudo dnf install ./endfield-aic-*.rpm`<br>通用便携：`chmod +x *.AppImage && ./endfield-aic_*.AppImage` |

---

## 三、随附可执行文件（`aic-cli` / `aic-server`）与统一数据目录（`data_dir`）

应用标识符为 `io.endfield.aic`。服务端与桌面端统一围绕**单一可读写数据根目录 `data_dir`** 工作：

### 1. 可读写数据目录 `data_dir`（所有蓝图与后续持久化数据统一读写此处）

`just server` 与桌面端各入口的 `data_dir` 实际结果如下：

| 入口 | `data_dir` | 随包内置蓝图启动覆盖 |
| :--- | :--- | :--- |
| `just server`（配 `just web` 浏览器） | 仓库 `data/` 目录（`--data-dir` 默认 `data`；可用 `--data-dir` 显式改） | 不传 `--bundled-dir`，不覆盖 |
| `just desktop-dev` | 仓库 `data/` 目录（`tauri::is_dev()` 为真） | 不传 `--bundled-dir`，不覆盖 |
| `just desktop-build` 产物直接运行（`desktop/target/release/endfield-aic-desktop`，或直接打开 bundle 内 `.app`） | 系统应用数据目录 | 传 `resource_dir`，启动时覆盖 `blueprints/builtin` |
| `just desktop-build` 安装后运行 | 系统应用数据目录（与上一行相同） | 传安装包内 `resource_dir`，启动时覆盖 `blueprints/builtin` |

- **系统应用数据目录**（安装态与打包产物直接运行共用，按标识符 `io.endfield.aic` 解析）：

| 平台 | 默认 `data_dir` 位置 |
| :--- | :--- |
| **macOS** | `~/Library/Application Support/io.endfield.aic/` |
| **Windows** | `%APPDATA%\io.endfield.aic\`（即 `C:\Users\<用户名>\AppData\Roaming\io.endfield.aic\`） |
| **Linux** | `$XDG_DATA_HOME/io.endfield.aic/`（默认 `~/.local/share/io.endfield.aic/`） |

- `just server` 与 `just desktop-dev` 共用仓库 `data/` 目录，因此共享 `<repo>/data/saves`、`<repo>/data/blueprints/user`、`<repo>/data/logs` 与 `<repo>/data/config.json`；打包产物与安装态使用系统应用数据目录，不共享仓库根数据。
- 桌面端与服务端日志都在 `<data_dir>/logs/`：`desktop.log.<日期>` 与 `server.log.<日期>`，按天轮转并各自保留最近 7 个文件（同时输出到终端）。应用级设置（当前为渲染帧率）保存在 `<data_dir>/config.json`。
- 打包态每次启动都把随安装包携带的默认数据覆盖写入 `blueprints/builtin/`（不做差异比对）；用户自建蓝图放在 `blueprints/user/`、存档在 `saves/`，不随覆盖清理。运行期间如需重新同步随包数据，可在「设置 → 蓝图数据」中点击「恢复内置蓝图」。
- 桌面端各模式都支持通过环境变量 `AIC_DATA_DIR` 覆盖 `data_dir`；打包态覆盖后，启动同步仍写入自定义目录的 `blueprints/builtin/`。`just server` 不读取该环境变量，用 `--data-dir` 指定。

### 2. 随附 `aic-cli` 与 `aic-server` 路径

安装包同时随附命令行工具 `aic-cli` 与独立 HTTP 服务 `aic-server`，保持与 crate 同名以便区分：

| 平台 | 随附 `aic-cli` 路径 | 随附 `aic-server` 路径 |
| :--- | :--- | :--- |
| **macOS** | `Endfield AIC.app/Contents/MacOS/aic-cli` | `Endfield AIC.app/Contents/MacOS/aic-server` |
| **Windows (NSIS)** | `%LOCALAPPDATA%\Endfield AIC\aic-cli.exe` | `%LOCALAPPDATA%\Endfield AIC\aic-server.exe` |
| **Linux (.deb/.rpm)** | `/usr/bin/aic-cli`（或应用二进制同级目录） | `/usr/bin/aic-server`（或应用二进制同级目录） |

> macOS 终端可直接软链至 PATH：
> `ln -sf "/Applications/Endfield AIC.app/Contents/MacOS/aic-cli" /usr/local/bin/aic-cli`
> `ln -sf "/Applications/Endfield AIC.app/Contents/MacOS/aic-server" /usr/local/bin/aic-server`
> Windows 可将安装目录加入用户 `PATH`。

---

## 四、应用图标维护

三端共用同一套视觉：**白色圆角底板 + 辉铜能量块**。成品图标已直接入库（`desktop/icons/`），打包与日常开发直接取用，不再依赖 Python 或 Pillow 之类的额外库。

图标属于设计资产而非构建产物，只有替换原画或调整构图时才需要重新导出，按下列规格覆盖同名文件即可（任意图像工具均可）：

| 产物 | 用途与说明 |
| :--- | :--- |
| `icon.ico` | Windows 可执行文件与窗口图标来源；内嵌从 16px 到 256px 的多档帧，覆盖标题栏、任务栏与资源管理器在不同缩放下的取用；小尺寸帧用位图格式、大尺寸帧用 PNG 压缩体积 |
| `16x16.png` ~ `256x256.png` / `128x128@2x.png` / `icon.png` | Linux hicolor 主题按尺寸取用（Tauri 按 PNG 实际尺寸安装到 `hicolor/{宽}x{高}/apps/`）；`icon.png` 放在 `bundle.icon` 首位，因为 Tauri 取列表里第一个 `.png` 作为 Unix 默认窗口图标 |
| `app-icon.png` | macOS 母版：1024×1024，底板约占画布 80.5%，四周保留留白网格（Apple 规范） |
| `icon.icns` | macOS 应用图标，由 `app-icon.png` 生成 |

平台差异说明：macOS 要求图标自带留白网格，而 Windows 任务栏、标题栏与资源管理器都按整块画布铺满渲染，因此 Windows/Linux 的底板贴满画布，小尺寸帧也不会退化成带灰色投影边距的白方块。需要一次性批量导出时可临时执行 `cd desktop && pnpm tauri icon`（Tauri CLI 已随桌面端安装）从 1024 母版生成，再覆盖回 `desktop/icons/`；其默认输出还包含 Android/iOS 与商店 Logo，按需取用即可，不必入库。替换图标后需重新打包安装，Windows 图标缓存不会立即刷新。
