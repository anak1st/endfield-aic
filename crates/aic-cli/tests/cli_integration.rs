//! `aic-cli` 核心命令行黑盒集成测试：
//! 覆盖 `data`、`plan`、`bp`（蓝图）与 `sim`（存档仿真）四大子命令的主流程与错误返回码。
//! 所有测试数据均在自包含临时目录中构造，不依赖或修改仓库静态文件。

use std::fs;
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static TEST_DIR_SEQ: AtomicU64 = AtomicU64::new(0);

/// 测试用临时目录守卫：离开作用域时自动删除整个目录。
struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(tag: &str) -> Self {
        let seq = TEST_DIR_SEQ.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "aic-cli-test-{tag}-{}-{seq}-{}",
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

/// 调用已编译的 `aic-cli` 可执行文件并返回原始输出。
fn run_cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_aic-cli"))
        .args(args)
        .output()
        .expect("执行 aic-cli 二进制失败")
}

/// 构造一张合法的自包含四号谷地枢纽区测试蓝图 JSON。
fn sample_valid_blueprint_json() -> String {
    serde_json::json!({
        "placement": {
            "buildings": [
                {
                    "id": "r0",
                    "kind": "refining_unit",
                    "pos": [4, 4],
                    "initial_items": { "originium_ore": 10 }
                }
            ]
        },
        "info": {
            "name": "CLI 集成测试精炼蓝图",
            "tags": ["四号谷地"]
        },
        "requirements": {
            "intended": { "region": "valley_iv", "zone": "hub" },
            "core": { "kind": "protocol_core", "pos": [12, 12] }
        }
    })
    .to_string()
}

/// 校验 `data` 子命令的查询、静态目录导出与一致性校验（含篡改失败检测）。
#[test]
fn data_commands_query_export_and_verify_consistency() {
    let regions = run_cli(&["data", "regions"]);
    assert!(
        regions.status.success(),
        "data regions 应成功，stderr={}",
        String::from_utf8_lossy(&regions.stderr)
    );
    let regions_out = String::from_utf8_lossy(&regions.stdout);
    assert!(regions_out.contains("四号谷地") && regions_out.contains("武陵"));

    let items = run_cli(&["data", "items", "源矿"]);
    assert!(items.status.success(), "data items 按中文名查询应成功");
    assert!(String::from_utf8_lossy(&items.stdout).contains("originium_ore"));

    let dir = TempDir::new("data-export");
    let out_str = dir.to_str().expect("临时目录路径应为合法 UTF-8");

    let exported = run_cli(&["data", "export", "--out", out_str]);
    assert!(
        exported.status.success(),
        "data export 应成功，stderr={}",
        String::from_utf8_lossy(&exported.stderr)
    );
    assert!(dir.join("items.json").is_file(), "应导出 items.json");
    assert!(dir.join("recipes.json").is_file(), "应导出 recipes.json");

    let checked = run_cli(&["data", "export", "--out", out_str, "--check"]);
    assert!(
        checked.status.success(),
        "未篡改目录时 data export --check 应返回成功"
    );

    // 篡改任一导出文件后，--check 必须返回非零退出码。
    fs::write(dir.join("items.json"), "{}").expect("篡改导出文件失败");
    let drifted = run_cli(&["data", "export", "--out", out_str, "--check"]);
    assert!(
        !drifted.status.success(),
        "导出目录与当前静态数据不一致时 --check 应返回非零退出码"
    );
}

