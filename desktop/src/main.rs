//! 终末地集成工业（AIC）独立桌面交付壳（Tauri 2）。
//!
//! 运行机制：
//! 1. 解析统一的可读写数据目录 `data_dir`：
//!    - 若设置环境变量 `AIC_DATA_DIR` 则优先使用；
//!    - 打包安装态使用当前操作系统的标准应用数据目录；
//!    - 源码开发态直接回退使用仓库 `data/` 目录；
//! 2. 以子进程方式启动同目录的随包 `aic-server`，由它提供 `/api/*`、WebSocket 与静态前端；
//! 3. 打开指向该本地服务地址的原生窗口；宿主退出时回收子进程，子进程退出时宿主随之退出。

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::io::{self, IsTerminal};
use std::net::{SocketAddr, TcpListener as StdTcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use std::{env, fs};

use tauri::{AppHandle, Manager, RunEvent, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

mod host_http;

/// 持有桌面端非阻塞文件日志的后台线程守卫，应用退出时释放以刷新日志。
struct LogGuard {
    /// 必须在整个应用生命周期内保持存活。
    _guard: Mutex<Option<WorkerGuard>>,
}

/// 桌面宿主持有的 `aic-server` 子进程句柄。
struct ServerProcess {
    /// 子进程句柄；宿主退出时用于终止与回收。
    child: Arc<Mutex<Child>>,
    /// 宿主是否已主动停止子进程，避免监控线程把正常回收报告为异常退出。
    stopping: Arc<AtomicBool>,
}

/// 原生关窗时向前端服务提交保存关闭请求所需的宿主状态。
struct DesktopHost {
    /// 当前 `aic-server` 的本地监听地址。
    addr: SocketAddr,
    /// 是否已有一次关窗保存流程在等待服务响应。
    quit_in_flight: AtomicBool,
}

impl ServerProcess {
    /// 终止并回收子进程；重复调用是空操作。
    fn stop(&self) {
        if self.stopping.swap(true, Ordering::SeqCst) {
            return;
        }
        let mut child = self
            .child
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let _ = child.kill();
        let _ = child.wait();
    }
}

impl Drop for ServerProcess {
    fn drop(&mut self) {
        self.stop();
    }
}

/// 定位前端静态构建产物目录（开发态直读仓库 `web/dist`，安装态优先随包 `web_dist`）。
/// 开发态按 Tauri 的 dev 模式判断，`tauri dev --release` 同样使用仓库资源。
fn resolve_web_dir(resource_dir: Option<&Path>) -> io::Result<PathBuf> {
    let repo_web_dist = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../web/dist");
    if tauri::is_dev() {
        return Ok(repo_web_dist);
    }
    let Some(resource_dir) = resource_dir else {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "无法定位随包前端资源目录".to_string(),
        ));
    };
    let bundled = resource_dir.join("web_dist");
    if bundled.join("index.html").is_file() {
        return Ok(bundled);
    }
    Err(io::Error::new(
        io::ErrorKind::NotFound,
        format!(
            "未找到随包前端入口：{}（请确认安装包完整）",
            bundled.join("index.html").display()
        ),
    ))
}

/// 解析数据根目录 `data_dir`；随包内置数据的启动覆盖由 `aic-server` 子进程完成。
fn resolve_data_dir(app_data_dir: Option<&Path>) -> PathBuf {
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");

    let data_dir = if let Some(override_dir) = env::var("AIC_DATA_DIR")
        .ok()
        .filter(|v| !v.trim().is_empty())
    {
        PathBuf::from(override_dir)
    } else if tauri::is_dev() {
        repo_root.join("data")
    } else if let Some(dir) = app_data_dir {
        dir.to_path_buf()
    } else {
        repo_root.join("data")
    };

    if let Err(err) = fs::create_dir_all(data_dir.join("blueprints/user")) {
        tracing::warn!(
            "创建用户蓝图目录失败（{}）：{err}",
            data_dir.join("blueprints/user").display()
        );
    }

    data_dir
}

