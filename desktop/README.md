# Endfield AIC Desktop（独立交付壳）

`desktop/` 是独立于主 Rust 工作区的最终桌面交付壳（基于 Tauri 2），将 **进程内 `aic-server` + `web/dist` 前端 + 随附 `aic-cli` / `aic-server` 独立可执行文件** 封装为单安装包产品。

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

### 1. 本地桌面壳试运行（由根 `justfile` 统一编排：构建 `web/dist` + 编译并搬运 `aic-cli` / `aic-server` + 启动 `tauri dev`）

```bash
just desktop-dev
```

### 2. 构建正式安装包（由根 `justfile` 统一编排：构建 `web/dist` + Release 编译搬运 + 执行 `tauri build`）

```bash
just desktop-build
```

> 说明：`desktop/package.json` 仅负责调用 `tauri dev` / `tauri build`，`desktop/scripts/stage-binaries.mjs` 仅负责跨平台搬运已编译好的二进制至 `desktop/binaries/`，完整跨子包构建顺序统一由仓库根目录 `justfile` 编排。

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

- **打包安装运行**：默认使用各平台标准应用数据目录；首次启动时若目录下尚无 `blueprints/`，会自动将随安装包携带的默认蓝图拷贝一份进来作为初始可写数据（升级与重装不会覆盖已修改内容）；
- **开发源码运行**（`just desktop-dev`）：默认直接使用仓库根目录；
- **自定义覆写**：支持通过环境变量 `AIC_DATA_DIR` 指定任意可读写目录。

| 平台 | 默认 `data_dir` 位置（安装态） |
| :--- | :--- |
| **macOS** | `~/Library/Application Support/io.endfield.aic/` |
| **Windows** | `%APPDATA%\io.endfield.aic\`（即 `C:\Users\<用户名>\AppData\Roaming\io.endfield.aic\`） |
| **Linux** | `$XDG_DATA_HOME/io.endfield.aic/`（默认 `~/.local/share/io.endfield.aic/`） |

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

三端共用同一套视觉：**白色圆角底板 + 辉铜能量块**。生成好的图标已直接入库，只有替换原画或调整构图时才需要重新生成：

```bash
just icons      # 等价于 python3 scripts/make_icons.py，需先 pip install Pillow
```

脚本从 `web/public/assets/icons/items/cuprium_bright_cube.webp` 取立方体原画（保留原画柔和投影），按 macOS 母版的白底配方（竖向近白渐变 + 22.5% 圆角半径，对齐 Apple 824 网格的 185.4/824）重新绘制底板，再按各平台外壳的渲染方式分别产出：

| 产物 | 用途与说明 |
| :--- | :--- |
| `icon.ico` | Windows 可执行文件与窗口图标来源；16/20/24/32/40/48/64/96/128/256 共 10 帧，覆盖 100%~400% 缩放下的标题栏、任务栏与资源管理器；≤64px 用 32 位 BMP 帧（自带透明掩码）并做一次预乘空间轻锐化，128/256 用 PNG 帧压缩体积 |
| `16x16.png` ~ `256x256.png` / `128x128@2x.png` / `icon.png` | Linux hicolor 主题按尺寸取用（Tauri 按 PNG 实际尺寸安装到 `hicolor/{宽}x{高}/apps/`）；`icon.png` 放在 `bundle.icon` 首位，因为 Tauri 取列表里**第一个 `.png`** 作为 Unix 默认窗口图标，512px 的这份最合适 |
| `app-icon.png` / `icon.icns` | macOS 应用图标及其 1024 母版：已符合 Apple 规范（1024 画布、824 圆角底板、圆角半径 185.4），且为 1024 原生清晰度，脚本不再重采样 |

平台差异说明：macOS 要求图标自带 824/1024 的留白网格，而 Windows 任务栏、标题栏与资源管理器都按整块画布铺满渲染，因此 Windows/Linux 的底板贴满画布、立方体占底板 82%，小尺寸帧也不会退化成带灰色投影边距的白方块。重新生成后需重新打包安装，Windows 图标缓存不会立即刷新。
