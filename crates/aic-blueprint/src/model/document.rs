//! 蓝图文档读写：JSON 字符串与磁盘文件。

use std::fs;
use std::path::Path;

use super::Blueprint;
use crate::error::BlueprintError;

impl Blueprint {
    /// 从 JSON 字符串解析蓝图，并校验结构完整性。
    pub fn from_json_str(content: &str, path_hint: &Path) -> Result<Self, BlueprintError> {
        let blueprint: Self =
            serde_json::from_str(content).map_err(|source| BlueprintError::Json {
                path: path_hint.to_path_buf(),
                source,
            })?;
        blueprint.validate_structure()?;
        Ok(blueprint)
    }

    /// 从磁盘 JSON 文件读取并解析蓝图。
    pub fn from_file(path: &Path) -> Result<Self, BlueprintError> {
        let content = fs::read_to_string(path).map_err(|source| BlueprintError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        Self::from_json_str(&content, path)
    }

    /// 序列化为格式化 JSON 字符串。
    pub fn to_json_pretty(&self, path_hint: &Path) -> Result<String, BlueprintError> {
        serde_json::to_string_pretty(self).map_err(|source| BlueprintError::Json {
            path: path_hint.to_path_buf(),
            source,
        })
    }

    /// 将蓝图保存至指定磁盘 JSON 文件。
    pub fn save_to_file(&self, path: &Path) -> Result<(), BlueprintError> {
        let content = self.to_json_pretty(path)?;
        fs::write(path, content).map_err(|source| BlueprintError::Io {
            path: path.to_path_buf(),
            source,
        })
    }
}
