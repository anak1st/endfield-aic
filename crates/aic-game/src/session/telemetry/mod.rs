//! 会话级统一观测层（`SessionTelemetry`）。
//!
//! 纯读模型，不修改物理仿真状态，统一承接三项观测职责：
//! 1. `StableState<T>` 全局状态去抖（设备运行状态、环境满足标记、阵列阶数、电网状态）；
//! 2. 当前/准备/最近配方缓存与精确停滞原因诊断（涵盖设备与 5×5 阵列虚拟设备）；
//! 3. `RateWindow`（20 拍环形窗 + `Median-3`）实时速率统计（激活消耗速率）。

pub mod device_channels;
pub mod formation_channels;
pub mod rate;
pub mod stable;

use std::collections::BTreeMap;

use aic_data::{CATALOG, EnvironmentKind};
use aic_sim::SimWorld;
use aic_sim::compiler::{CompiledDevice, DeviceBehavior};
use aic_sim::formation::FormationState;
use aic_sim::world::{ACTIVATION_MAX_STEPS, DeviceState};

use crate::production::TheoreticalRecipeCache;
use crate::session::protocol::{ChannelProgressFrame, DeviceEnvironmentFrame, DeviceRunStatus};
use crate::session::telemetry::device_channels::DeviceChannelMemory;
use crate::session::telemetry::formation_channels::FormationZoneTelemetry;
use crate::session::telemetry::rate::RateWindow;
use crate::session::telemetry::stable::{DEFAULT_HOLD_TICKS, StableState};

/// 单台状态设备的观测态聚合。
#[derive(Debug, Clone)]
struct DeviceTelemetry {
    /// 经去抖后的视觉运行状态。
    status: StableState<DeviceRunStatus>,
    /// 经去抖后的激活生效标记。
    activated: StableState<bool>,
    /// 各关联环境的满足标记（按 `EnvironmentKind` 稳定排序）。
    environments: BTreeMap<EnvironmentKind, StableState<bool>>,
    /// 近期配方通道缓存（10 分钟闲置淘汰）与停滞诊断。
    channels: DeviceChannelMemory,
    /// 激活口实时消耗速率窗口（无激活槽位为 `None`）。
    activation_rate: Option<RateWindow>,
}

/// 单个地区的会话级统一观测器（与 `SimWorld` 同步推进，不入存档）。
#[derive(Debug, Clone)]
pub struct SessionTelemetry {
    /// 经去抖后的全区断电告警状态。
    power_outage: StableState<bool>,
    /// 按编译设备下标排列的设备观测态。
    devices: Vec<DeviceTelemetry>,
    /// 按编译阵列区下标排列的阵列观测态。
    formations: Vec<FormationZoneTelemetry>,
}

impl SessionTelemetry {
    /// 基于当前物理世界快照初始化观测层（读档后立即可得准确状态与上次配方）。
    pub fn new(world: &SimWorld) -> Self {
        let compiled = world.compiled();
        let devices = compiled
            .devices
            .iter()
            .enumerate()
            .map(|(dev_idx, dev)| {
                let st = &world.device_states()[dev_idx];
                let raw_status = raw_device_status(world, dev, st);
                let environments = collect_device_environments(world, dev)
                    .into_iter()
                    .map(|(kind, active)| (kind, StableState::new(active, DEFAULT_HOLD_TICKS)))
                    .collect();
                let activation_rate = has_activation_slot(dev).then(|| {
                    RateWindow::new(
                        world.device_activation_consumed_total(dev_idx),
                        ACTIVATION_MAX_STEPS,
                    )
                });
                DeviceTelemetry {
                    status: StableState::new(raw_status, DEFAULT_HOLD_TICKS),
                    activated: StableState::new(st.is_activated(), DEFAULT_HOLD_TICKS),
                    environments,
                    channels: DeviceChannelMemory::from_world(world, dev_idx),
                    activation_rate,
                }
            })
            .collect();

        let formations = compiled
            .formations
            .iter()
            .map(|zone| FormationZoneTelemetry::from_world(world, zone))
            .collect();

        Self {
            power_outage: StableState::new(world.power_outage(), DEFAULT_HOLD_TICKS),
            devices,
            formations,
        }
    }

