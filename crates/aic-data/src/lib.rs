//! `aic-data` —— 终末地工业（AIC）内置静态游戏数据底座。
//!
//! 本 crate 作为整个工作区的**单一事实来源（Single Source of Truth）**：
//! - 所有物品、建筑、配方、默认配方优先级与地区预设均以强类型 Rust 静态常量编译进内核；
//! - 运行时不依赖任何外部 JSON 文件，支持零分配快速检索；
//! - 内置完整性单元测试，在编译和测试期即拦截无效端口、不兼容模式、重复 ID 等数据错误。

pub mod buildings;
pub mod ids;
pub mod items;
pub mod priorities;
pub mod recipes;
pub mod regions;
pub mod types;

pub use ids::{BuildingId, ItemId, RecipeId, RegionId};
pub use types::{
    BaseAreaDef, BuildingCategory, BuildingDef, BuildingMode, Direction, EnvironmentCoverage,
    EnvironmentKind, EnvironmentRequirement, GameVersion, ItemAmount, ItemCategory, ItemDef,
    ItemMatter, OverflowPolicy, PortDef, PortFlow, PortKind, PriorityRule, RateAmount, RecipeDef,
    RecipeKind, RegionDef,
};

/// 只读静态游戏数据目录，提供全量数据的统一查询入口。
#[derive(Debug, Clone, Copy, Default)]
pub struct Catalog;

/// 全局静态目录单例，供规划器、仿真器与命令行直接调用。
pub const CATALOG: Catalog = Catalog;

