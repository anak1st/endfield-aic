//! 本地数据文件名标识的统一校验。

/// 校验存档、快照与蓝图文件名使用的安全标识。
///
/// 只允许 `1..=64` 位 ASCII 小写字母、数字、`-` 与 `_`。
pub fn is_valid_file_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

#[cfg(test)]
mod tests {
    use super::is_valid_file_id;

    /// 校验档案标识只接受安全字符，并拒绝路径样式输入。
    #[test]
    fn accepts_safe_identifiers_and_rejects_path_like_values() {
        assert!(is_valid_file_id("save_123"));
        assert!(is_valid_file_id("bp-123"));
        assert!(!is_valid_file_id(""));
        assert!(!is_valid_file_id("Upper"));
        assert!(!is_valid_file_id("../save"));
        assert!(!is_valid_file_id(&"a".repeat(65)));
    }
}