    /// 每推进 1 拍物理仿真后调用，刷新全部去抖状态、粘性通道与实时速率窗口。
    pub fn observe(&mut self, world: &SimWorld) {
        let raw_outage = world.power_outage();
        self.power_outage.update(raw_outage, !raw_outage);

        let compiled = world.compiled();
        for (dev_idx, dev) in compiled.devices.iter().enumerate() {
            let Some(telemetry) = self.devices.get_mut(dev_idx) else {
                continue;
            };
            let st = &world.device_states()[dev_idx];

            let raw_status = raw_device_status(world, dev, st);
            let immediate_status = matches!(
                raw_status,
                DeviceRunStatus::Working | DeviceRunStatus::Disabled | DeviceRunStatus::Passive
            ) || (raw_status == DeviceRunStatus::Unpowered
                && !dev.in_power_range);
            telemetry.status.update(raw_status, immediate_status);

            let raw_activated = st.is_activated();
            telemetry.activated.update(raw_activated, raw_activated);

            if !telemetry.environments.is_empty() {
                let raw_envs = collect_device_environments(world, dev);
                for (kind, active) in raw_envs {
                    if let Some(state) = telemetry.environments.get_mut(&kind) {
                        state.update(active, active);
                    }
                }
            }

            telemetry.channels.observe(world, dev_idx);

            if let Some(rate) = &mut telemetry.activation_rate {
                rate.observe(world.device_activation_consumed_total(dev_idx));
            }
        }

        for (zone_idx, zone) in compiled.formations.iter().enumerate() {
            if let Some(ft) = self.formations.get_mut(zone_idx) {
                ft.observe(world, zone);
            }
        }
    }

    /// 返回经去抖后的地区断电状态。
    pub fn power_outage(&self) -> bool {
        *self.power_outage.value()
    }

    /// 返回指定设备经去抖后的视觉运行状态。
    pub fn device_status(&self, dev_idx: usize) -> DeviceRunStatus {
        self.devices
            .get(dev_idx)
            .map_or(DeviceRunStatus::Passive, |d| *d.status.value())
    }

    /// 返回指定设备经去抖后的激活状态。
    pub fn device_activated(&self, dev_idx: usize) -> bool {
        self.devices
            .get(dev_idx)
            .is_some_and(|d| *d.activated.value())
    }

    /// 返回指定设备关联的环境状态列表。
    pub fn device_environments(&self, dev_idx: usize) -> Vec<DeviceEnvironmentFrame> {
        let Some(dev) = self.devices.get(dev_idx) else {
            return Vec::new();
        };
        dev.environments
            .iter()
            .map(|(&kind, state)| DeviceEnvironmentFrame {
                kind,
                active: *state.value(),
            })
            .collect()
    }

    /// 返回指定设备的当前/最近配方通道列表。
    pub fn device_channels(&self, world: &SimWorld, dev_idx: usize) -> Vec<ChannelProgressFrame> {
        self.devices
            .get(dev_idx)
            .map_or_else(Vec::new, |d| d.channels.project(world, dev_idx))
    }

    /// 汇总生产报表理论折算所用的近期配方缓存快照。
    ///
    /// 单通道设备取当前或最近一条；反应池取活跃通道与有界最近集合；阵列区取其
    /// 已记录的转化输入。缓存只做分类与去重，不读取实际产耗统计。
    pub(crate) fn theoretical_recipe_cache(&self) -> TheoreticalRecipeCache {
        TheoreticalRecipeCache {
            device_recipes: self
                .devices
                .iter()
                .map(|device| device.channels.cached_recipes())
                .collect(),
            formation_input_cells: self
                .formations
                .iter()
                .map(FormationZoneTelemetry::cached_input_cells)
                .collect(),
        }
    }

    /// 返回指定设备经 `Median-3` 滤波后的激活速度（无激活槽位为 `None`）。
    pub fn device_activation_speed_per_min(&self, dev_idx: usize) -> Option<u16> {
        self.devices
            .get(dev_idx)
            .and_then(|d| d.activation_rate.as_ref().map(RateWindow::rate_per_min))
    }

    /// 返回指定阵列区经去抖后的实际阵列状态。
    pub fn formation_actual(&self, zone_idx: usize) -> Option<FormationState> {
        self.formations.get(zone_idx).and_then(|f| f.actual())
    }

