# 桌面壳、构建与交付

---

## 一、桌面壳（`desktop/`）

`desktop` 是独立的 Cargo 工作区和 Tauri 2 应用（包名 `endfield-aic-desktop`，`identifier = io.endfield.aic`），不进入根工作区，避免把平台依赖带入核心库。

### 启动步骤（`desktop/src/main.rs`）

1. 解析 `data_dir`：优先生效环境变量 `AIC_DATA_DIR`；`tauri::is_dev()` 为真时用仓库 `data/` 目录；否则用系统 `app.path().app_data_dir()`；都没有时回退仓库 `data/`。
2. 创建 `data_dir/blueprints/user`（失败只告警）。
3. 解析静态前端目录 `web_dir`：开发态用 `repo/web/dist`；非开发态只接受包含 `index.html` 的 `resource_dir/web_dist`，缺失时启动失败并提示，不再回退构建机仓库路径。
4. 解析 `bundled_dir`：开发态为 `None`；非开发态取 Tauri `resource_dir`。随包内置蓝图的启动覆盖由 `aic-server` 在收到 `--bundled-dir` 时执行，把 `blueprints/builtin` 覆盖写入 `data_dir` 的对应目录（不改 `blueprints/user`）。开发态不传该参数，因此不会覆盖仓库 `data/blueprints/builtin` 里的蓝图。
5. 绑定 `127.0.0.1:0` 取得一个空闲端口后立即释放，把端口号传给子进程；随后用 TCP 连接轮询等待就绪（15 秒超时，子进程提前退出则启动失败）。
6. 定位同目录的随包 `aic-server`（`current_exe()` 所在目录下的 `aic-server` / `aic-server.exe`），用 `std::process::Command` 以子进程启动，传入 `--host 127.0.0.1 --port <端口> --data-dir <data_dir> --web-dir <web_dir> --exit-on-quit`，非开发态再加 `--bundled-dir <bundled_dir>`。子进程继承 stdout/stderr；Windows 加 `CREATE_NO_WINDOW`。
7. 打开指向 `http://127.0.0.1:<port>` 的窗口（`tauri.conf.json` 配置 `frontendDist=../web/dist`；窗口由 Rust 代码创建）。
8. 生命周期：`ServerProcess` 状态持有 `Child`，监控线程每 100ms `try_wait` 一次；`aic-server` 正常退出时宿主 `app.exit(0)`，异常退出时 `app.exit(1)`。宿主收到 `RunEvent::Exit` 或状态 `Drop` 时 kill 并回收子进程；宿主主动停止后监控线程不再报告异常；窗口创建失败也会先回收子进程。
9. 日志：desktop 与 `aic-server` 都使用 `tracing` + `tracing_subscriber`，同时输出到终端与 `<data_dir>/logs/`：desktop 写 `desktop.log.<日期>`，`aic-server` 写 `server.log.<日期>`；两者按天轮转并各自保留最近 7 个文件。文件日志关闭 ANSI，终端日志按是否 TTY 决定 ANSI；`RUST_LOG` 可统一覆盖两者级别（默认 desktop 为 `endfield_aic_desktop=info`，server 为 `aic_server=info,tower_http=info`）。文件日志初始化失败时回退为仅终端输出。

桌面端不再直接依赖 `aic-server` crate（`desktop/Cargo.toml` 不含 `aic-server` path 依赖），窗口与 API 均由随包子进程提供；这也消除了 `aic-server` 在根工作区与 `desktop` 工作区各编译一次的问题。

退出流程：`aic-server --exit-on-quit` 在进程内绑定退出信号，`GET /api/app/capabilities` 返回 `{ can_quit: true }`。前端 `POST /api/app/quit` 后服务端先 `close_session`（保存成功才继续），延迟 60ms `notify_one` 触发优雅停机（3 秒兜底强制退出），桌面父进程监控到子进程退出后调用 `app.exit(0)`。纯前端浏览器模式不传 `--exit-on-quit`，`can_quit` 为 `false`：按钮置灰禁用，直接请求退出接口也会得到 403。

原生关窗也走同一条保存流程：Tauri 的 `CloseRequested` 先阻止关闭，宿主用 `reqwest::blocking` 调用 `POST /api/app/quit`；服务端保存并关闭会话成功后才退出，保存失败则用原生错误对话框显示原因并保持窗口。直接点窗口关闭按钮不再绕过页面内的保存确认。

启动失败（sidecar 不存在、就绪超时、子进程提前退出、随包前端入口缺失或主窗口创建失败）时，桌面壳记录错误并通过 `tauri-plugin-dialog` 弹出原生错误对话框；用户确认后以退出码 1 退出。

