//! 仿真稳态指标汇总、瓶颈排行与诊断报告。

use std::collections::BTreeMap;

use aic_data::{BuildingId, CATALOG, ItemId, RegionId};
use serde::Serialize;

use crate::compiler::{CompiledBaseInfo, DeviceBehavior};
use crate::world::{SimWorld, TICKS_PER_MIN, TICKS_PER_SEC};

/// 单种物品在稳态统计窗口内的实测流量汇总（单位：个/分钟）。
#[derive(Debug, Clone, Serialize)]
pub struct ItemFlowStat {
    /// 物品强类型标识。
    pub item: ItemId,
    /// 总产出速率（生产机 + 阵列转化 + 矿机 + 外部泵）。
    pub produced_per_min: f64,
    /// 离开可用流的总消耗速率（配方、激活、燃烧、废料处理、清槽、重建交付、外排）。
    pub consumed_per_min: f64,
    /// 净入仓速率（存货口 + 协议储存箱）。
    pub warehouse_in_per_min: f64,
    /// 净出仓速率（取货口）。
    pub warehouse_out_per_min: f64,
    /// 地区矿机采入速率。
    pub mined_per_min: f64,
    /// 基地外圈泵/气矿注入速率。
    pub external_in_per_min: f64,
    /// 未配对暗管外排速率（包含在总消耗内）。
    pub external_sunk_per_min: f64,
    /// 重建供应端口交付速率（包含在总消耗内）。
    pub rebuilding_per_min: f64,
    /// 稳态净盈余速率（`warehouse_in - warehouse_out + mined + rebuilding`）。
    pub net_warehouse_per_min: f64,
    /// 仿真结束时共享总仓库存。
    pub final_stock: u64,
    /// 窗口内总仓库存净增量（正为累库、负为消耗存量）。
    pub stock_delta: i64,
    /// 满仓拒收次数。
    pub full_rejects: u64,
}

/// 按建筑类型聚合的稳态利用率与阻塞统计。
#[derive(Debug, Clone, Serialize)]
pub struct MachineUtilization {
    /// 建筑类型标识。
    pub building: BuildingId,
    /// 全地区该类型设备的实建总台数。
    pub count: u32,
    /// 平均开工率（`0.0..=100.0`）。
    pub avg_utilization_pct: f64,
    /// 平均输出阻塞率（`0.0..=100.0`）。
    pub avg_blocked_pct: f64,
    /// 窗口内自动溢流清理总件数。
    pub overflow_cleared: u64,
}

/// 全地区多基地离散仿真综合报告。
#[derive(Debug, Clone, Serialize)]
pub struct SimReport {
    /// 所属地区标识。
    pub region: RegionId,
    /// 本次仿真实际推进的时长（秒；若因断电提前终止则小于设定时长）。
    pub duration_secs: u64,
    /// 本次仿真结束时的世界累计运行总时刻（秒；断点续跑时持续递增）。
    pub world_secs: u64,
    /// 本次报告检测剔除的预热时长（秒，仅用于稳态观测窗口切分）。
    pub warmup_secs: u64,
    /// 实际计入稳态统计的观测窗口时长（秒）。
    pub measure_secs: u64,
    /// 参与本次联合仿真的各座基地摘要。
    pub bases: Vec<BaseSummary>,
    /// 窗口内是否包含有效稳态采样（观测窗口为 0 拍时为 `false`）。
    pub sampled: bool,
    /// 全地区设备额定耗电（W）。
    pub power_demand: u32,
    /// 窗口内平均发电功率（W，含基础供电与热能发电；未采样时为 `0.0`）。
    pub avg_power_generation: f64,
    /// 窗口内全区断电停机拍数（每拍 0.5 秒）。
    pub blackout_ticks: u64,
    /// 窗口内全区断电停机时长（秒，保留 0.5 秒精度）。
    pub blackout_secs: f64,
    /// 是否因无法恢复的电网断电提前终止了仿真。
    pub terminated_by_blackout: bool,
    /// 稳态活跃物品流量表（仅保留有流量的物品）。
    pub item_flows: Vec<ItemFlowStat>,
    /// 按设备类型聚合的利用率表。
    pub machine_stats: Vec<MachineUtilization>,
    /// 仿真诊断告警列表（缺电、满仓拒收、负库存消耗等）。
    pub warnings: Vec<String>,
}

/// 报告中的单基地摘要信息。
#[derive(Debug, Clone, Serialize)]
pub struct BaseSummary {
    /// 基地所在区域标识。
    pub zone: String,
    /// 区域中文名。
    pub zone_name: String,
    /// 基地中文名。
    pub base_name: String,
    /// 基地网格宽度。
    pub width: u16,
    /// 基地网格高度。
    pub height: u16,
    /// 本基地额定耗电功率（W）。
    pub power_demand: u32,
    /// 本基地实建建筑总数。
    pub building_count: u32,
}

