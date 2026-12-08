//! 终端输出渲染模块。
//!
//! 职责拆分：
//! - `fmt`：枚举中文名、数值与状态摘要公共格式化；
//! - `columns`：无框线等宽列对齐表格；
//! - `progress`：交互式 `stderr` 仿真进度条；
//! - `data_tables`：`aic data` 四类静态数据查询表；
//! - `tree`：`aic plan` 多列稳态依赖树；
//! - `check_report`：基地静态校验汇总与诊断报告；
//! - `sim_report`：离散仿真验厂报告与地区存档状态概览；
//! - `factory_map`：逐张纵向 2D 双层基地空间终端渲染器。

pub mod check_report;
pub mod columns;
pub mod data_tables;
pub mod factory_map;
pub mod fmt;
pub mod progress;
pub mod sim_report;
pub mod tree;
