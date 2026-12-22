//! `aic-server` 命令行启动入口。

use std::fs;
use std::io::IsTerminal;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use aic_server::bundled_data::sync_bundled_to_data_dir;
use aic_server::config::AppConfig;
use aic_server::{AppState, build_router_with_web};
use clap::Parser;
use tokio::net::TcpListener;
use tokio::sync::Notify;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

/// 终末地集成工业（AIC）薄 HTTP 服务参数。
#[derive(Debug, Parser)]
#[command(name = "aic-server", about = "终末地集成工业本地 HTTP 与实时会话服务")]
struct Args {
    /// 监听地址。
    #[arg(long, default_value = "127.0.0.1")]
    host: String,
    /// 监听端口。
    #[arg(long, default_value_t = 3001)]
    port: u16,
    /// 可读写数据根目录（默认 `data`，蓝图位于 `<data-dir>/blueprints`，设置位于 `<data-dir>/config.json`）。
    #[arg(long, default_value = "data")]
    data_dir: PathBuf,
    /// 可选：随包只读默认资源目录（传入后支持通过接口恢复覆盖本地内置数据）。
    #[arg(long)]
    bundled_dir: Option<PathBuf>,
    /// 可选：前端构建产物目录（传入后由本服务同时托管静态页面，如 `web/dist`）。
    #[arg(long)]
    web_dir: Option<PathBuf>,
    /// 启用桌面宿主模式：允许 `/api/app/quit` 在保存并关闭会话后优雅停机。
    #[arg(long)]
    exit_on_quit: bool,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();
    let _log_guard = init_logging(&args.data_dir.join("logs"));
    ensure_config_file(&args.data_dir);
    let addr: SocketAddr = match format!("{}:{}", args.host, args.port).parse() {
        Ok(addr) => addr,
        Err(err) => {
            tracing::error!("监听地址格式非法（{}:{}）：{err}", args.host, args.port);
            std::process::exit(1);
        }
    };

    if let Some(bundled_dir) = args.bundled_dir.as_deref() {
        match sync_bundled_to_data_dir(bundled_dir, &args.data_dir) {
            Ok(written) => tracing::info!("已同步随包默认数据至数据目录：{written} 个文件"),
            Err(err) => tracing::warn!(
                "覆盖同步随包默认数据至数据目录失败（{} -> {}）：{err}",
                bundled_dir.display(),
                args.data_dir.display()
            ),
        }
    }

    let quit_signal = Arc::new(Notify::new());
    let app_state = AppState::with_bundled_dir(args.data_dir.clone(), args.bundled_dir.clone());
    let app_state = if args.exit_on_quit {
        app_state.with_quit_signal(Arc::clone(&quit_signal))
    } else {
        app_state
    };
    let app = build_router_with_web(app_state, args.web_dir.clone());

    let listener = match TcpListener::bind(addr).await {
        Ok(listener) => listener,
        Err(err) => {
            tracing::error!("绑定监听地址 {addr} 失败：{err}");
            std::process::exit(1);
        }
    };
    let bound_addr = listener.local_addr().unwrap_or(addr);
    tracing::info!(
        "aic-server 已启动：http://{bound_addr}（数据目录：{}，静态目录：{}）",
        args.data_dir.display(),
        args.web_dir
            .as_ref()
            .map_or_else(|| "未启用".to_string(), |p| p.display().to_string())
    );

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal(args.exit_on_quit, quit_signal))
        .await
        .expect("HTTP 服务运行异常");
}

/// 首次启动时写入默认配置文件；已有配置保持不变。
fn ensure_config_file(data_dir: &Path) {
    let path = data_dir.join("config.json");
    if path.exists() {
        return;
    }
    if let Err(err) = AppConfig::default().save(&path) {
        tracing::warn!("初始化配置文件失败（{}）：{err}", path.display());
    }
}

/// 初始化服务日志：终端 + `<data_dir>/logs/server.log.<日期>`，按天轮转并保留最近 7 个文件。
fn init_logging(log_dir: &Path) -> Option<WorkerGuard> {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("aic_server=info,tower_http=info"));
    if let Err(err) = fs::create_dir_all(log_dir) {
        eprintln!(
            "创建日志目录失败（{}）：{err}，仅输出到终端",
            log_dir.display()
        );
        tracing_subscriber::fmt()
            .with_env_filter(filter)
            .with_ansi(std::io::stdout().is_terminal())
            .init();
        return None;
    }
    let appender = tracing_appender::rolling::Builder::new()
        .rotation(tracing_appender::rolling::Rotation::DAILY)
        .filename_prefix("server.log")
        .max_log_files(7)
        .build(log_dir);
    match appender {
        Ok(appender) => {
            let (file_writer, guard) = tracing_appender::non_blocking(appender);
            tracing_subscriber::registry()
                .with(filter)
                .with(
                    tracing_subscriber::fmt::layer()
                        .with_writer(std::io::stdout)
                        .with_ansi(std::io::stdout().is_terminal()),
                )
                .with(
                    tracing_subscriber::fmt::layer()
                        .with_writer(file_writer)
                        .with_ansi(false),
                )
                .init();
            Some(guard)
        }
        Err(err) => {
            eprintln!(
                "初始化文件日志失败（{}）：{err}，仅输出到终端",
                log_dir.display()
            );
            tracing_subscriber::fmt()
                .with_env_filter(filter)
                .with_ansi(std::io::stdout().is_terminal())
                .init();
            None
        }
    }
}

/// 等待操作系统终止信号（Ctrl+C 与 Unix SIGTERM）。
async fn wait_os_terminate_signal() {
    #[cfg(unix)]
    {
        let mut sigterm =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).ok();
        tokio::select! {
            result = tokio::signal::ctrl_c() => {
                if let Err(err) = result {
                    tracing::warn!("监听中断信号失败：{err}");
                }
                tracing::info!("收到中断信号，正在停止 aic-server...");
            }
            _ = async {
                match sigterm.as_mut() {
                    Some(stream) => {
                        let _ = stream.recv().await;
                    }
                    None => std::future::pending::<()>().await,
                }
            } => {
                tracing::info!("收到 SIGTERM 信号，正在停止 aic-server...");
            }
        }
    }
    #[cfg(not(unix))]
    {
        if let Err(err) = tokio::signal::ctrl_c().await {
            tracing::warn!("监听中断信号失败：{err}");
        }
        tracing::info!("收到中断信号，正在停止 aic-server...");
    }
}

/// 监听系统终止信号与可选宿主退出信号以实现优雅停机；宿主退出时附带强制收尾兜底。
async fn shutdown_signal(exit_on_quit: bool, quit_signal: Arc<Notify>) {
    let mut quit_requested = false;
    if exit_on_quit {
        tokio::select! {
            _ = wait_os_terminate_signal() => {}
            _ = quit_signal.notified() => {
                quit_requested = true;
                tracing::info!("收到宿主退出信号，正在优雅停止 aic-server...");
            }
        }
    } else {
        wait_os_terminate_signal().await;
    }
    if quit_requested {
        tokio::spawn(async {
            tokio::time::sleep(Duration::from_secs(3)).await;
            tracing::warn!("优雅停机超时，强制结束 aic-server 进程");
            std::process::exit(0);
        });
    }
}
