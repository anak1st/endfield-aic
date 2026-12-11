//! 终末地集成工业（AIC）独立桌面交付壳（Tauri 2）。
//!
//! 运行机制：
//! 1. 解析随包内置只读资源目录（`blueprints/` 与 `web_dist/`），开发运行自动回退到仓库源码路径；
//! 2. 初始化当前操作系统的标准用户数据目录（`saves/`、`blueprints/`、`textures/`）；
//! 3. 在进程内绑定 `127.0.0.1:0` 随机空闲端口并启动 `aic-server`（同时提供 `/api/*` 与静态前端）；
//! 4. 打开指向该本地服务地址的原生窗口，应用关闭时进程内服务随主进程一并干净退出。

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::fs;
use std::net::TcpListener as StdTcpListener;
use std::path::{Path, PathBuf};

use aic_server::{AppState, build_router_with_web};
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

/// 优先定位打包后的内置只读资源目录；开发运行时回退至仓库源码路径。
fn resolve_bundled_dir(
    resource_dir: Option<&Path>,
    bundled_sub: &str,
    dev_fallback_sub: &str,
) -> PathBuf {
    if let Some(res) = resource_dir {
        let candidate = res.join(bundled_sub);
        if candidate.is_dir() {
            return candidate;
        }
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(dev_fallback_sub)
}

/// 初始化当前操作系统标准应用数据目录下的可写子目录，供后续用户存档、自定义蓝图与贴图包使用。
fn ensure_user_data_dirs(app_data_dir: &Path) {
    for sub in ["saves", "blueprints", "textures"] {
        let dir = app_data_dir.join(sub);
        if let Err(err) = fs::create_dir_all(&dir) {
            tracing::warn!("创建用户数据子目录失败（{}）：{err}", dir.display());
        }
    }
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
            let blueprints_dir =
                resolve_bundled_dir(resource_dir.as_deref(), "blueprints", "blueprints");
            let web_dir = resolve_bundled_dir(resource_dir.as_deref(), "web_dist", "web/dist");

            if let Ok(app_data_dir) = app.path().app_data_dir() {
                ensure_user_data_dirs(&app_data_dir);
                tracing::info!("用户数据目录：{}", app_data_dir.display());
            }

            // 同步绑定本机随机空闲端口，消除端口冲突与异步启动竞态。
            let std_listener = StdTcpListener::bind("127.0.0.1:0")?;
            std_listener.set_nonblocking(true)?;
            let addr = std_listener.local_addr()?;

            tracing::info!(
                "桌面端进程内服务已就绪：http://{addr}（蓝图：{}，前端：{}）",
                blueprints_dir.display(),
                web_dir.display()
            );

            let router = build_router_with_web(AppState { blueprints_dir }, Some(web_dir));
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
                .min_inner_size(960.0, 640.0)
                .center()
                .build()?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("启动 Endfield AIC 桌面端失败");
}