    /// 返回指定阵列区的粘性运行通道列表。
    pub fn formation_channels(
        &self,
        world: &SimWorld,
        zone_idx: usize,
    ) -> Vec<ChannelProgressFrame> {
        let Some(zone) = world.compiled().formations.get(zone_idx) else {
            return Vec::new();
        };
        self.formations
            .get(zone_idx)
            .map_or_else(Vec::new, |f| f.project_channels(world, zone))
    }
}

/// 判断设备是否带有需要统计速率的激活槽位。
fn has_activation_slot(dev: &CompiledDevice) -> bool {
    matches!(
        dev.behavior,
        DeviceBehavior::Machine {
            activation: Some(_),
            ..
        } | DeviceBehavior::EnvironmentEmitter { .. }
            | DeviceBehavior::FormationEmitter { .. }
    )
}

/// 计算单台设备在当前拍的瞬时原始运行状态。
pub fn raw_device_status(
    world: &SimWorld,
    dev: &CompiledDevice,
    st: &DeviceState,
) -> DeviceRunStatus {
    if dev.disabled {
        return DeviceRunStatus::Disabled;
    }
    if dev.requires_grid && (!dev.in_power_range || world.power_outage()) {
        return DeviceRunStatus::Unpowered;
    }
    match dev.behavior {
        DeviceBehavior::Passive => DeviceRunStatus::Passive,
        DeviceBehavior::Machine { .. }
        | DeviceBehavior::Reactor { .. }
        | DeviceBehavior::ThermalGenerator { .. } => {
            if st.channels.is_empty() {
                DeviceRunStatus::Idle
            } else if st.channels.iter().any(|ch| ch.remaining_ticks > 0) {
                DeviceRunStatus::Working
            } else {
                DeviceRunStatus::Blocked
            }
        }
        DeviceBehavior::EnvironmentEmitter { .. } | DeviceBehavior::FormationEmitter { .. } => {
            if st.is_activated() {
                DeviceRunStatus::Working
            } else {
                DeviceRunStatus::Idle
            }
        }
        DeviceBehavior::WarehouseUnloader { item } => {
            if item.is_some() {
                DeviceRunStatus::Working
            } else {
                DeviceRunStatus::Idle
            }
        }
        DeviceBehavior::RebuildingSupplyPort { quotas, .. } => {
            if quotas.iter().any(|quota| {
                world
                    .rebuilding_supply()
                    .get(&quota.item)
                    .copied()
                    .unwrap_or(0)
                    >= u64::from(quota.amount)
            }) {
                DeviceRunStatus::Working
            } else {
                DeviceRunStatus::Idle
            }
        }
        DeviceBehavior::ProtocolCore
        | DeviceBehavior::WarehouseLoader
        | DeviceBehavior::LocalStorage { .. }
        | DeviceBehavior::ConduitInlet { .. }
        | DeviceBehavior::ConduitOutlet { .. } => DeviceRunStatus::Working,
    }
}

