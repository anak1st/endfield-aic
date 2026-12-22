//! 设备候选配方查询、原料白名单与预装启动物料（`initial_items`）统一校验规则。
//!
//! 本模块仅依赖 `aic-data` 与 `primitives`，供 `factory::validate` 与 `compiler::devices`
//! 共同复用，保证静态校验与编译运行态执行完全一致的接收与容量契约。

use std::collections::BTreeMap;

use aic_data::{
    BuildingDef, BuildingId, BuildingMode, BuildingRole, CATALOG, ItemId, ItemMatter, RecipeId,
    WarehouseRole,
};

use crate::primitives::{ACTIVATION_BUFFER_CAP, ItemBuffer, SlotLimit, matter_label};

/// 返回本地存储类设备（储存箱 / 储液罐 / 储气罐）允许存放的物品物态。
pub(crate) fn stash_accepted_matter(def: &BuildingDef) -> Option<ItemMatter> {
    match def.role {
        BuildingRole::Warehouse(WarehouseRole::Stash { .. }) => Some(ItemMatter::Solid),
        BuildingRole::Warehouse(WarehouseRole::Tank { .. }) => {
            if def.modes.contains(&BuildingMode::Liquid) {
                Some(ItemMatter::Liquid)
            } else if def.modes.contains(&BuildingMode::Gas) {
                Some(ItemMatter::Gas)
            } else {
                Some(ItemMatter::Solid)
            }
        }
        _ => None,
    }
}

/// 查询设备在指定运行模式下可自动执行的常规/发电配方列表。
///
/// 排序规则：依赖特定环境的配方优先于无环境配方，多原料配方优先于少原料配方，
/// 避免高阶配方原料齐全时被低阶子集配方抢占开机。
pub(crate) fn recipes_for_device(kind: BuildingId, mode: BuildingMode) -> Vec<RecipeId> {
    let mut list: Vec<RecipeId> = CATALOG
        .recipes()
        .filter(|r| {
            r.buildings.contains(&kind)
                && r.building_mode.is_none_or(|req| req == mode)
                && !r.kind.is_extraction()
                && !r.kind.is_formation()
                && !r.kind.is_environment_maintenance()
                && !r.kind.is_delivery()
        })
        .map(|r| r.id)
        .collect();
    list.sort_by(|&a, &b| {
        let ra = CATALOG.recipe(a);
        let rb = CATALOG.recipe(b);
        rb.environment
            .is_some()
            .cmp(&ra.environment.is_some())
            .then_with(|| rb.inputs.len().cmp(&ra.inputs.len()))
    });
    list
}

/// 查询气体环境发射器在指定运行模式下可执行的气体维持配方列表。
pub(crate) fn environment_maintenance_recipes_for_device(
    kind: BuildingId,
    mode: BuildingMode,
) -> Vec<RecipeId> {
    CATALOG
        .recipes()
        .filter(|r| {
            r.buildings.contains(&kind)
                && r.building_mode.is_none_or(|req| req == mode)
                && r.kind.is_environment_maintenance()
        })
        .map(|r| r.id)
        .collect()
}

/// 查询明晦炉在指定运行模式下可执行的阵列维持配方列表。
pub(crate) fn formation_maintenance_recipes_for_device(
    kind: BuildingId,
    mode: BuildingMode,
) -> Vec<RecipeId> {
    CATALOG
        .recipes()
        .filter(|r| {
            r.buildings.contains(&kind)
                && r.building_mode.is_none_or(|req| req == mode)
                && r.kind.is_formation_maintenance()
        })
        .map(|r| r.id)
        .collect()
}

/// 根据候选配方列表汇总允许送入设备的原料白名单位图。
pub(crate) fn input_whitelist(recipes: &[RecipeId]) -> [bool; ItemId::COUNT] {
    let mut mask = [false; ItemId::COUNT];
    for &rid in recipes {
        for input in CATALOG.recipe(rid).inputs {
            mask[input.item.index()] = true;
        }
    }
    mask
}

/// 设备预装物料（`initial_items`）使用的统一缓冲容量模型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InitialBufferModel {
    /// 多槽共享堆叠缓冲（协议储存箱、储液/储气罐）。
    Slotted {
        /// 单槽堆叠上限。
        slot_cap: u32,
        /// 总槽位数。
        slot_count: usize,
    },
    /// 每种物品独占一格的缓冲（常规生产机、反应池、热能池）。
    Distinct {
        /// 单格堆叠上限。
        slot_cap: u32,
        /// 槽位分配约束。
        limit: SlotLimit,
    },
    /// 激活口专用单槽缓冲（气体散布机、明晦炉）。
    Activation {
        /// 激活槽容量上限。
        cap: u32,
    },
}

/// 返回建筑在指定运行模式下预装物料对应的统一缓冲容量模型；不支持预装时返回 `None`。
pub fn initial_items_buffer_model(
    def: &BuildingDef,
    mode: BuildingMode,
) -> Option<InitialBufferModel> {
    match def.role {
        BuildingRole::Warehouse(WarehouseRole::Stash {
            slot_count,
            slot_cap,
            ..
        }) => Some(InitialBufferModel::Slotted {
            slot_cap,
            slot_count: usize::from(slot_count),
        }),
        BuildingRole::Warehouse(WarehouseRole::Tank { capacity }) => {
            Some(InitialBufferModel::Slotted {
                slot_cap: capacity,
                slot_count: 1,
            })
        }
        BuildingRole::Machine { slot_cap, .. } => {
            let layout = def.machine_slot_layout(mode)?;
            Some(InitialBufferModel::Distinct {
                slot_cap,
                limit: SlotLimit::Separate(layout.input),
            })
        }
        BuildingRole::Reactor {
            slot_cap,
            shared_slots,
            ..
        } => Some(InitialBufferModel::Distinct {
            slot_cap,
            limit: SlotLimit::Shared(usize::from(shared_slots)),
        }),
        BuildingRole::ThermalGenerator { slot_cap } => Some(InitialBufferModel::Distinct {
            slot_cap,
            limit: SlotLimit::single(),
        }),
        BuildingRole::EnvironmentEmitter | BuildingRole::FormationEmitter => {
            Some(InitialBufferModel::Activation {
                cap: ACTIVATION_BUFFER_CAP,
            })
        }
        _ => None,
    }
}