impl SimReport {
    /// 从完成推演的 `SimWorld` 汇总完整稳态报表。
    ///
    /// 汇总步骤：
    /// 1. 逐物品折算每分钟产/消/入仓/出仓/开采/外排/重建交付速率与库存变化，收集满仓拒收告警；
    /// 2. 按设备类型聚合平均开工率、输出阻塞率与自动清槽件数；
    /// 3. 核算全区平均发电功率、断电时长与异常诊断告警。
    pub fn from_world(world: &SimWorld, run_ticks: u64, warmup_secs: u64) -> Self {
        let m = &world.metrics;
        let minutes = if m.ticks == 0 {
            1.0
        } else {
            m.ticks as f64 / TICKS_PER_MIN as f64
        };
        let to_rate = |count: u64| count as f64 / minutes;

        let mut item_flows = Vec::new();
        let mut warnings = world.restore_warnings.clone();

        for &item in ItemId::ALL {
            let idx = item.index();
            let prod = m.produced[idx];
            let cons = m.consumed[idx];
            let wh_in = m.warehouse_in[idx];
            let wh_out = m.warehouse_out[idx];
            let mined = m.mined_in[idx];
            let ext_in = m.external_in[idx];
            let ext_sink = m.external_sunk[idx];
            let rebuild = m.rebuilding_delivered[idx];
            let rejects = m.warehouse_full_rejects[idx];

            if prod == 0
                && cons == 0
                && wh_in == 0
                && wh_out == 0
                && mined == 0
                && ext_in == 0
                && ext_sink == 0
                && rebuild == 0
            {
                continue;
            }

            let final_stock = world.warehouse[idx];
            let stock_delta = final_stock as i64 - world.warehouse_at_measure_start[idx] as i64;
            let net_wh = (wh_in as f64 - wh_out as f64 + mined as f64 + rebuild as f64) / minutes;

            if rejects > 0 {
                warnings.push(format!(
                    "物品「{}」在稳态窗口内发生 {} 次总仓满仓拒收（存在爆仓堵线风险）",
                    CATALOG.item(item).name,
                    rejects
                ));
            }

            item_flows.push(ItemFlowStat {
                item,
                produced_per_min: to_rate(prod),
                consumed_per_min: to_rate(cons),
                warehouse_in_per_min: to_rate(wh_in),
                warehouse_out_per_min: to_rate(wh_out),
                mined_per_min: to_rate(mined),
                external_in_per_min: to_rate(ext_in),
                external_sunk_per_min: to_rate(ext_sink),
                rebuilding_per_min: to_rate(rebuild),
                net_warehouse_per_min: net_wh,
                final_stock,
                stock_delta,
                full_rejects: rejects,
            });
        }

        // 按设备类型汇总开工率与阻塞率
        let mut by_kind: BTreeMap<BuildingId, (u32, u64, u64, u64)> = BTreeMap::new();
        for (dev_idx, dev) in world.compiled.devices.iter().enumerate() {
            if !matches!(
                dev.behavior,
                DeviceBehavior::Machine { .. }
                    | DeviceBehavior::Reactor { .. }
                    | DeviceBehavior::ThermalGenerator { .. }
            ) {
                continue;
            }
            let dm = &world.metrics.devices[dev_idx];
            let e = by_kind.entry(dev.kind).or_insert((0, 0, 0, 0));
            e.0 += 1;
            e.1 += dm.working_ticks;
            e.2 += dm.blocked_ticks;
            e.3 += dm.overflow_cleared;
        }

        let measure_ticks = m.ticks.max(1);
        let machine_stats: Vec<MachineUtilization> = by_kind
            .into_iter()
            .map(|(building, (count, work, block, cleared))| {
                let denom = (count as u64 * measure_ticks) as f64;
                MachineUtilization {
                    building,
                    count,
                    avg_utilization_pct: work as f64 * 100.0 / denom,
                    avg_blocked_pct: block as f64 * 100.0 / denom,
                    overflow_cleared: cleared,
                }
            })
            .collect();

        let sampled = m.ticks > 0;
        let power_demand = world.total_power_demand();
        let avg_power_generation = if sampled {
            m.total_power_gen_ticks as f64 / m.ticks as f64
        } else {
            0.0
        };
        let blackout_ticks = m.blackout_ticks;
        let blackout_secs = blackout_ticks as f64 / TICKS_PER_SEC as f64;
        if world.terminated_by_blackout {
            warnings.push(format!(
                "全区电网断电且无法通过热能池自恢复，仿真已在第 {}s 提前中止（额定耗电 {}W，当前发电 {}W）",
                world.tick / TICKS_PER_SEC,
                power_demand,
                world.current_power_generation()
            ));
        } else if sampled {
            if blackout_ticks > 0 {
                warnings.push(format!(
                    "稳态窗口内全区发生 {blackout_secs:.1}s（{blackout_ticks} 拍）电网断电停机（额定耗电 {power_demand}W，平均发电 {avg_power_generation:.0}W）"
                ));
            } else if avg_power_generation + 1.0 < power_demand as f64 {
                warnings.push(format!(
                    "全区平均发电 {:.0}W 低于额定总耗电 {}W（存在电网欠压风险）",
                    avg_power_generation, power_demand
                ));
            }
        }

        let bases = world
            .compiled
            .bases
            .iter()
            .map(BaseSummary::from_compiled)
            .collect();

        Self {
            region: world.compiled.region,
            duration_secs: run_ticks / TICKS_PER_SEC,
            world_secs: world.tick / TICKS_PER_SEC,
            warmup_secs,
            measure_secs: m.ticks / TICKS_PER_SEC,
            bases,
            sampled,
            power_demand,
            avg_power_generation,
            blackout_ticks,
            blackout_secs,
            terminated_by_blackout: world.terminated_by_blackout,
            item_flows,
            machine_stats,
            warnings,
        }
    }

