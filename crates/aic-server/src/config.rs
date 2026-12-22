//! 应用级本地配置：读取与写入 `<data_dir>/config.json`。

use std::fs;
use std::path::Path;

use aic_game::atomic_write_string;
use serde::{Deserialize, Serialize};

/// 可选的渲染帧率档位。
pub const RENDER_FPS_OPTIONS: [u16; 4] = [30, 60, 90, 120];
/// 未配置时的默认渲染帧率。
pub const DEFAULT_RENDER_FPS: u16 = 60;

/// 应用级本地配置。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    /// 实时画布渲染帧率上限。
    pub render_fps: u16,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            render_fps: DEFAULT_RENDER_FPS,
        }
    }
}

impl AppConfig {
    /// 校验配置项取值是否合法。
    pub fn validate(&self) -> Result<(), String> {
        if RENDER_FPS_OPTIONS.contains(&self.render_fps) {
            Ok(())
        } else {
            let allowed = RENDER_FPS_OPTIONS
                .iter()
                .map(u16::to_string)
                .collect::<Vec<_>>()
                .join(" / ");
            Err(format!(
                "render_fps 只能是 {allowed} 之一，收到 {}",
                self.render_fps
            ))
        }
    }

    /// 从 `path` 读取配置；文件不存在或内容无效时回退默认配置并记录告警。
    pub fn load_or_default(path: &Path) -> Self {
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Self::default(),
            Err(err) => {
                tracing::warn!(
                    "读取配置文件 {} 失败（{err}），使用默认配置",
                    path.display()
                );
                return Self::default();
            }
        };
        let config = match serde_json::from_str::<Self>(&text) {
            Ok(config) => config,
            Err(err) => {
                tracing::warn!(
                    "解析配置文件 {} 失败（{err}），使用默认配置",
                    path.display()
                );
                return Self::default();
            }
        };
        match config.validate() {
            Ok(()) => config,
            Err(err) => {
                tracing::warn!("配置文件 {} 无效（{err}），使用默认配置", path.display());
                Self::default()
            }
        }
    }

    /// 校验并原子写入 `path`。
    pub fn save(&self, path: &Path) -> Result<(), String> {
        self.validate()?;
        let content =
            serde_json::to_string_pretty(self).map_err(|err| format!("序列化配置失败：{err}"))?;
        atomic_write_string(path, &content)
            .map_err(|err| format!("写入配置文件 {} 失败：{err}", path.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// 测试用临时目录守卫：离开作用域时自动清理整个目录。
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(tag: &str) -> Self {
            let path = std::env::temp_dir().join(format!(
                "aic-config-{tag}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0, |d| d.as_nanos())
            ));
            fs::create_dir_all(&path).expect("创建临时配置目录失败");
            Self(path)
        }

        fn config_path(&self) -> PathBuf {
            self.0.join("config.json")
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// 校验配置文件缺失时服务端使用默认配置。
    #[test]
    fn missing_file_uses_default_config() {
        let dir = TempDir::new("missing");
        assert_eq!(
            AppConfig::load_or_default(&dir.config_path()),
            AppConfig::default()
        );
        assert_eq!(AppConfig::default().render_fps, 60);
    }

    /// 校验非法渲染帧率在保存时被拒绝。
    #[test]
    fn invalid_render_fps_is_rejected_on_save() {
        let dir = TempDir::new("invalid");
        let path = dir.config_path();
        let config = AppConfig { render_fps: 45 };
        assert!(config.validate().is_err());
        assert!(config.save(&path).is_err());
        assert!(!path.exists());
    }

    /// 校验损坏或非法配置回退默认值。
    #[test]
    fn malformed_or_invalid_file_falls_back_to_default() {
        let dir = TempDir::new("malformed");
        let path = dir.config_path();
        fs::write(&path, "{ not json").expect("写入损坏配置失败");
        assert_eq!(AppConfig::load_or_default(&path), AppConfig::default());
        fs::write(&path, "{\"render_fps\": 45}").expect("写入非法配置失败");
        assert_eq!(AppConfig::load_or_default(&path), AppConfig::default());
    }
}