/// 校验整份 `initial_items` 预装物料的接收白名单、单槽容量与槽位数约束。
///
/// 静态校验与 `SimWorld::new` 复用同一容量模型，保证校验通过的配置不会在初始化阶段静默丢料。
pub fn validate_initial_items(
    def: &BuildingDef,
    mode: BuildingMode,
    initial_items: &BTreeMap<ItemId, u32>,
) -> Vec<String> {
    if initial_items.is_empty() {
        return Vec::new();
    }
    let Some(model) = initial_items_buffer_model(def, mode) else {
        return vec!["不支持预装启动物料（initial_items）".to_string()];
    };
    let mut errors = Vec::new();
    let mut simulated = ItemBuffer::default();
    for (&item, &count) in initial_items {
        if count == 0 {
            continue;
        }
        if let Err(reason) = check_initial_item_acceptance(def, Some(mode), item) {
            errors.push(reason);
            continue;
        }
        let ok = match model {
            InitialBufferModel::Slotted {
                slot_cap,
                slot_count,
            } => simulated.try_add_slotted(item, count, slot_cap, slot_count),
            InitialBufferModel::Distinct { slot_cap, limit } => {
                simulated.try_add(item, count, slot_cap, limit)
            }
            InitialBufferModel::Activation { cap } => {
                simulated.try_add(item, count, cap, SlotLimit::single())
            }
        };
        if !ok {
            let item_name = CATALOG.item(item).name;
            let detail = match model {
                InitialBufferModel::Slotted {
                    slot_cap,
                    slot_count,
                } => format!(
                    "预装物料「{item_name}」x{count} 超出缓冲容量（共 {slot_count} 槽，单槽上限 {slot_cap}）"
                ),
                InitialBufferModel::Distinct { slot_cap, .. } => format!(
                    "预装物料「{item_name}」x{count} 超出单槽上限（{slot_cap}）或可用槽位数"
                ),
                InitialBufferModel::Activation { cap } => {
                    format!("预装激活物料「{item_name}」x{count} 超出激活槽上限（{cap}）或单槽限制")
                }
            };
            errors.push(detail);
        }
    }
    errors
}

/// 统一校验单条 `initial_items` 预装物料是否符合该建筑及运行模式的接收契约。
pub fn check_initial_item_acceptance(
    def: &BuildingDef,
    mode: Option<BuildingMode>,
    item: ItemId,
) -> Result<(), String> {
    let resolved_mode = mode.unwrap_or_else(|| def.default_mode());
    let item_def = CATALOG.item(item);
    match def.role {
        BuildingRole::Warehouse(WarehouseRole::Stash { .. } | WarehouseRole::Tank { .. }) => {
            if let Some(accepted_matter) = stash_accepted_matter(def)
                && item_def.matter() != accepted_matter
            {
                return Err(format!(
                    "仅允许预装{}物品，不支持「{}」",
                    matter_label(accepted_matter),
                    item_def.name
                ));
            }
            Ok(())
        }
        BuildingRole::Machine { .. } => {
            let recipes = recipes_for_device(def.id, resolved_mode);
            let accepted = input_whitelist(&recipes);
            if !accepted[item.index()] {
                return Err(format!(
                    "在当前运行模式下不接收预装原料「{}」",
                    item_def.name
                ));
            }
            Ok(())
        }
        BuildingRole::Reactor { .. } => {
            if item_def.matter.is_solid() {
                return Ok(());
            }
            let recipes = recipes_for_device(def.id, resolved_mode);
            let accepted_pipe = input_whitelist(&recipes);
            if !accepted_pipe[item.index()] {
                return Err(format!(
                    "在当前运行模式下不接收预装流体/气体「{}」",
                    item_def.name
                ));
            }
            Ok(())
        }
        BuildingRole::ThermalGenerator { .. } => {
            let recipes = recipes_for_device(def.id, resolved_mode);
            let accepted_fuels = input_whitelist(&recipes);
            if !accepted_fuels[item.index()] {
                return Err(format!("仅允许预装合法燃料，不支持「{}」", item_def.name));
            }
            Ok(())
        }
        BuildingRole::EnvironmentEmitter => {
            let recipes = environment_maintenance_recipes_for_device(def.id, resolved_mode);
            let accepted_gases = input_whitelist(&recipes);
            if !accepted_gases[item.index()] {
                return Err(format!(
                    "在当前运行模式下不接收预装环境气体「{}」",
                    item_def.name
                ));
            }
            Ok(())
        }
        BuildingRole::FormationEmitter => {
            let recipes = formation_maintenance_recipes_for_device(def.id, resolved_mode);
            let accepted_gases = input_whitelist(&recipes);
            if !accepted_gases[item.index()] {
                return Err(format!(
                    "在当前运行模式下不接收预装阵列维持气体「{}」",
                    item_def.name
                ));
            }
            Ok(())
        }
        _ => Err("不支持预装启动物料（initial_items）".to_string()),
    }
}