    /// 查询指定物品的实测稳态流量记录。
    pub fn item_stat(&self, item: ItemId) -> Option<&ItemFlowStat> {
        self.item_flows.iter().find(|s| s.item == item)
    }
}

impl BaseSummary {
    /// 从编译期基地摘要转换为报告展示摘要。
    fn from_compiled(info: &CompiledBaseInfo) -> Self {
        Self {
            zone: info.zone.clone(),
            zone_name: info.zone_name.clone(),
            base_name: info.base_name.clone(),
            width: info.width,
            height: info.height,
            power_demand: info.power_demand,
            building_count: info.building_counts.values().sum(),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use aic_data::{BuildingId, RegionId};

    use super::*;
    use crate::factory::schema::{BaseFactory, BuildingPlacement};
    use crate::save::RegionSave;
    use crate::world::{PowerMode, SimOptions, SimWorld};

    /// 构造带一台高耗电精炼炉的最小基地存档。
    fn minimal_powered_save() -> RegionSave {
        let mut save = RegionSave::new(RegionId::ValleyIv);
        save.bases.insert(
            "hub".to_string(),
            BaseFactory {
                buildings: vec![
                    BuildingPlacement::new(BuildingId::ProtocolCore, [10, 10]),
                    BuildingPlacement::new(BuildingId::RefiningUnit, [2, 2]),
                ],
                belts: vec![],
                pipes: vec![],
                conduits: vec![],
                initial_warehouse: BTreeMap::new(),
            },
        );
        save
    }

    /// 零观测窗口应标记未采样，不得因平均发电 0 误报欠压。
    #[test]
    fn zero_observation_window_marks_unsampled_without_undervoltage_warning() {
        let save = minimal_powered_save();
        let (report, _) = save
            .simulate(SimOptions {
                duration_secs: 0,
                warmup_secs: 0,
                power_mode: PowerMode::Infinite,
                ..SimOptions::default()
            })
            .expect("0 秒推演应正常返回报告");
        assert!(!report.sampled, "观测窗口为 0 拍时应标记为未采样");
        assert!(
            !report.warnings.iter().any(|w| w.contains("欠压")),
            "零观测窗口不应误报欠压告警：{:?}",
            report.warnings
        );
    }

    /// 单拍（0.5s）断电不得因整数截断成 0 秒而被漏报。
    #[test]
    fn single_tick_blackout_preserves_half_second_precision_and_warns() {
        let save = minimal_powered_save();
        let compiled = save.compile().expect("编译最小基地应成功");
        let mut world = SimWorld::new(Arc::new(compiled), SimOptions::default());
        world.metrics.ticks = 2;
        world.metrics.total_power_gen_ticks = 400;
        world.metrics.blackout_ticks = 1;

        let report = SimReport::from_world(&world, 2, 0);
        assert!(report.sampled, "包含采样拍时应标记已采样");
        assert_eq!(report.blackout_ticks, 1, "应精确记录单拍断电");
        assert!(
            (report.blackout_secs - 0.5).abs() < 1e-9,
            "单拍断电应保留 0.5 秒精度，实测 {}",
            report.blackout_secs
        );
        assert!(
            report
                .warnings
                .iter()
                .any(|w| w.contains("0.5s") && w.contains("1 拍")),
            "单拍断电必须触发断电停机告警：{:?}",
            report.warnings
        );
    }
}
