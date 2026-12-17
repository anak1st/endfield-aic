//! 桌面宿主访问本机服务的退出接口。
//!
//! 原生关窗不能依赖页面脚本，因此由宿主直接请求本机服务的退出接口；服务端先保存并
//! 关闭会话，成功后才通知宿主停机。

use std::net::SocketAddr;
use std::time::Duration;

use serde_json::Value;

/// 请求本机服务保存并关闭当前会话；非 2xx 响应视为保存失败，窗口不得关闭。
pub fn request_quit(addr: SocketAddr) -> Result<(), String> {
    let client = reqwest::blocking::Client::builder()
        .connect_timeout(Duration::from_secs(2))
        .timeout(Duration::from_secs(60))
        .no_proxy()
        .build()
        .map_err(|err| format!("初始化本机请求失败：{err}"))?;
    let response = client
        .post(format!("http://{addr}/api/app/quit"))
        .send()
        .map_err(|err| format!("请求本机服务失败：{err}"))?;
    let status = response.status();
    let body = response
        .text()
        .map_err(|err| format!("读取本机服务响应失败：{err}"))?;
    if status.is_success() {
        return Ok(());
    }
    let message = error_message(&body);
    if message.is_empty() {
        Err(format!("本机服务返回 HTTP {}", status.as_u16()))
    } else {
        Err(message)
    }
}

/// 从统一错误体中取出 `error` 文案；不是标准错误体时保留原始响应正文。
fn error_message(body: &str) -> String {
    serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|value| value.get("error")?.as_str().map(str::to_string))
        .unwrap_or_else(|| body.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::error_message;

    #[test]
    fn server_error_body_uses_error_field() {
        assert_eq!(
            error_message("{\"error\":\"保存失败：磁盘已满\"}"),
            "保存失败：磁盘已满"
        );
    }

    #[test]
    fn non_error_body_is_kept_as_fallback() {
        assert_eq!(error_message("  plain text \n"), "plain text");
    }
}
