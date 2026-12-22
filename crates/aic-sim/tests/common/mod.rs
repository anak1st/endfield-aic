//! `aic-sim` 集成测试共用的场景构造与校验断言辅助。

#![allow(dead_code)]

use std::fs;
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use aic_data::{BuildingId, BuildingMode, Direction};
use aic_sim::{
    BaseFactory, BuildingPlacement, IssueCode, IssueSeverity, PathSegment, ValidationReport,
};

static TEST_DIR_SEQ: AtomicU64 = AtomicU64::new(0);

/// 测试用临时目录守卫：离开作用域时自动删除整个目录。
pub struct TempDir {
    path: PathBuf,
}

impl TempDir {
    /// 创建带唯一后缀的空临时目录。
    pub fn new(tag: &str) -> Self {
        let seq = TEST_DIR_SEQ.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "aic-sim-test-{tag}-{}-{seq}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        fs::create_dir_all(&path).expect("创建临时测试目录失败");
        Self { path }
    }
}

impl Deref for TempDir {
    type Target = Path;

    fn deref(&self) -> &Self::Target {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

/// 构造一台默认字段、指定运行模式的建筑摆放。
pub fn placement(kind: BuildingId, pos: [u16; 2], mode: Option<BuildingMode>) -> BuildingPlacement {
    let mut item = BuildingPlacement::new(kind, pos);
    item.mode = mode;
    item
}

/// 构造一台默认运行模式的建筑摆放。
pub fn place(kind: BuildingId, pos: [u16; 2]) -> BuildingPlacement {
    BuildingPlacement::new(kind, pos)
}

/// 构造正交折线路径段。
pub fn path(dir_in: Direction, dir_out: Direction, pts: Vec<[u16; 2]>) -> PathSegment {
    PathSegment {
        dir_in,
        dir_out,
        pts,
    }
}

/// 构造只含给定建筑的基地。
pub fn factory(buildings: Vec<BuildingPlacement>) -> BaseFactory {
    BaseFactory {
        buildings,
        ..BaseFactory::default()
    }
}

/// 判断报告中是否存在指定类别、指定网格坐标、且描述包含 `fragment` 的指定级别问题。
pub fn has_issue(
    report: &ValidationReport,
    severity: IssueSeverity,
    code: IssueCode,
    cell: [u16; 2],
    fragment: &str,
) -> bool {
    report.issues.iter().any(|issue| {
        issue.severity == severity
            && issue.code == code
            && issue.cells.contains(&cell)
            && issue.message.contains(fragment)
    })
}

/// 断言报告在指定网格坐标上给出了具备类别与严重级别的预期诊断。
pub fn assert_issue(
    report: &ValidationReport,
    severity: IssueSeverity,
    code: IssueCode,
    cell: [u16; 2],
    fragment: &str,
    context: &str,
) {
    assert!(
        has_issue(report, severity, code, cell, fragment),
        "{context}：{:?}",
        report.issues
    );
}

/// 断言报告没有任何指定类别的诊断问题。
pub fn assert_no_issue_code(report: &ValidationReport, code: IssueCode, context: &str) {
    assert!(
        report.issues.iter().all(|issue| issue.code != code),
        "{context}：{:?}",
        report.issues
    );
}

/// 断言报告通过静态校验且没有告警。
pub fn assert_clean(report: &ValidationReport, context: &str) {
    assert!(report.is_valid(), "{context}：{:?}", report.issues);
    assert!(
        report.warnings().is_empty(),
        "{context}：{:?}",
        report.issues
    );
}