/// 采集单台设备候选配方所需的全部环境类别及当前瞬时满足状态。
fn collect_device_environments(
    world: &SimWorld,
    dev: &CompiledDevice,
) -> BTreeMap<EnvironmentKind, bool> {
    let DeviceBehavior::Machine {
        candidate_recipes,
        covering_emitters,
        ..
    } = &dev.behavior
    else {
        return BTreeMap::new();
    };
    let mut envs = BTreeMap::new();
    for &recipe_id in candidate_recipes {
        if let Some(environment) = CATALOG.recipe(recipe_id).environment {
            envs.entry(environment.kind).or_insert(false);
        }
    }
    for (env, active) in &mut envs {
        *active = covering_emitters.iter().any(|&emitter_idx| {
            let emitter = &world.device_states()[emitter_idx];
            world.device_can_operate(emitter_idx)
                && emitter.is_activated()
                && emitter.active_environment == Some(*env)
        });
    }
    envs
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::Arc;

    use aic_data::{BuildingId, CATALOG, Direction, FormationPolarity, ItemId, RecipeId, RegionId};
    use aic_sim::{
        BaseFactory, BuildingPlacement, PathSegment, PowerMode, SimOptions, SimWorld,
        compile_region,
    };

    use super::*;
    use crate::session::protocol::ChannelHaltReason;

    fn place(kind: BuildingId, pos: [u16; 2]) -> BuildingPlacement {
        BuildingPlacement {
            kind,
            pos,
            rot: 0,
            mode: None,
            item: None,
            rate: None,
            limit: None,
            disabled: false,
            storage_mode: false,
            initial_items: BTreeMap::new(),
            formations: Vec::new(),
            auto_clear: false,
            outputs: BTreeMap::new(),
            source: None,
            sink: false,
        }
    }

    /// 校验单加工通道常驻显示当前配方，动态切换时由新配方覆盖。
    #[test]
    fn single_channel_keeps_one_recent_recipe_and_overwrites_on_dynamic_switch() {
        let base = CATALOG.base(RegionId::ValleyIv, "pass").unwrap();
        let mut refining = place(BuildingId::RefiningUnit, [4, 2]);
        refining.initial_items.insert(ItemId::OriginiumOre, 1);
        let factory = BaseFactory {
            buildings: vec![refining],
            ..BaseFactory::default()
        };
        let compiled = compile_region(RegionId::ValleyIv, &[(base, &factory)]).unwrap();
        let mut world = SimWorld::new(
            Arc::new(compiled),
            SimOptions {
                power_mode: PowerMode::Infinite,
                stop_on_blackout: false,
                ..SimOptions::default()
            },
        );
        let mut telemetry = SessionTelemetry::new(&world);

        // 第 1 拍启动源矿精炼
        assert!(world.step());
        telemetry.observe(&world);
        let channels = telemetry.device_channels(&world, 0);
        assert_eq!(channels.len(), 1);
        assert_eq!(channels[0].recipe, RecipeId::RefineOrigocrustFromOre);
        assert_eq!(channels[0].halt, None);

        // 跑超过 200 拍：单槽最近配方继续保留且精确诊断原材料缺失，不按时间过期或累计旧配方
        for _ in 0..200 {
            assert!(world.step());
            telemetry.observe(&world);
        }
        let halted = telemetry.device_channels(&world, 0);
        assert_eq!(halted.len(), 1, "单通道只保留一个最近配方槽位");
        assert_eq!(halted[0].recipe, RecipeId::RefineOrigocrustFromOre);
        assert_eq!(halted[0].halt, Some(ChannelHaltReason::MissingInputs));
        assert_eq!(halted[0].missing_inputs, vec![ItemId::OriginiumOre]);

        // 混料切换到新配方（紫晶矿 -> 紫晶纤维）：立即覆盖旧记录并无延迟进入运行态
        let mut save = world.capture_save(BTreeMap::from([("pass".to_string(), factory)]));
        save.runtime
            .as_mut()
            .unwrap()
            .devices
            .iter_mut()
            .find(|d| d.kind == BuildingId::RefiningUnit)
            .unwrap()
            .inputs
            .push(aic_sim::save::SlotSnapshot {
                item: ItemId::AmethystOre,
                count: 1,
            });
        let mut world2 = save
            .into_world(SimOptions {
                power_mode: PowerMode::Infinite,
                stop_on_blackout: false,
                ..SimOptions::default()
            })
            .unwrap();
        let mut telemetry2 = SessionTelemetry::new(&world2);
        // 读档瞬间保留上次配方
        assert_eq!(
            telemetry2.device_channels(&world2, 0)[0].recipe,
            RecipeId::RefineOrigocrustFromOre
        );
        assert!(world2.step());
        telemetry2.observe(&world2);
        let switched = telemetry2.device_channels(&world2, 0);
        assert_eq!(switched.len(), 1);
        assert_eq!(
            switched[0].recipe,
            RecipeId::RefineAmethystFiber,
            "动态配方启动时应立即覆盖旧配方"
        );
        assert_eq!(switched[0].halt, None, "动态配方切换后应零延迟进入运行态");
    }

    /// 重建供应端口投影共享仓库与三种交付配方，并分别报告缺料状态。
    #[test]
    fn rebuilding_supply_port_projects_shared_buffer_and_three_delivery_channels() {
        use aic_data::REBUILDING_SUPPLY_QUOTAS;

        let base = CATALOG.base(RegionId::Wuling, "city").unwrap();
        let factory = BaseFactory {
            buildings: vec![place(BuildingId::RebuildingSupplyPort, [4, 2])],
            ..BaseFactory::default()
        };
        let compiled = compile_region(RegionId::Wuling, &[(base, &factory)]).unwrap();
        let empty_world = SimWorld::new(
            Arc::new(compiled),
            SimOptions {
                power_mode: PowerMode::Infinite,
                stop_on_blackout: false,
                ..SimOptions::default()
            },
        );
        let empty_telemetry = SessionTelemetry::new(&empty_world);
        assert_eq!(empty_telemetry.device_status(0), DeviceRunStatus::Idle);

        let mut save = empty_world.capture_save(BTreeMap::from([("city".to_string(), factory)]));
        save.runtime.as_mut().unwrap().rebuilding_supply = REBUILDING_SUPPLY_QUOTAS
            .iter()
            .enumerate()
            .filter(|(index, _)| *index != 0)
            .map(|(_, quota)| (quota.item, u64::from(quota.amount)))
            .collect();
        let world = save
            .into_world(SimOptions {
                power_mode: PowerMode::Infinite,
                stop_on_blackout: false,
                ..SimOptions::default()
            })
            .unwrap();
        let telemetry = SessionTelemetry::new(&world);
        assert_eq!(telemetry.device_status(0), DeviceRunStatus::Working);
        let detail = crate::session::projection::project_device_detail(
            &world,
            &telemetry,
            RegionId::Wuling,
            "city",
            [4, 2],
        )
        .expect("应能投影重建供应端口运行详情");
        let crate::session::protocol::DeviceRuntimeState::Device { inputs, .. } = detail.state
        else {
            panic!("重建供应端口应使用状态设备详情");
        };
        assert_eq!(inputs.len(), 2, "运行详情应直接投影共享仓库中的两种存料");
        let channels = telemetry.device_channels(&world, 0);
        assert_eq!(channels.len(), 1, "重建供应端口应投影为单条联合交付通道");
        assert_eq!(channels[0].recipe, aic_data::REBUILDING_SUPPLY_RECIPE);
        assert_eq!(channels[0].total_ticks, 20);
        assert_eq!(channels[0].halt, Some(ChannelHaltReason::MissingInputs));
        assert_eq!(
            channels[0].missing_inputs,
            vec![REBUILDING_SUPPLY_QUOTAS[0].item],
            "缺第一项任务物品时应标明缺失该项"
        );
    }

    /// 校验阵列区通道达到 100% 转化后仍保持稳定，不瞬间闪回。
    #[test]
    fn formation_zone_channel_does_not_flicker_after_100_pct_conversion() {
        let base = CATALOG.base(RegionId::Wuling, "city").unwrap();
        let mut forge = place(BuildingId::ForgeOfLuminance, [2, 2]);
        forge.formations = vec![FormationPolarity::Light];
        // 东侧阵列区 [11..16, 1..6] 放 1 条 5 格传送带
        let factory = BaseFactory {
            buildings: vec![forge],
            belts: vec![PathSegment {
                dir_in: Direction::West,
                dir_out: Direction::East,
                pts: vec![[11, 3], [15, 3]],
            }],
            ..BaseFactory::default()
        };
        let compiled = compile_region(RegionId::Wuling, &[(base, &factory)]).unwrap();
        let world = SimWorld::new(
            Arc::new(compiled),
            SimOptions {
                power_mode: PowerMode::Infinite,
                stop_on_blackout: false,
                ..SimOptions::default()
            },
        );

        // 注入明晦炉激活能量 + 1 件已转化产物在带格上（模拟 4 阶 100% 转化后区内只剩产物）
        let mut save = world.capture_save(BTreeMap::from([("city".to_string(), factory)]));
        let runtime = save.runtime.as_mut().unwrap();
        runtime.devices.push(aic_sim::save::DeviceSnapshot {
            zone: "city".to_string(),
            kind: BuildingId::ForgeOfLuminance,
            pos: [2, 2],
            inputs: Vec::new(),
            outputs: Vec::new(),
            activation: Vec::new(),
            activation_energy: 60,
            active_environment: None,
            channels: Vec::new(),
            recent_recipes: vec![aic_sim::RecentRecipe {
                recipe: RecipeId::RunForgeOfLuminance,
                last_active_tick: 0,
            }],
            out_cursor: 0,
            port_cooldowns: Vec::new(),
        });
        let belt_node = &world.compiled().nodes[0];
        runtime.nodes.push(aic_sim::save::NodeSnapshot {
            zone: "city".to_string(),
            channel: belt_node.channel,
            kind: belt_node.kind,
            start_pos: belt_node.start_pos,
            end_pos: belt_node.end_pos,
            cell_len: belt_node.cell_len,
            out_cursor: 0,
            in_cursor: 0,
            window_quota: 0,
            window_rem: 0,
            total_passed: 0,
            cells: vec![aic_sim::save::CellSnapshot {
                offset: 0,
                item: ItemId::Luminarite,
                cooldown: 4,
            }],
        });
        let mut world = save
            .into_world(SimOptions {
                power_mode: PowerMode::Infinite,
                stop_on_blackout: false,
                ..SimOptions::default()
            })
            .unwrap();
        let mut telemetry = SessionTelemetry::new(&world);

        // 推进 15 拍：即使区内仅有转化产物且随后流出，在完整转化周期内也不应闪烁消失或报错
        for tick in 0..15 {
            assert!(world.step());
            telemetry.observe(&world);
            let chs = telemetry.formation_channels(&world, 0);
            assert_eq!(chs.len(), 1, "第 {tick} 拍阵列运行通道不得消失闪烁");
            assert_eq!(chs[0].recipe, RecipeId::FormLuminariteT1);
            assert_eq!(chs[0].halt, None, "第 {tick} 拍短空窗内应保持运行态");
        }
    }

    /// 校验反应池与单通道设备的近期配方均随存档持久化，且空闲满 10 分钟后自动淘汰。
    #[test]
    fn recent_recipes_persist_for_reactor_and_expire_after_ten_minutes() {
        use aic_sim::RECENT_RECIPE_TTL_TICKS;

        let base = CATALOG.base(RegionId::Wuling, "city").unwrap();
        let mut reactor = place(BuildingId::ReactorCrucible, [4, 4]);
        reactor.mode = Some(aic_data::BuildingMode::Liquid);
        reactor.initial_items.insert(ItemId::Xiranite, 1);
        reactor.initial_items.insert(ItemId::WaterClean, 1);
        let factory = BaseFactory {
            buildings: vec![reactor],
            ..BaseFactory::default()
        };
        let compiled = compile_region(RegionId::Wuling, &[(base, &factory)]).unwrap();
        let mut world = SimWorld::new(
            Arc::new(compiled),
            SimOptions {
                power_mode: PowerMode::Infinite,
                stop_on_blackout: false,
                ..SimOptions::default()
            },
        );
        // 跑几拍让反应池至少启动并完成一条配方后回到空闲。
        for _ in 0..8 {
            assert!(world.step());
        }
        assert!(
            !world.device_states()[0].recent_recipes.is_empty(),
            "反应池运行后应记录近期配方"
        );
        let expected_recipe = world.device_states()[0].recent_recipes[0].recipe;

        // 存档并重新加载：反应池的非活跃近期配方应完整恢复，且报表缓存仍能读到它。
        let save = world.capture_save(BTreeMap::from([("city".to_string(), factory)]));
        let mut reloaded = save
            .into_world(SimOptions {
                power_mode: PowerMode::Infinite,
                stop_on_blackout: false,
                ..SimOptions::default()
            })
            .expect("反应池存档重装应成功");
        let mut telemetry = SessionTelemetry::new(&reloaded);
        assert_eq!(
            telemetry.theoretical_recipe_cache().device_recipes[0],
            vec![expected_recipe],
            "读档后反应池近期配方应无缝保留并参与理论折算"
        );

        // 再继续空闲满 10 分钟：物理状态与观测层均应自动淘汰该历史配方。
        for _ in 0..=RECENT_RECIPE_TTL_TICKS {
            assert!(reloaded.step());
            telemetry.observe(&reloaded);
        }
        assert!(
            reloaded.device_states()[0].recent_recipes.is_empty(),
            "空闲满 10 分钟后存档级近期配方应自动淘汰"
        );
        assert!(
            telemetry.theoretical_recipe_cache().device_recipes[0].is_empty(),
            "空闲满 10 分钟后观测层与理论缓存应同步淘汰该配方"
        );
    }
}
