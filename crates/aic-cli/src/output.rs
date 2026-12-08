//! 统一终端与文件文本输出收口工具。

use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

/// 将渲染好的文本输出至标准输出，或在指定了 `out_path` 时写入文件并打印中文确认提示。
pub fn emit_text(content: &str, out_path: Option<&Path>, label: &str) -> Result<()> {
    if let Some(path) = out_path {
        fs::write(path, content)
            .with_context(|| format!("写入{label}失败：{}", path.display()))?;
        println!("{label}已写入：{}", path.display());
    } else {
        print!("{content}");
    }
    Ok(())
}
