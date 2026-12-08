//! `aic data` 子命令薄调度入口。

use anyhow::Result;

use crate::cli::DataAction;
use crate::render::data_tables;

/// 执行 `aic data` 子命令。
pub fn run(action: DataAction) -> Result<()> {
    let rendered = match action {
        DataAction::Items { query } => data_tables::render_items(query.as_deref()),
        DataAction::Buildings { query } => data_tables::render_buildings(query.as_deref()),
        DataAction::Recipes { query } => data_tables::render_recipes(query.as_deref()),
        DataAction::Regions => data_tables::render_regions(),
    };
    print!("{rendered}");
    Ok(())
}