impl Catalog {
    /// 返回全量物品定义切片。
    pub fn items(&self) -> &'static [ItemDef] {
        items::ITEMS
    }

    /// 按官方 8 大建筑分类顺序迭代全量建筑定义。
    pub fn buildings(&self) -> impl Iterator<Item = &'static BuildingDef> {
        buildings::BUILDING_GROUPS
            .iter()
            .flat_map(|group| group.iter())
    }

    /// 返回全量地区预设切片。
    pub fn regions(&self) -> &'static [RegionDef] {
        regions::REGIONS
    }

    /// 返回显式声明的默认配方优先级规则切片。
    pub fn priorities(&self) -> &'static [PriorityRule] {
        priorities::DEFAULT_PRIORITIES
    }

    /// 按具体设备分组顺序迭代全量配方定义。
    pub fn recipes(&self) -> impl Iterator<Item = &'static RecipeDef> {
        recipes::RECIPE_GROUPS.iter().flat_map(|group| group.iter())
    }

    /// 按强类型 ID 获取物品定义（单元测试保证所有枚举项必存在）。
    pub fn item(&self, id: ItemId) -> &'static ItemDef {
        items::ITEMS
            .iter()
            .find(|def| def.id == id)
            .expect("每个 ItemId 枚举项都必须在 ITEMS 表中注册")
    }

    /// 按强类型 ID 获取建筑定义（单元测试保证所有枚举项必存在）。
    pub fn building(&self, id: BuildingId) -> &'static BuildingDef {
        self.buildings()
            .find(|def| def.id == id)
            .expect("每个 BuildingId 枚举项都必须在 BUILDING_GROUPS 中注册")
    }

    /// 按强类型 ID 获取配方定义（单元测试保证所有枚举项必存在）。
    pub fn recipe(&self, id: RecipeId) -> &'static RecipeDef {
        self.recipes()
            .find(|def| def.id == id)
            .expect("每个 RecipeId 枚举项都必须在 RECIPE_GROUPS 中注册")
    }

    /// 按强类型 ID 获取地区预设（单元测试保证所有枚举项必存在）。
    pub fn region(&self, id: RegionId) -> &'static RegionDef {
        regions::REGIONS
            .iter()
            .find(|def| def.id == id)
            .expect("每个 RegionId 枚举项都必须在 REGIONS 表中注册")
    }

    /// 按英文 ID、精确中文名或模糊子串查找单个物品（精确匹配优先）。
    pub fn find_item(&self, query: &str) -> Option<&'static ItemDef> {
        let q = query.trim();
        if let Some(exact) = items::ITEMS
            .iter()
            .find(|i| i.id.as_str().eq_ignore_ascii_case(q) || i.name == q)
        {
            return Some(exact);
        }
        let lower = q.to_lowercase();
        items::ITEMS
            .iter()
            .find(|i| i.id.as_str().contains(&lower) || i.name.contains(q))
    }

    /// 按英文 ID 或中文名子串检索所有匹配的物品；关键字为空时返回全部物品。
    pub fn search_items(&self, query: &str) -> Vec<&'static ItemDef> {
        let q = query.trim();
        if q.is_empty() {
            return items::ITEMS.iter().collect();
        }
        let lower = q.to_lowercase();
        items::ITEMS
            .iter()
            .filter(|i| i.id.as_str().contains(&lower) || i.name.contains(q))
            .collect()
    }

    /// 按英文 ID、精确中文名或模糊子串查找单个建筑（精确匹配优先）。
    pub fn find_building(&self, query: &str) -> Option<&'static BuildingDef> {
        let q = query.trim();
        if let Some(exact) = self
            .buildings()
            .find(|b| b.id.as_str().eq_ignore_ascii_case(q) || b.name == q)
        {
            return Some(exact);
        }
        let lower = q.to_lowercase();
        self.buildings()
            .find(|b| b.id.as_str().contains(&lower) || b.name.contains(q))
    }

    /// 按英文 ID、精确中文名或模糊子串查找单个配方（精确匹配优先）。
    pub fn find_recipe(&self, query: &str) -> Option<&'static RecipeDef> {
        let q = query.trim();
        if let Some(exact) = self
            .recipes()
            .find(|r| r.id.as_str().eq_ignore_ascii_case(q) || r.name == q)
        {
            return Some(exact);
        }
        let lower = q.to_lowercase();
        self.recipes()
            .find(|r| r.id.as_str().contains(&lower) || r.name.contains(q))
    }

    /// 按英文 ID 或精确中文名查找地区预设。
    pub fn find_region(&self, query: &str) -> Option<&'static RegionDef> {
        let q = query.trim();
        regions::REGIONS
            .iter()
            .find(|r| r.id.as_str().eq_ignore_ascii_case(q) || r.name == q)
    }

    /// 查询所有对指定物品**净产出为正**（`输出速率 > 输入速率`）的生产配方。
    ///
    /// 该条件自动排除“吃 1 返 0.2”这类局部返料阵列配方，防止它们被误当作主生产路线。
    pub fn recipes_producing(&self, item: ItemId) -> Vec<&'static RecipeDef> {
        self.recipes()
            .filter(|r| r.output_rate_per_min(item) > r.input_rate_per_min(item))
            .collect()
    }

    /// 获取指定物品的默认有序候选配方列表。
    ///
    /// 严格优先采用 `priorities.rs` 中显式写死的优先级顺序，再补充其余未列出的净产出配方。
    pub fn default_recipes_for(&self, item: ItemId) -> Vec<RecipeId> {
        let mut ordered = Vec::new();
        if let Some(rule) = priorities::DEFAULT_PRIORITIES
            .iter()
            .find(|p| p.item == item)
        {
            ordered.extend_from_slice(rule.recipes);
        }
        for recipe in self.recipes_producing(item) {
            if !ordered.contains(&recipe.id) {
                ordered.push(recipe.id);
            }
        }
        ordered
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// 校验所有 ItemId 枚举项与 ITEMS 表一一对应且无重复。
    #[test]
    fn all_items_exist_uniquely() {
        assert_eq!(CATALOG.items().len(), ItemId::COUNT);
        let mut seen = HashSet::new();
        for def in CATALOG.items() {
            assert!(seen.insert(def.id), "发现重复注册的物品标识：{:?}", def.id);
            assert!(!def.name.is_empty(), "物品 {:?} 缺少中文名称", def.id);
        }
        for &id in ItemId::ALL {
            assert_eq!(CATALOG.item(id).id, id);
        }
    }

    /// 校验所有建筑均唯一注册，且端口坐标与端口模式合法。
    #[test]
    fn all_buildings_exist_with_valid_ports() {
        let all: Vec<_> = CATALOG.buildings().collect();
        assert_eq!(all.len(), BuildingId::COUNT);
        let mut seen = HashSet::new();
        for b in all {
            assert!(seen.insert(b.id), "发现重复注册的建筑标识：{:?}", b.id);
            assert!(b.width > 0 && b.height > 0, "建筑 {:?} 占地尺寸必须大于 0", b.id);
            assert!(!b.modes.is_empty(), "建筑 {:?} 至少需要声明一种运行模式", b.id);
            for port in b.ports {
                assert!(
                    port.x < b.width && port.y < b.height,
                    "建筑 {:?}（{}×{}）的端口坐标 ({},{}) 越界",
                    b.id,
                    b.width,
                    b.height,
                    port.x,
                    port.y
                );
                if let Some(m) = port.mode {
                    assert!(
                        b.modes.contains(&m),
                        "建筑 {:?} 的端口模式 {:?} 未在设备支持的模式列表中声明",
                        b.id,
                        m
                    );
                }
            }
            if let Some(cov) = b.coverage {
                let _ = CATALOG.recipe(cov.maintenance_recipe);
            }
        }
    }

    /// 校验所有配方均唯一注册，周期为正，且设备、模式、输入输出引用有效。
    #[test]
    fn all_recipes_are_valid_and_unique() {
        let all: Vec<_> = CATALOG.recipes().collect();
        assert_eq!(all.len(), RecipeId::COUNT);
        let mut seen = HashSet::new();
        for r in all {
            assert!(seen.insert(r.id), "发现重复注册的配方标识：{:?}", r.id);
            assert!(r.duration_secs > 0.0, "配方 {:?} 的制作周期必须大于 0", r.id);
            assert!(!r.buildings.is_empty(), "配方 {:?} 必须至少指定一台执行设备", r.id);
            for &b in r.buildings {
                let building = CATALOG.building(b);
                if let Some(req_mode) = r.building_mode {
                    assert!(
                        building.modes.contains(&req_mode),
                        "配方 {:?} 要求运行模式 {:?}，但设备 {:?} 不支持该模式",
                        r.id,
                        req_mode,
                        b
                    );
                }
            }
            for i in r.inputs {
                assert!(i.amount > 0.0, "配方 {:?} 存在非正输入量", r.id);
                let _ = CATALOG.item(i.item);
            }
            for o in r.outputs {
                assert!(o.amount > 0.0, "配方 {:?} 存在非正输出量", r.id);
                let _ = CATALOG.item(o.item);
            }
            for m in r.activation_inputs {
                assert!(m.per_min > 0.0, "配方 {:?} 存在非正激活消耗速率", r.id);
                let _ = CATALOG.item(m.item);
            }
            if let Some(env) = r.environment {
                assert!(env.units > 0, "配方 {:?} 环境需求单位数必须大于 0", r.id);
                let _ = CATALOG.building(env.emitter);
            }
        }
    }

    /// 校验默认优先级规则中列出的配方均确实产出对应物品。
    #[test]
    fn priority_rules_only_reference_producing_recipes() {
        for rule in CATALOG.priorities() {
            for &recipe_id in rule.recipes {
                let recipe = CATALOG.recipe(recipe_id);
                assert!(
                    recipe.output_rate_per_min(rule.item) > 0.0,
                    "物品 {:?} 的默认优先级规则错误引用了不产出该物品的配方 {:?}",
                    rule.item,
                    recipe_id
                );
            }
        }
    }

    /// 校验局部返料型阵列配方不会被误识别为原料的主生产配方。
    #[test]
    fn return_loop_recipes_are_not_primary_producers() {
        let xiranite_producers: Vec<RecipeId> = CATALOG
            .recipes_producing(ItemId::Xiranite)
            .into_iter()
            .map(|r| r.id)
            .collect();
        assert!(!xiranite_producers.contains(&RecipeId::FormEquiraniteT2));
        assert!(xiranite_producers.contains(&RecipeId::XiraniteFromCarbon));
    }

    /// 校验各建筑分类与各设备配方表均严格按引入版本 `v1.0 → v1.7` 非递减排列。
    #[test]
    fn buildings_and_recipes_follow_version_order() {
        for group in buildings::BUILDING_GROUPS {
            for pair in group.windows(2) {
                assert!(
                    pair[0].introduced_in <= pair[1].introduced_in,
                    "建筑排序违反版本先后顺序：{:?} ({}) 排在了 {:?} ({}) 之前",
                    pair[0].id,
                    pair[0].introduced_in,
                    pair[1].id,
                    pair[1].introduced_in
                );
            }
        }
        for group in recipes::RECIPE_GROUPS {
            for pair in group.windows(2) {
                assert!(
                    pair[0].introduced_in <= pair[1].introduced_in,
                    "配方排序违反版本先后顺序：{:?} ({}) 排在了 {:?} ({}) 之前",
                    pair[0].id,
                    pair[0].introduced_in,
                    pair[1].id,
                    pair[1].introduced_in
                );
            }
        }
    }

    /// 校验所有地区预设存在且至少包含一个可建造基地。
    #[test]
    fn all_regions_exist_and_have_bases() {
        assert_eq!(CATALOG.regions().len(), RegionId::COUNT);
        for &id in RegionId::ALL {
            let region = CATALOG.region(id);
            assert!(!region.bases.is_empty(), "地区 {:?} 缺少基地配置", id);
        }
    }
}
