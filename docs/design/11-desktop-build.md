# 桌面壳、构建与交付

---

## 一、桌面壳（`desktop/`）

`desktop` 是独立的 Cargo 工作区和 Tauri 2 应用（包名 `endfield-aic-desktop`，`identifier = io.endfield.aic`），不进入根工作区，避免把平台依赖带入核心库。

### 启动步骤（`desktop/src/main.rs`）

1. 解析 `data_dir`：优先生效环境变量 `AIC_DATA_DIR`；`tauri::is_dev()` 为真时用仓库根目录；安装态用系统 `app.path().app_data_dir()`；都没有时回退仓库根。
2. 创建 `data_dir/blueprints/user`（失败只告警）。
3. 安装态下若拿到 Tauri `resource_dir`，调用 `aic_server::routes::data::sync_bundled_to_data_dir(resource_dir, data_dir)`，把随包 `blueprints/builtin` 覆盖写入数据目录（不改 `blueprints/user`）。
4. 解析静态前端目录 `web_dir`：开发态用 `repo/web/dist`；安装态优先 `resource_dir/web_dist`，其次 `repo/web/dist`。
5. 用 `std::net::TcpListener::bind("127.0.0.1:0")` 同步绑定随机空闲端口；转为 nonblocking 后交给 Tokio `TcpListener::from_std`，消除固定端口冲突与启动竞态。
6. `build_router_with_web(AppState::with_bundled_dir(data_dir, bundled_dir).with_quit_handler(app_handle.exit(0)), Some(web_dir))`，在 Tauri 异步运行时启动 `axum::serve`。
7. 打开指向 `http://127.0.0.1:<port>` 的窗口（`tauri.conf.json` 配置 `frontendDist=../web/dist`；窗口由 Rust 代码创建）。退出应用时进程内 server 随进程结束。
8. 日志：`tracing_subscriber`，默认过滤器 `endfield_aic_desktop=info,aic_server=info`。

桌面壳的 `on_quit` 回调由前端 `POST /api/app/quit` 触发：`close_session` 后延迟 60ms 调用 `app_handle.exit(0)`；若是 web 模式（无回调）则只返回 `{closing:false, mode:"web"}`。

### Tauri 打包配置（`desktop/tauri.conf.json`）

- `productName = "Endfield AIC"`、`identifier = "io.endfield.aic"`。
- `externalBin = ["bin/aic-cli", "bin/aic-server"]`：由 `desktop-stage` 搬运 Release 产物并加平台后缀（如 `-aarch64-apple-darwin`）。
- `resources`：`../blueprints/builtin` → `blueprints/builtin`；`../web/dist` → `web_dist`。
- `app.windows = []`：窗口在 Rust 中创建；CSP 当前为 `null`（TODO 中有明确 CSP 待办）。
- 图标在 `desktop/icons/`；`capabilities/default.json` 为 Tauri 权限配置。
- 安装包构建通过 `desktop/package.json` 的 `tauri build`（`pnpm build`）。

---

## 二、数据目录与可执行文件的分工

- **开发态网页版**：`just server` 默认以当前目录（仓库根）为 `data_dir` 并监听 `127.0.0.1:3001`；`just web` 启动 Vite dev server，浏览器访问由其代理。`saves/`、`blueprints/` 留在仓库根（`saves/` 被 `.gitignore`）。
- **开发态桌面**：`just desktop-dev` → `web-build` + `desktop-stage` + `pnpm tauri dev --release`。`data_dir` 默认仓库根；随机端口。
- **安装态桌面**：`data_dir` 为系统应用数据目录；启动时随包内置蓝图覆盖到 `<data_dir>/blueprints/builtin`，用户数据在 `<data_dir>/blueprints/user` 和 `<data_dir>/saves`。
- **CLI**：`aic-cli` 独立执行，不读写 `saves/`；`sim`/`bp` 面向蓝图与 `RegionSave` JSON 文件。`data export` 是唯一会写 `web/src/generated/` 的 CLI 操作（`--check` 只比不写）。

用户内容（存档、用户蓝图、保存历史）从不由构建流程清理。`just clean` 只清理编译产物与构建目录，不删 `saves/`、`blueprints/user`、`web/public/fonts`。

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
- 内置蓝图改动与蓝图的合法结构通过 `blueprints/builtin/*.json` 与测试维护；`just check` 不要求重新执行 `bp check`。

---

## 五、提交前检查与环境

- Rust 工具链由 `rust-toolchain.toml` 固定；`just check` 使用 Debug 构建跑 clippy/test，web 用 pnpm，desktop clippy 独立工作区。
- 提交格式按 `AGENTS.md`：Conventional Commits + 中文标题 + 空行说明；新增/修改逻辑须通过严格 Clippy 与相关测试。
- 前端没有单独的单元测试入口之外的后端模拟；涉及前端或桌面壳改动必须跑 `just check`，而不是只跑 `cargo test`。
- 桌面打包需要已安装 Tauri 依赖（`desktop/node_modules`、Rust Tauri 工具链）；`just setup` 不下载字体，也不自动执行打包发布。