/// 返回与桌面端可执行文件同目录的随包 `aic-server` 路径。
fn sidecar_path() -> io::Result<PathBuf> {
    let exe = env::current_exe()?;
    let dir = exe.parent().ok_or_else(|| {
        io::Error::new(io::ErrorKind::NotFound, "无法定位桌面端可执行文件所在目录")
    })?;
    let name = if cfg!(windows) {
        "aic-server.exe"
    } else {
        "aic-server"
    };
    Ok(dir.join(name))
}

/// 预先占用并释放一个本机随机空闲端口，供随包服务启动时监听。
fn reserve_local_port() -> io::Result<u16> {
    let listener = StdTcpListener::bind(("127.0.0.1", 0))?;
    Ok(listener.local_addr()?.port())
}

/// 以子进程方式启动随包 `aic-server`，由其提供 HTTP/WS 与静态前端。
fn spawn_server(
    program: &Path,
    data_dir: &Path,
    web_dir: &Path,
    bundled_dir: Option<&Path>,
    port: u16,
) -> io::Result<Child> {
    if !program.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("未找到随包服务可执行文件：{}", program.display()),
        ));
    }
    let mut command = Command::new(program);
    command
        .arg("--host")
        .arg("127.0.0.1")
        .arg("--port")
        .arg(port.to_string())
        .arg("--data-dir")
        .arg(data_dir)
        .arg("--web-dir")
        .arg(web_dir)
        .arg("--exit-on-quit")
        .stdin(Stdio::null())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit());
    if let Some(bundled_dir) = bundled_dir {
        command.arg("--bundled-dir").arg(bundled_dir);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let child = command.spawn()?;
    tracing::info!(
        "已启动随包 aic-server 子进程（pid={}，端口={port}）",
        child.id()
    );
    Ok(child)
}

/// 等待 `aic-server` 在指定端口可用；子进程提前退出或超时则报错。
fn wait_for_server(child: &mut Child, addr: SocketAddr, timeout: Duration) -> io::Result<()> {
    let deadline = Instant::now() + timeout;
    loop {
        if let Some(status) = child.try_wait()? {
            return Err(io::Error::other(format!(
                "aic-server 启动失败并提前退出（{status}）"
            )));
        }
        if TcpStream::connect_timeout(&addr, Duration::from_millis(200)).is_ok() {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                format!("等待 aic-server 在 {addr} 就绪超时"),
            ));
        }
        thread::sleep(Duration::from_millis(50));
    }
}

/// 监控 `aic-server` 子进程；非宿主主动停止的退出会让桌面端随之退出。
fn watch_server(child: Arc<Mutex<Child>>, stopping: Arc<AtomicBool>, app_handle: AppHandle) {
    loop {
        thread::sleep(Duration::from_millis(100));
        let status = {
            let mut guard = child
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            match guard.try_wait() {
                Ok(status) => status,
                Err(err) => {
                    tracing::error!("轮询 aic-server 子进程状态失败：{err}");
                    return;
                }
            }
        };
        let Some(status) = status else { continue };
        if stopping.load(Ordering::SeqCst) {
            return;
        }
        if status.success() {
            tracing::info!("aic-server 已正常退出，桌面端随之退出");
            app_handle.exit(0);
        } else {
            tracing::error!("aic-server 异常退出（{status}），桌面端随之退出");
            app_handle.exit(1);
        }
        return;
    }
}

