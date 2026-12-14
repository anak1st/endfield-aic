//! `aic-server` 命令行启动入口。

use std::net::SocketAddr;
use std::path::PathBuf;

use aic_server::{AppState, build_router_with_web};
use clap::Parser;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

/// 终末地集成工业（AIC）薄 HTTP 服务参数。
#[derive(Debug, Parser)]
#[command(name = "aic-server", about = "终末地集成工业只读领域数据接口服务")]
struct Args {
    /// 监听地址。
    #[arg(long, default_value = "127.0.0.1")]
    host: String,
    /// 监听端口。
    #[arg(long, default_value_t = 3001)]
    port: u16,
    /// 可读写数据根目录（默认当前目录 `.`，蓝图位于 `<data-dir>/blueprints`）。
    #[arg(long, default_value = ".")]
    data_dir: PathBuf,
    /// 可选：随包只读默认资源目录（传入后支持通过接口恢复覆盖本地内置数据）。
    #[arg(long)]
    bundled_dir: Option<PathBuf>,
    /// 可选：前端构建产物目录（传入后由本服务同时托管静态页面，如 `web/dist`）。
    #[arg(long)]
    web_dir: Option<PathBuf>,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("aic_server=info,tower_http=info")),
        )
        .init();

    let args = Args::parse();
    let addr: SocketAddr = match format!("{}:{}", args.host, args.port).parse() {
        Ok(addr) => addr,
        Err(err) => {
            tracing::error!("监听地址格式非法（{}:{}）：{err}", args.host, args.port);
            std::process::exit(1);
        }
    };

    let app = build_router_with_web(
        AppState::with_bundled_dir(args.data_dir.clone(), args.bundled_dir.clone()),
        args.web_dir.clone(),
    );

    let listener = match TcpListener::bind(addr).await {
        Ok(listener) => listener,
        Err(err) => {
            tracing::error!("绑定监听地址 {addr} 失败：{err}");
            std::process::exit(1);
        }
    };
    tracing::info!(
        "aic-server 已启动：http://{addr}（数据目录：{}，静态目录：{}）",
        args.data_dir.display(),
        args.web_dir
            .as_ref()
            .map_or_else(|| "未启用".to_string(), |p| p.display().to_string())
    );

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .expect("HTTP 服务运行异常");
}

/// 监听 Ctrl+C 退出信号以实现优雅停机。
async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
    tracing::info!("收到中断信号，正在停止 aic-server...");
}
