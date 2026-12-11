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
    /// 地区蓝图根目录（默认读取当前工作区 `blueprints`）。
    #[arg(long, default_value = "blueprints")]
    blueprints_dir: PathBuf,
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
    let addr: SocketAddr = format!("{}:{}", args.host, args.port)
        .parse()
        .expect("监听地址格式非法");

    let app = build_router_with_web(
        AppState {
            blueprints_dir: args.blueprints_dir.clone(),
        },
        args.web_dir.clone(),
    );

    let listener = TcpListener::bind(addr)
        .await
        .expect("绑定 TCP 监听端口失败");
    tracing::info!(
        "aic-server 已启动：http://{addr}（蓝图目录：{}，静态目录：{}）",
        args.blueprints_dir.display(),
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