### 开发期更新边界

只有浏览器前端开发（`just web`，Vite dev server）提供热更新/HMR。桌面端不做 Rust 热更新，也不提供 sidecar 的自动重编译或自动替换：`aic-server` 是由根工作区预编译、经 `desktop-stage` 搬到 `desktop/bin/` 后随包按同目录启动的独立可执行文件。修改任何 Rust 代码（含 `crates/aic-server`）或前端代码后，都需要结束并重新执行 `just desktop-dev`；它会重新跑 `rust-build`、`catalog`、`web-build` 与 `desktop-stage`。桌面窗口加载的是 `web/dist` 生产构建，不连 Vite dev server。

### Tauri 打包配置（`desktop/tauri.conf.json`）

- `productName = "Endfield AIC"`、`identifier = "io.endfield.aic"`。
- `externalBin = ["bin/aic-cli", "bin/aic-server"]`：由 `desktop-stage` 搬运 Release 产物并加平台后缀（如 `-aarch64-apple-darwin`）。
- `resources`：`../data/blueprints/builtin` → `blueprints/builtin`；`../web/dist` → `web_dist`。
- `app.windows = []`：窗口在 Rust 中创建；CSP 当前为 `null`（TODO 中有明确 CSP 待办）。
- 图标在 `desktop/icons/`；`capabilities/default.json` 为 Tauri 权限配置。
- 安装包构建通过 `desktop/package.json` 的 `tauri build`（`pnpm build`）。
- 桌面壳依赖 `tauri-plugin-dialog`，仅用于启动失败时的原生错误对话框；前端未使用其命令接口。

---

## 二、数据目录与可执行文件的分工

`data_dir` 是服务唯一的可读写数据根：蓝图在 `<data_dir>/blueprints/{builtin,user}`，存档在 `<data_dir>/saves`，桌面端与服务端日志在 `<data_dir>/logs/`，应用级设置（当前为渲染帧率）在 `<data_dir>/config.json`。仓库开发态的 `data_dir` 是仓库根下的 `data/`。各入口的解析结果如下，其中桌面端各模式都优先采用环境变量 `AIC_DATA_DIR`：

| 入口 | `data_dir` | 随包内置数据启动覆盖 |
| :--- | :--- | :--- |
| `just server`（通常配 `just web` 浏览器使用） | **仓库 `data/` 目录**。`just` 在仓库根执行，`aic-server` 的 `--data-dir` 默认值为 `data`；需要换目录时显式传 `--data-dir <路径>`，该进程不读取 `AIC_DATA_DIR` | 不传 `--bundled-dir`，不覆盖 |
| `just desktop-dev`（源码开发态桌面窗口） | **仓库 `data/` 目录**。`tauri::is_dev()` 为真，`resolve_data_dir` 返回 `CARGO_MANIFEST_DIR/../data` | 不传 `--bundled-dir`，不覆盖（直接读仓库 `data/blueprints/builtin`） |
| `just desktop-build` 产物直接运行（`desktop/target/release/endfield-aic-desktop`，或直接打开 bundle 里的 `.app`） | **系统应用数据目录**。不是开发态，按 `app_data_dir()` 解析，与安装位置和当前工作目录无关 | 传 `resource_dir` 并覆盖同步 `blueprints/builtin` |
| `just desktop-build` 安装包安装后运行（dmg/msi 等安装到系统） | **系统应用数据目录**（与上一行同一个路径；标识符同为 `io.endfield.aic`） | 传安装包内的 `resource_dir` 并覆盖同步 `blueprints/builtin` |

系统应用数据目录：

