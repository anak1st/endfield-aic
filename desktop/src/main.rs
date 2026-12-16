//! 终末地集成工业（AIC）独立桌面交付壳（Tauri 2）。
//!
//! 运行机制：
//! 1. 解析统一的可读写数据目录 `data_dir`：
//!    - 若设置环境变量 `AIC_DATA_DIR` 则优先使用；
//!    - 打包安装态使用当前操作系统的标准应用数据目录，并在每次启动时将随包默认数据直接覆盖写入；
//!    - 源码开发态直接回退使用仓库根目录；
//! 2. 在进程内绑定 `127.0.0.1:0` 随机空闲端口并启动 `aic-server`（同时提供 `/api/*` 与静态前端）；
//! 3. 打开指向该本地服务地址的原生窗口，应用关闭时进程内服务随主进程一并干净退出。

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::net::TcpListener as StdTcpListener;
use std::path::{Path, PathBuf};
use std::{env, fs};

use aic_server::routes::data::sync_bundled_to_data_dir;
use aic_server::{AppState, build_router_with_web};
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

/// 定位前端静态构建产物目录（开发态直读仓库 `web/dist`，安装态优先随包 `web_dist`）。
/// 开发态按 Tauri 的 dev 模式判断，`tauri dev --release` 同样使用仓库资源。
fn resolve_web_dir(resource_dir: Option<&Path>) -> PathBuf {
    let repo_web_dist = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../web/dist");
    if tauri::is_dev() {
        return repo_web_dist;
    }
    if let Some(res) = resource_dir {
        let bundled = res.join("web_dist");
        if bundled.is_dir() {
            return bundled;
        }
    }
    repo_web_dist
}

/// 解析数据根目录 `data_dir`，并在安装态每次启动时直接将随包内置数据覆盖写入。
fn resolve_data_dir(resource_dir: Option<&Path>, app_data_dir: Option<&Path>) -> PathBuf {
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");

    let data_dir = if let Some(override_dir) = env::var("AIC_DATA_DIR")
        .ok()
        .filter(|v| !v.trim().is_empty())
    {
        PathBuf::from(override_dir)
    } else if tauri::is_dev() {
        repo_root
    } else if let Some(dir) = app_data_dir {
        dir.to_path_buf()
    } else {
        repo_root
    };

    if let Err(err) = fs::create_dir_all(data_dir.join("blueprints/user")) {
        tracing::warn!(
            "创建用户蓝图目录失败（{}）：{err}",
            data_dir.join("blueprints/user").display()
        );
    }

    if !tauri::is_dev()
        && let Some(res_dir) = resource_dir
        && let Err(err) = sync_bundled_to_data_dir(res_dir, &data_dir)
    {
        tracing::warn!(
            "覆盖同步随包默认数据至数据目录失败（{} -> {}）：{err}",
            res_dir.display(),
            data_dir.display()
        );
    }

    data_dir
}

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("endfield_aic_desktop=info,aic_server=info")),
        )
        .init();

    tauri::Builder::default()
        .setup(|app| {
            let resource_dir = app.path().resource_dir().ok();
            let app_data_dir = app.path().app_data_dir().ok();
            let data_dir = resolve_data_dir(resource_dir.as_deref(), app_data_dir.as_deref());
            let web_dir = resolve_web_dir(resource_dir.as_deref());
            let bundled_dir = if !tauri::is_dev() {
                resource_dir.clone()
            } else {
                None
            };

            // 同步绑定本机随机空闲端口，消除端口冲突与异步启动竞态。
            let std_listener = StdTcpListener::bind("127.0.0.1:0")?;
            std_listener.set_nonblocking(true)?;
            let addr = std_listener.local_addr()?;

            tracing::info!(
                "桌面端进程内服务已就绪：http://{addr}（数据目录：{}，前端：{}）",
                data_dir.display(),
                web_dir.display()
            );

            let app_handle = app.handle().clone();
            let router = build_router_with_web(
                AppState::with_bundled_dir(data_dir, bundled_dir).with_quit_handler(move || {
                    app_handle.exit(0);
                }),
                Some(web_dir),
            );
            tauri::async_runtime::spawn(async move {
                match TcpListener::from_std(std_listener) {
                    Ok(listener) => {
                        if let Err(err) = axum::serve(listener, router).await {
                            tracing::error!("进程内 aic-server 异常退出：{err}");
                        }
                    }
                    Err(err) => {
                        tracing::error!("转换异步 TCP 监听器失败：{err}");
                    }
                }
            });

            let url = format!("http://{addr}/")
                .parse()
                .expect("本地回环 URL 必为合法地址");
            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url))
                .title("ENDFIELD AIC // 集成工业检视终端")
                .inner_size(1440.0, 900.0)
                .min_inner_size(1024.0, 640.0)
                // 小屏上默认尺寸可能超过工作区，先收缩到可用范围内再居中。
                .prevent_overflow()
                .center()
                .build()?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("启动 Endfield AIC 桌面端失败");
}
