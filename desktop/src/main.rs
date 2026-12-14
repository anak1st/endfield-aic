//! 终末地集成工业（AIC）独立桌面交付壳（Tauri 2）。
//!
//! 运行机制：
//! 1. 解析统一的可读写数据目录 `data_dir`：
//!    - 若设置环境变量 `AIC_DATA_DIR` 则优先使用；
//!    - 打包安装态使用当前操作系统的标准应用数据目录（`app_data_dir`），并在首次启动时将随包默认蓝图拷贝入内；
//!    - 源码开发态直接回退使用仓库根目录；
//! 2. 在进程内绑定 `127.0.0.1:0` 随机空闲端口并启动 `aic-server`（同时提供 `/api/*` 与静态前端）；
//! 3. 打开指向该本地服务地址的原生窗口，应用关闭时进程内服务随主进程一并干净退出。

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::net::TcpListener as StdTcpListener;
use std::path::{Path, PathBuf};
use std::{env, fs, io};

use aic_server::{AppState, build_router_with_web};
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

/// 递归复制目录（仅在目标文件尚不存在时写入，避免覆盖用户已编辑的数据）。
fn seed_dir_if_missing(src: &Path, dst: &Path) -> io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        if src_path.is_dir() {
            seed_dir_if_missing(&src_path, &dst_path)?;
        } else if !dst_path.exists() {
            fs::copy(&src_path, &dst_path)?;
        }
    }
    Ok(())
}

/// 判断目录是否不存在或为空目录（兼容旧版曾预建空 `blueprints/` 目录的场景）。
fn is_missing_or_empty_dir(path: &Path) -> bool {
    match fs::read_dir(path) {
        Ok(mut entries) => entries.next().is_none(),
        Err(_) => true,
    }
}

/// 定位前端静态构建产物目录（开发态固定直读仓库 `web/dist`，安装态优先随包 `web_dist`）。
fn resolve_web_dir(resource_dir: Option<&Path>) -> PathBuf {
    let repo_web_dist = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../web/dist");
    if cfg!(debug_assertions) {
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

/// 解析统一的可读写数据根目录 `data_dir`，并在安装态首次启动（或目录为空）时初始化内置蓝图种子。
fn resolve_data_dir(resource_dir: Option<&Path>, app_data_dir: Option<&Path>) -> PathBuf {
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let bundled_blueprints = resource_dir
        .map(|r| r.join("blueprints"))
        .filter(|p| p.is_dir());

    let data_dir = if let Some(override_dir) = env::var("AIC_DATA_DIR")
        .ok()
        .filter(|v| !v.trim().is_empty())
    {
        PathBuf::from(override_dir)
    } else if cfg!(debug_assertions) {
        repo_root
    } else if let Some(dir) = app_data_dir {
        dir.to_path_buf()
    } else {
        repo_root
    };

    if let Err(err) = fs::create_dir_all(&data_dir) {
        tracing::warn!("创建数据目录失败（{}）：{err}", data_dir.display());
    }

    // 安装态首次启动（或目标 blueprints 为空目录）时，从随包默认资源初始化一份可写副本。
    if !cfg!(debug_assertions)
        && let Some(src_blueprints) = bundled_blueprints
    {
        let dst_blueprints = data_dir.join("blueprints");
        if is_missing_or_empty_dir(&dst_blueprints)
            && let Err(err) = seed_dir_if_missing(&src_blueprints, &dst_blueprints)
        {
            tracing::warn!(
                "初始化默认蓝图至数据目录失败（{} -> {}）：{err}",
                src_blueprints.display(),
                dst_blueprints.display()
            );
        }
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
            let bundled_dir = if !cfg!(debug_assertions) {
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

            let router = build_router_with_web(
                AppState::with_bundled_dir(data_dir, bundled_dir),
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
                .min_inner_size(960.0, 640.0)
                .center()
                .build()?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("启动 Endfield AIC 桌面端失败");
}