/// 执行桌面启动步骤：解析目录、拉起 `aic-server`、等待就绪并创建主窗口。
fn setup_desktop(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let resource_dir = app.path().resource_dir().ok();
    let app_data_dir = app.path().app_data_dir().ok();
    let data_dir = resolve_data_dir(app_data_dir.as_deref());
    let log_guard = init_logging(&data_dir.join("logs"));
    app.manage(LogGuard {
        _guard: Mutex::new(log_guard),
    });
    let web_dir = resolve_web_dir(resource_dir.as_deref())?;
    let bundled_dir = if tauri::is_dev() {
        None
    } else {
        resource_dir.clone()
    };

    let port = reserve_local_port()?;
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let program = sidecar_path()?;
    let mut child = spawn_server(&program, &data_dir, &web_dir, bundled_dir.as_deref(), port)?;
    if let Err(err) = wait_for_server(&mut child, addr, Duration::from_secs(15)) {
        let _ = child.kill();
        let _ = child.wait();
        return Err(err.into());
    }
    tracing::info!(
        "桌面端服务已就绪：http://{addr}（数据目录：{}，前端：{}）",
        data_dir.display(),
        web_dir.display()
    );
    app.manage(DesktopHost {
        addr,
        quit_in_flight: AtomicBool::new(false),
    });

    let url = format!("http://{addr}/")
        .parse()
        .expect("本地回环 URL 必为合法地址");
    if let Err(err) = WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url))
        .title("ENDFIELD AIC // 终末地集成工业")
        .inner_size(1440.0, 900.0)
        .min_inner_size(1024.0, 640.0)
        // 小屏上默认尺寸可能超过工作区，先收缩到可用范围内再居中。
        .prevent_overflow()
        .center()
        .build()
    {
        let _ = child.kill();
        let _ = child.wait();
        return Err(err.into());
    }

    let child = Arc::new(Mutex::new(child));
    let stopping = Arc::new(AtomicBool::new(false));
    app.manage(ServerProcess {
        child: Arc::clone(&child),
        stopping: Arc::clone(&stopping),
    });
    let app_handle = app.handle().clone();
    thread::spawn(move || watch_server(child, stopping, app_handle));
    Ok(())
}

/// 初始化桌面日志：终端 + `<data_dir>/logs/desktop.log.<日期>`，按天轮转并保留最近 7 个文件。
fn init_logging(log_dir: &Path) -> Option<WorkerGuard> {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("endfield_aic_desktop=info"));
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
        .filename_prefix("desktop.log")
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

fn main() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            if let Err(err) = setup_desktop(app) {
                tracing::error!("桌面端启动失败：{err}");
                let app_handle = app.handle().clone();
                app.dialog()
                    .message(format!(
                        "Endfield AIC 启动失败：\n\n{err}\n\n请确认安装包完整后重试。"
                    ))
                    .title("Endfield AIC 启动错误")
                    .kind(MessageDialogKind::Error)
                    .show(move |_| {
                        app_handle.exit(1);
                    });
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            let WindowEvent::CloseRequested { api, .. } = event else {
                return;
            };
            let Some(host) = window.try_state::<DesktopHost>() else {
                return;
            };

            // 原生关窗与页面内「结束游戏」走同一条保存流程：服务确认保存成功后
            // 自行退出，宿主监控线程再结束应用；保存失败则保持窗口并提示原因。
            api.prevent_close();
            if host.quit_in_flight.swap(true, Ordering::SeqCst) {
                return;
            }
            let addr = host.addr;
            let app_handle = window.app_handle().clone();
            thread::spawn(move || {
                if let Err(err) = host_http::request_quit(addr) {
                    tracing::error!("关窗保存失败：{err}");
                    let dialog_handle = app_handle.clone();
                    let _ = app_handle.run_on_main_thread(move || {
                        if let Some(host) = dialog_handle.try_state::<DesktopHost>() {
                            host.quit_in_flight.store(false, Ordering::SeqCst);
                        }
                        dialog_handle
                            .dialog()
                            .message(format!(
                                "保存当前会话失败：\n\n{err}\n\n窗口仍保持打开，请处理后再试。"
                            ))
                            .title("Endfield AIC 无法退出")
                            .kind(MessageDialogKind::Error)
                            .show(|_| {});
                    });
                }
            });
        })
        .build(tauri::generate_context!())
        .expect("构建 Endfield AIC 桌面端失败");

    app.run(|app_handle, event| {
        if matches!(event, RunEvent::Exit)
            && let Some(server) = app_handle.try_state::<ServerProcess>()
        {
            server.stop();
        }
    });
}