/// 校验 `plan` 子命令可读取 TOML 场景并写出报告，且对空目标返回非零退出码。
#[test]
fn plan_command_solves_toml_scenario_and_rejects_empty_targets() {
    let dir = TempDir::new("plan");
    let scenario_path = dir.join("scenario.toml");
    let report_path = dir.join("report.txt");
    fs::write(
        &scenario_path,
        r#"
region = "wuling"

[targets]
battery_wuling_sc = 6.0
"#,
    )
    .expect("写入场景 TOML 失败");

    let out = run_cli(&[
        "plan",
        scenario_path.to_str().unwrap(),
        "--ascii",
        "--out",
        report_path.to_str().unwrap(),
    ]);
    assert!(
        out.status.success(),
        "合法规划场景应执行成功，stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let report = fs::read_to_string(&report_path).expect("应写出规划报告文件");
    assert!(report.contains("武陵"), "规划报告应包含目标地区名");
    assert!(report.contains("中容武陵电池"), "规划报告应包含目标物品名");

    let bad_path = dir.join("empty.toml");
    fs::write(&bad_path, "region = \"wuling\"\n[targets]\n").expect("写入空目标 TOML 失败");
    let bad = run_cli(&["plan", bad_path.to_str().unwrap()]);
    assert!(
        !bad.status.success(),
        "空目标 TOML 规划配置应返回非零退出码"
    );
}

/// 校验 `bp` 与 `sim` 完整闭环：蓝图校验/预览/导出初始存档/蓝图验厂，以及存档检查/概览/续跑推演。
#[test]
fn blueprint_and_sim_commands_complete_end_to_end_workflow() {
    let dir = TempDir::new("bp-sim");
    let bp_path = dir.join("hub.json");
    let save_init = dir.join("save_init.json");
    let save_next = dir.join("save_next.json");
    let sim_report = dir.join("sim_report.txt");
    fs::write(&bp_path, sample_valid_blueprint_json()).expect("写入合法蓝图失败");

    // 1. bp check + bp preview --ascii
    let check = run_cli(&["bp", "check", bp_path.to_str().unwrap()]);
    assert!(
        check.status.success(),
        "合法蓝图 bp check 应成功，stderr={}",
        String::from_utf8_lossy(&check.stderr)
    );
    let preview = run_cli(&["bp", "preview", bp_path.to_str().unwrap(), "--ascii"]);
    assert!(
        preview.status.success(),
        "bp preview --ascii 应成功，stderr={}",
        String::from_utf8_lossy(&preview.stderr)
    );
    assert!(!preview.stdout.is_empty(), "终端预览应输出非空地图文本");

    // 2. bp to-save 导出 tick=0 初始存档
    let to_save = run_cli(&[
        "bp",
        "to-save",
        bp_path.to_str().unwrap(),
        "--out",
        save_init.to_str().unwrap(),
    ]);
    assert!(
        to_save.status.success(),
        "bp to-save 应成功，stderr={}",
        String::from_utf8_lossy(&to_save.stderr)
    );
    assert!(save_init.is_file(), "应生成初始存档 JSON 文件");

    // 3. sim check + sim info + sim run（使用 converge 满仓策略与无限电力推进 10s）
    let sim_check = run_cli(&["sim", "check", save_init.to_str().unwrap()]);
    assert!(sim_check.status.success(), "合法存档 sim check 应成功");

    let sim_info = run_cli(&["sim", "info", save_init.to_str().unwrap()]);
    assert!(sim_info.status.success(), "sim info 应成功");
    assert!(
        String::from_utf8_lossy(&sim_info.stdout).contains("四号谷地"),
        "sim info 应展示存档地区名"
    );

    let sim_run = run_cli(&[
        "sim",
        "run",
        save_init.to_str().unwrap(),
        "--duration",
        "10s",
        "--power-mode",
        "infinite",
        "--policy",
        "converge",
        "--save-out",
        save_next.to_str().unwrap(),
        "--out",
        sim_report.to_str().unwrap(),
    ]);
    assert!(
        sim_run.status.success(),
        "sim run 推进 10s 应成功，stderr={}",
        String::from_utf8_lossy(&sim_run.stderr)
    );
    assert!(sim_report.is_file(), "sim run 应写出仿真报告文件");
    let next_save_json: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&save_next).expect("读取推进后存档失败"))
            .expect("推进后存档应为合法 JSON");
    assert_eq!(
        next_save_json["runtime"]["tick"], 20,
        "2Hz 仿真推进 10 秒后存档 tick 应为 20"
    );

    // 4. 损坏的蓝图（建筑坐标越界/缺少 intended）应返回非零退出码
    let broken_bp = dir.join("broken.json");
    fs::write(&broken_bp, "{ invalid json").expect("写入损坏蓝图失败");
    let broken_check = run_cli(&["bp", "check", broken_bp.to_str().unwrap()]);
    assert!(
        !broken_check.status.success(),
        "损坏蓝图 bp check 应返回非零退出码"
    );
}

/// 校验多地区 `bp check` 在首个地区存在阻塞错误时仍继续处理并渲染后续地区，最后再返回非零退出码。
#[test]
fn multi_region_bp_check_processes_all_regions_before_failing() {
    let dir = TempDir::new("multi-region-check");
    // 四号谷地故意制造两台精炼炉重叠碰撞（首个地区校验失败）
    let bad_valley = dir.join("valley_bad.json");
    fs::write(
        &bad_valley,
        serde_json::json!({
            "placement": {
                "buildings": [
                    { "id": "r0", "kind": "refining_unit", "pos": [4, 4] },
                    { "id": "r1", "kind": "refining_unit", "pos": [4, 4] }
                ]
            },
            "info": { "name": "重叠错误蓝图" },
            "requirements": {
                "intended": { "region": "valley_iv", "zone": "hub" },
                "core": { "kind": "protocol_core", "pos": [16, 16] }
            }
        })
        .to_string(),
    )
    .expect("写入非法四号谷地蓝图失败");

    // 武陵蓝图完全合法（后续地区应照常渲染）
    let good_wuling = dir.join("wuling_ok.json");
    fs::write(
        &good_wuling,
        serde_json::json!({
            "placement": {
                "buildings": [
                    { "id": "w0", "kind": "refining_unit", "pos": [4, 4] }
                ]
            },
            "info": { "name": "武陵合法蓝图" },
            "requirements": {
                "intended": { "region": "wuling", "zone": "city" },
                "core": { "kind": "protocol_core", "pos": [16, 16] }
            }
        })
        .to_string(),
    )
    .expect("写入合法武陵蓝图失败");

    let out = run_cli(&[
        "bp",
        "check",
        bad_valley.to_str().unwrap(),
        good_wuling.to_str().unwrap(),
    ]);
    assert!(
        !out.status.success(),
        "存在未通过校验的地区时多地区 bp check 应返回非零退出码"
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("四号谷地") && stdout.contains("武陵"),
        "首个地区失败后仍应渲染后续地区校验报告，stdout=\n{stdout}"
    );
}
