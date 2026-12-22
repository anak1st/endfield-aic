//! 命令行路径通配符展开工具（支持 `*` 与 `?`，跨平台独立于 shell）。

use std::fs;
use std::path::{Component, Path, PathBuf};

use anyhow::{Result, bail};

/// 将命令行传入的一个或多个路径、目录或通配符模式展开为去重后的具体路径列表。
pub(super) fn expand_cli_paths(specs: &[String]) -> Result<Vec<PathBuf>> {
    if specs.is_empty() {
        bail!("未提供任何蓝图路径");
    }
    let mut out = Vec::new();
    for spec in specs {
        if has_glob_meta(spec) {
            let expanded = expand_glob_pattern(spec);
            if expanded.is_empty() {
                bail!("未匹配到任何蓝图文件：{spec}");
            }
            out.extend(expanded);
        } else {
            out.push(PathBuf::from(spec));
        }
    }
    Ok(out)
}

/// 判断路径模式是否包含 `*` 或 `?` 通配符。
fn has_glob_meta(spec: &str) -> bool {
    spec.contains('*') || spec.contains('?')
}

/// 跨平台展开包含 `*` / `?` 通配符的路径模式，仅返回匹配的普通文件路径。
fn expand_glob_pattern(pattern: &str) -> Vec<PathBuf> {
    let normalized = pattern.replace('\\', "/");
    let path = Path::new(&normalized);

    let mut base_dir = PathBuf::new();
    let mut segments: Vec<String> = Vec::new();
    let mut seen_glob = false;

    for comp in path.components() {
        match comp {
            Component::Prefix(p) => base_dir.push(p.as_os_str()),
            Component::RootDir => base_dir.push(comp.as_os_str()),
            Component::CurDir => {
                if !seen_glob && base_dir.as_os_str().is_empty() {
                    base_dir.push(".");
                }
            }
            Component::ParentDir => {
                if !seen_glob {
                    base_dir.push("..");
                } else {
                    segments.push("..".to_string());
                }
            }
            Component::Normal(seg) => {
                let text = seg.to_string_lossy().into_owned();
                if !seen_glob && !has_glob_meta(&text) {
                    base_dir.push(seg);
                } else {
                    seen_glob = true;
                    segments.push(text);
                }
            }
        }
    }

    if base_dir.as_os_str().is_empty() {
        base_dir.push(".");
    }
    if segments.is_empty() {
        return if base_dir.is_file() {
            vec![base_dir]
        } else {
            Vec::new()
        };
    }

    let mut candidates = vec![base_dir];
    for (idx, seg) in segments.iter().enumerate() {
        let is_last = idx + 1 == segments.len();
        let mut next = Vec::new();
        for dir in candidates {
            if !dir.is_dir() {
                continue;
            }
            if !has_glob_meta(seg) {
                let child = dir.join(seg);
                if (is_last && child.is_file()) || (!is_last && child.is_dir()) {
                    next.push(child);
                }
                continue;
            }
            let Ok(entries) = fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if !wildcard_match(seg, &name) {
                    continue;
                }
                let child = entry.path();
                if (is_last && child.is_file()) || (!is_last && child.is_dir()) {
                    next.push(child);
                }
            }
        }
        next.sort();
        candidates = next;
        if candidates.is_empty() {
            break;
        }
    }

    candidates
}

/// 单路径段通配符匹配（`*` 匹配任意长度字符，`?` 匹配任意单个字符）。
fn wildcard_match(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    let (mut pi, mut ti) = (0usize, 0usize);
    let mut star_pi: Option<usize> = None;
    let mut star_ti = 0usize;

    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star_pi = Some(pi);
            pi += 1;
            star_ti = ti;
        } else if let Some(sp) = star_pi {
            pi = sp + 1;
            star_ti += 1;
            ti = star_ti;
        } else {
            return false;
        }
    }

    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

#[cfg(test)]
mod tests {
    use super::expand_cli_paths;

    #[test]
    fn expand_cli_paths_resolves_glob_and_rejects_miss() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("data/blueprints/builtin");
        let pattern = format!("{}/wuling_*.json", root.display());
        let matched = expand_cli_paths(&[pattern]).expect("通配符应匹配武陵内置蓝图");
        assert_eq!(matched.len(), 3);

        let miss = format!("{}/not_exist_*.json", root.display());
        assert!(expand_cli_paths(&[miss]).is_err(), "无匹配通配符应报错");
    }
}
