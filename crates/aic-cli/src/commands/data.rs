//! `aic data` 子命令薄调度入口。

use std::fs;
use std::path::Path;

use aic_data::{
    BELT_CAPACITY_PER_MIN, BuildingDef, CATALOG, ItemDef, PIPE_CAPACITY_PER_MIN, RecipeDef,
};
use anyhow::{Context, Result, bail};
use serde::Serialize;

use crate::cli::DataAction;
use crate::render::data_tables;

/// 单个静态目录文件的名称与内容。
struct CatalogFile {
    /// 文件名（不含目录）。
    name: &'static str,
    /// 序列化后的 JSON 文本。
    body: String,
}

/// 前端与游戏内核共用的物流吞吐常量导出结构。
#[derive(Serialize)]
struct TransportConstants {
    belt_capacity_per_min: f64,
    pipe_capacity_per_min: f64,
}

/// 执行 `aic data` 子命令。
pub fn run(action: DataAction) -> Result<()> {
    match action {
        DataAction::Items { query } => print!("{}", data_tables::render_items(query.as_deref())),
        DataAction::Buildings { query } => {
            print!("{}", data_tables::render_buildings(query.as_deref()));
        }
        DataAction::Recipes { query } => {
            print!("{}", data_tables::render_recipes(query.as_deref()));
        }
        DataAction::Regions => print!("{}", data_tables::render_regions()),
        DataAction::Export { out, check } => export_catalog(&out, check)?,
    }
    Ok(())
}

/// 将一类定义序列化为稳定格式的 JSON 文本。
fn render_section<T: Serialize>(values: &[T]) -> Result<String> {
    render_value(values)
}

/// 将任意可序列化值转为带末尾换行的稳定格式 JSON 文本。
fn render_value<T: Serialize + ?Sized>(value: &T) -> Result<String> {
    let mut json = serde_json::to_string_pretty(value).context("序列化静态目录失败")?;
    json.push('\n');
    Ok(json)
}

/// 按固定顺序生成各类定义文件，内容稳定且可复现。
fn render_catalog_files() -> Result<Vec<CatalogFile>> {
    let items: Vec<&ItemDef> = CATALOG.items().collect();
    let buildings: Vec<&BuildingDef> = CATALOG.buildings().collect();
    let recipes: Vec<&RecipeDef> = CATALOG.recipes().collect();

    Ok(vec![
        CatalogFile {
            name: "items.json",
            body: render_section(&items)?,
        },
        CatalogFile {
            name: "buildings.json",
            body: render_section(&buildings)?,
        },
        CatalogFile {
            name: "recipes.json",
            body: render_section(&recipes)?,
        },
        CatalogFile {
            name: "priorities.json",
            body: render_section(CATALOG.priorities())?,
        },
        CatalogFile {
            name: "regions.json",
            body: render_section(CATALOG.regions())?,
        },
        CatalogFile {
            name: "transport.json",
            body: render_value(&TransportConstants {
                belt_capacity_per_min: BELT_CAPACITY_PER_MIN,
                pipe_capacity_per_min: PIPE_CAPACITY_PER_MIN,
            })?,
        },
    ])
}

/// 将各类定义写入指定目录，或只校验目录内文件与当前序列化结果是否一致。
fn export_catalog(out_dir: &Path, check: bool) -> Result<()> {
    let files = render_catalog_files()?;

    if check {
        let mut stale = Vec::new();
        for file in &files {
            let path = out_dir.join(file.name);
            match fs::read_to_string(&path) {
                Ok(actual) if actual.replace("\r\n", "\n") == file.body => {}
                Ok(_) => stale.push(format!("{}（内容不一致）", file.name)),
                Err(_) => stale.push(format!("{}（缺失）", file.name)),
            }
        }
        if !stale.is_empty() {
            bail!(
                "静态目录需要重新生成：{}，目录 {}",
                stale.join("、"),
                out_dir.display()
            );
        }
        println!("静态目录一致：{}", out_dir.display());
        return Ok(());
    }

    fs::create_dir_all(out_dir).with_context(|| format!("创建目录失败：{}", out_dir.display()))?;
    for file in &files {
        let path = out_dir.join(file.name);
        fs::write(&path, &file.body)
            .with_context(|| format!("写入静态目录失败：{}", path.display()))?;
    }
    println!(
        "静态目录已生成：{}（{} 个文件）",
        out_dir.display(),
        files.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::render_catalog_files;

    /// 校验静态目录导出按节拆分，且重复导出内容稳定。
    #[test]
    fn catalog_export_is_stable_and_split_by_section() {
        let first = render_catalog_files().expect("序列化静态目录失败");
        let second = render_catalog_files().expect("序列化静态目录失败");
        let first_sections: Vec<(&str, &str)> = first
            .iter()
            .map(|file| (file.name, file.body.as_str()))
            .collect();
        let second_sections: Vec<(&str, &str)> = second
            .iter()
            .map(|file| (file.name, file.body.as_str()))
            .collect();
        assert_eq!(
            first_sections, second_sections,
            "同一进程内两次导出应完全一致"
        );
        assert_eq!(
            first.len(),
            6,
            "应按物品、建筑、配方、优先级、地区、物流常量拆为六个文件"
        );

        for file in &first {
            let json: serde_json::Value =
                serde_json::from_str(&file.body).expect("导出应为合法 JSON");
            if file.name == "transport.json" {
                assert!(
                    json.get("belt_capacity_per_min")
                        .and_then(|v| v.as_f64())
                        .is_some_and(|v| v > 0.0)
                        && json
                            .get("pipe_capacity_per_min")
                            .and_then(|v| v.as_f64())
                            .is_some_and(|v| v > 0.0),
                    "物流常量应声明正的传送带与管道吞吐"
                );
            } else {
                assert!(
                    json.as_array().is_some_and(|list| !list.is_empty()),
                    "{} 应为非空数组",
                    file.name
                );
            }
        }
    }
}