| 平台 | 路径 |
| :--- | :--- |
| macOS | `~/Library/Application Support/io.endfield.aic/` |
| Windows | `%APPDATA%\io.endfield.aic\` |
| Linux | `$XDG_DATA_HOME/io.endfield.aic/`（默认 `~/.local/share/io.endfield.aic/`） |

说明：

- `just server` 与 `just desktop-dev` 指向同一个仓库 `data/` 目录，因此两者共享 `<repo>/data/saves`、`<repo>/data/blueprints/user`、`<repo>/data/logs` 与 `<repo>/data/config.json`，开发时切哪个入口都看到同一份数据。
- 日志也随 `data_dir` 走：`just server` 与 `just desktop-dev` 写仓库 `data/logs/`（由 `data/.gitignore` 忽略），打包产物与安装态写系统应用数据目录下的 `logs/`；日志文件不会进入用户数据迁移或清理流程。
- 打包产物无论“直接运行”还是“安装后运行”，`data_dir` 都是系统应用数据目录，二者不共享仓库根的数据。区别只在随包资源目录：从 cargo 产物目录直接运行可执行文件时 `resource_dir` 落到 `desktop/target/release`（构建时由 Tauri 复制了 `data/blueprints/builtin` 与 `web_dist`）；运行 `.app` 或安装后则是包内的 `Contents/Resources`（其他平台为对应的资源目录）。`data_dir` 不因此改变。
- 桌面端各模式都支持 `AIC_DATA_DIR` 覆盖 `data_dir`；打包态覆盖后，随包内置蓝图的启动同步仍会写入这个自定义目录的 `blueprints/builtin`。
- **安装态桌面**每次启动时随包内置蓝图覆盖到 `<data_dir>/blueprints/builtin`，用户数据在 `<data_dir>/blueprints/user` 和 `<data_dir>/saves`，不会被内置数据同步清理。
- **CLI**：`aic-cli` 独立执行，不读写 `saves/`；`sim`/`bp` 面向蓝图与 `RegionSave` JSON 文件。`data export` 是唯一会写 `web/src/generated/` 的 CLI 操作（`--check` 只比不写）。

用户内容（存档、用户蓝图、保存历史）从不由构建流程清理。`just clean` 只清理编译产物与构建目录，不删 `data/saves/`、`data/blueprints/user`、`web/public/fonts`。

---

## 三、`just` 任务

| 分组/任务 | 作用 |
| :--- | :--- |
| `just cli *args` / `cli-release` | 运行 `aic-cli`（Release 用于长仿/批校验） |
| `just server *args` | 启动 `aic-server` |
| `just rust-build` | 构建 Release 版 `aic-cli` + `aic-server` |
| `just catalog` | 先 `rust-build`，再 `aic-cli data export --out web/src/generated` |
| `just catalog-check` | 校验生成目录与数据源码一致，不写入 |
| `just clippy` | `cargo clippy --workspace --all-targets -- -D warnings` |
| `just test` | `cargo test --workspace` |
| `just install-web` / `web` / `web-check` / `web-build` | 安装依赖；启动 Vite（依赖 catalog）；类型检查+lint+Vitest；生产构建 |
| `just install-desktop` / `desktop-dev` / `desktop-build` | 安装 Tauri CLI；桌面开发；正式打包 |
| `just desktop-check` / `desktop-stage` | 桌面壳 Clippy；搬运 Release 二进制到 `desktop/bin` |
| `just setup` / `install` | 首次安装 web 与 desktop 依赖（字体可选） |
| `just fmt` / `fmt-check` | 格式化/检查 Rust 工作区、桌面壳与 justfile |
| `just check` | 提交门禁：`fmt-check clippy test web-check web-build desktop-check` |
| `just clean` | 清理编译产物和构建目录（不删依赖、字体、用户数据） |
| `just fonts` | 可选下载 MiSans/JetBrains Mono；不参与日常构建 |
| `just fetch-refs` | 维护 `refs/` 外部参考仓库；不参与构建 |

`just web`、`web-check`、`web-build` 都依赖 `catalog`，保证页面读取的静态数据与 `aic-data` 同步；直接 `pnpm build` 不会重新生成目录，这是开发时的前置约定。

---

## 四、字体与资源

- 字体是可选维护资源，`just fonts` 调用 `scripts/fetch_fonts.py`，写入 `web/public/fonts/`（`web/.gitignore` 忽略）。缺字体时前端使用系统回退字体；`just check` 在没有字体目录时也能通过（Vite 构建会给出运行时解析提示）。
- 官方图标/图片与字体等随仓库静态资源使用规则见 [../resources.md](../resources.md)。
- 内置蓝图改动与蓝图的合法结构通过 `data/blueprints/builtin/*.json` 与测试维护；`just check` 不要求重新执行 `bp check`。

---

## 五、提交前检查与环境

- 仓库当前不固定 Rust 工具链版本，使用本机已安装的 toolchain；`just check` 使用 Debug 构建跑 clippy/test，web 用 pnpm，desktop clippy 独立工作区。
- 提交格式按 `AGENTS.md`：Conventional Commits + 中文标题 + 空行说明；新增/修改逻辑须通过严格 Clippy 与相关测试。
- 前端没有单独的单元测试入口之外的后端模拟；涉及前端或桌面壳改动必须跑 `just check`，而不是只跑 `cargo test`。
- 桌面打包需要已安装 Tauri 依赖（`desktop/node_modules`、Rust Tauri 工具链）；`just setup` 不下载字体，也不自动执行打包发布。
