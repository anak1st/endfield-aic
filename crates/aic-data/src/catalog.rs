//! 只读静态游戏数据查询目录（`Catalog` / `CATALOG`）。
//!
//! 统一封装对物品、建筑、配方、默认配方优先级与地区预设的零分配迭代与按名称/ID 检索入口，
//! 供 `aic-planner`、`aic-sim` 与 `aic-cli` 直接调用。

use std::sync::OnceLock;

use crate::buildings::{self, BuildingDef, BuildingId};
use crate::items::{self, ItemDef, ItemId};
use crate::recipes::{self, CompositeRecipeDef, PriorityRule, RecipeDef, RecipeId};
use crate::regions::{self, BaseAreaDef, RegionDef, RegionId};

/// 惰性构建的 O(1) 物品索引表（按 `ItemId::index()` 直接寻址）。
fn item_index() -> &'static [&'static ItemDef; ItemId::COUNT] {
    static INDEX: OnceLock<[&'static ItemDef; ItemId::COUNT]> = OnceLock::new();
    INDEX.get_or_init(|| {
        let mut table: [Option<&'static ItemDef>; ItemId::COUNT] = [None; ItemId::COUNT];
        for def in items::ITEM_GROUPS.iter().flat_map(|g| g.iter()) {
            table[def.id.index()] = Some(def);
        }
        table.map(|slot| slot.expect("每个 ItemId 枚举项都必须在 ITEM_GROUPS 中注册"))
    })
}

/// 惰性构建的 O(1) 建筑索引表（按 `BuildingId::index()` 直接寻址）。
fn building_index() -> &'static [&'static BuildingDef; BuildingId::COUNT] {
    static INDEX: OnceLock<[&'static BuildingDef; BuildingId::COUNT]> = OnceLock::new();
    INDEX.get_or_init(|| {
        let mut table: [Option<&'static BuildingDef>; BuildingId::COUNT] =
            [None; BuildingId::COUNT];
        for def in buildings::BUILDING_GROUPS.iter().flat_map(|g| g.iter()) {
            table[def.id.index()] = Some(def);
        }
        table.map(|slot| slot.expect("每个 BuildingId 枚举项都必须在 BUILDING_GROUPS 中注册"))
    })
}

/// 惰性构建的 O(1) 配方索引表（按 `RecipeId::index()` 直接寻址）。
fn recipe_index() -> &'static [&'static RecipeDef; RecipeId::COUNT] {
    static INDEX: OnceLock<[&'static RecipeDef; RecipeId::COUNT]> = OnceLock::new();
    INDEX.get_or_init(|| {
        let mut table: [Option<&'static RecipeDef>; RecipeId::COUNT] = [None; RecipeId::COUNT];
        for def in recipes::RECIPE_GROUPS.iter().flat_map(|g| g.iter()) {
            table[def.id.index()] = Some(def);
        }
        table.map(|slot| slot.expect("每个 RecipeId 枚举项都必须在 RECIPE_GROUPS 中注册"))
    })
}

/// 只读静态游戏数据目录，提供全量数据的统一查询入口。
#[derive(Debug, Clone, Copy, Default)]
pub struct Catalog;

/// 全局静态目录单例，供规划器、仿真器与命令行直接调用。
pub const CATALOG: Catalog = Catalog;

impl Catalog {
    /// 按官方 4 大物品分类顺序迭代全量物品定义。
    pub fn items(&self) -> impl Iterator<Item = &'static ItemDef> {
        items::ITEM_GROUPS.iter().flat_map(|group| group.iter())
    }

    /// 按官方 8 大建筑分类顺序迭代全量建筑定义。
    pub fn buildings(&self) -> impl Iterator<Item = &'static BuildingDef> {
        buildings::BUILDING_GROUPS
            .iter()
            .flat_map(|group| group.iter())
    }

    /// 返回全量地区预设切片（先四号谷地，后武陵）。
    pub fn regions(&self) -> &'static [RegionDef] {
        regions::REGIONS
    }

    /// 返回显式声明的默认配方优先级规则切片。
    pub fn priorities(&self) -> &'static [PriorityRule] {
        recipes::DEFAULT_PRIORITIES
    }

    /// 返回内置标准组合配方定义切片。
    pub fn composite_recipes(&self) -> &'static [CompositeRecipeDef] {
        recipes::COMPOSITE_RECIPES
    }

    /// 按英文 ID 或中文名查找内置组合配方（精确匹配优先）。
    pub fn find_composite_recipe(&self, query: &str) -> Option<&'static CompositeRecipeDef> {
        let q = query.trim();
        if let Some(exact) = recipes::COMPOSITE_RECIPES
            .iter()
            .find(|c| c.id.eq_ignore_ascii_case(q) || c.name == q)
        {
            return Some(exact);
        }
        let lower = q.to_lowercase();
        recipes::COMPOSITE_RECIPES
            .iter()
            .find(|c| c.id.contains(&lower) || c.name.contains(q))
    }

    /// 返回指定物品作为默认候选时对应的内置组合配方（若存在）。
    pub fn default_composite_for(&self, item: ItemId) -> Option<&'static CompositeRecipeDef> {
        recipes::COMPOSITE_RECIPES
            .iter()
            .find(|c| c.primary_output == item)
    }

    /// 按具体设备分组顺序迭代全量配方定义。
    pub fn recipes(&self) -> impl Iterator<Item = &'static RecipeDef> {
        recipes::RECIPE_GROUPS.iter().flat_map(|group| group.iter())
    }

    /// 按强类型 ID 以 O(1) 获取物品定义（单元测试保证所有枚举项必存在）。
    #[inline]
    pub fn item(&self, id: ItemId) -> &'static ItemDef {
        item_index()[id.index()]
    }

    /// 按强类型 ID 以 O(1) 获取建筑定义（单元测试保证所有枚举项必存在）。
    #[inline]
    pub fn building(&self, id: BuildingId) -> &'static BuildingDef {
        building_index()[id.index()]
    }

    /// 按强类型 ID 以 O(1) 获取配方定义（单元测试保证所有枚举项必存在）。
    #[inline]
    pub fn recipe(&self, id: RecipeId) -> &'static RecipeDef {
        recipe_index()[id.index()]
    }

    /// 按强类型 ID 获取地区预设（单元测试保证所有枚举项必存在）。
    pub fn region(&self, id: RegionId) -> &'static RegionDef {
        regions::REGIONS
            .iter()
            .find(|def| def.id == id)
            .expect("每个 RegionId 枚举项都必须在 REGIONS 表中注册")
    }

    /// 按地区与区域标识（或区域中文名）查找单个工业基地。
    pub fn base(&self, region: RegionId, zone: &str) -> Option<&'static BaseAreaDef> {
        let q = zone.trim();
        self.region(region)
            .bases
            .iter()
            .find(|b| b.zone.eq_ignore_ascii_case(q) || b.zone_name == q)
    }

    /// 按英文 ID、精确中文名或模糊子串查找单个物品（精确匹配优先）。
    pub fn find_item(&self, query: &str) -> Option<&'static ItemDef> {
        let q = query.trim();
        if let Some(exact) = self
            .items()
            .find(|i| i.id.as_str().eq_ignore_ascii_case(q) || i.name == q)
        {
            return Some(exact);
        }
        let lower = q.to_lowercase();
        self.items()
            .find(|i| i.id.as_str().contains(&lower) || i.name.contains(q))
    }

    /// 按英文 ID 或中文名子串检索所有匹配的物品；关键字为空时返回全部物品。
    pub fn search_items(&self, query: &str) -> Vec<&'static ItemDef> {
        let q = query.trim();
        if q.is_empty() {
            return self.items().collect();
        }
        let lower = q.to_lowercase();
        self.items()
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

    /// 查询所有对指定物品主工艺**净产出为正**（`输出速率 > 工艺输入速率`）的生产配方。
    ///
    /// 该条件用于排除“吃 1 返 0.2”这类局部返料阵列配方，防止它们被误当作主生产路线；
    /// 激活槽位消耗属于独立通道，不与主工艺产出互相抵扣。
    pub fn recipes_producing(&self, item: ItemId) -> Vec<&'static RecipeDef> {
        self.recipes()
            .filter(|r| r.output_rate_per_min(item) > r.input_rate_per_min(item))
            .collect()
    }

    /// 获取指定物品的默认有序候选配方列表。
    ///
    /// 若 `recipes::priorities` 中存在该物品的显式规则，则仅返回该规则列出的候选配方；
    /// 否则仅返回以该物品为主产物的净产出配方（纯副产物不进入默认主候选链）。
    pub fn default_recipes_for(&self, item: ItemId) -> Vec<RecipeId> {
        if let Some(rule) = recipes::DEFAULT_PRIORITIES.iter().find(|p| p.item == item) {
            return rule.recipes.to_vec();
        }
        self.recipes_producing(item)
            .into_iter()
            .filter(|r| r.has_primary_output(item))
            .map(|r| r.id)
            .collect()
    }
}
