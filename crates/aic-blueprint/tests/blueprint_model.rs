//! 蓝图模型边界：摆放与要求分离、id 引用校验、反向提取。

use aic_blueprint::{
    Blueprint, BlueprintBuilding, BlueprintError, BlueprintRequirements, BlueprintScope,
    BoundaryFlow, BoundaryRequirement, Placement, StashRequirement,
};
use aic_data::{BuildingId, CATALOG, Direction, ItemId, RegionId};
use aic_sim::factory::{
    BaseFactory, BuildingPlacement, IssueSeverity, PathSegment, validate_factory,
};

fn placement(kind: BuildingId, pos: [u16; 2], rot: u16) -> BuildingPlacement {
    BuildingPlacement {
        kind,
        pos,
        rot,
        mode: None,
        item: None,
        rate: None,
        limit: None,
        disabled: false,
        storage_mode: false,
        initial_items: Default::default(),
        formations: Vec::new(),
        auto_clear: false,
        outputs: Default::default(),
        source: None,
        sink: false,
    }
}

fn sample_blueprint() -> Blueprint {
    let requirements = BlueprintRequirements {
        intended: Some(BlueprintScope {
            region: "wuling".to_string(),
            zone: "city".to_string(),
        }),
        initial_stock: [(ItemId::OriginiumOre, 500)].into(),
        stash: vec![StashRequirement {
            building: "b0".to_string(),
            items: [(ItemId::OriginiumOre, 10)].into(),
        }],
        boundary: vec![BoundaryRequirement {
            building: "b0".to_string(),
            flow: BoundaryFlow::Input,
            item: Some(ItemId::OriginiumOre),
            per_min: Some(30),
        }],
        ..Default::default()
    };
    Blueprint {
        placement: Placement {
            buildings: vec![BlueprintBuilding {
                id: "b0".to_string(),
                placement: placement(BuildingId::ThermalBank, [2, 2], 0),
            }],
            ..Default::default()
        },
        info: Default::default(),
        requirements,
    }
}

/// 连续路径原型不能绕过蓝图结构校验伪装成普通建筑，必须写入 belts / pipes。
#[test]
fn path_prototypes_are_rejected_in_blueprint_buildings() {
    for kind in [BuildingId::Belt, BuildingId::Pipe] {
        let blueprint = Blueprint {
            placement: Placement {
                buildings: vec![BlueprintBuilding {
                    id: "b0".to_string(),
                    placement: placement(kind, [2, 2], 0),
                }],
                ..Default::default()
            },
            ..Default::default()
        };
        assert!(
            matches!(
                blueprint.validate_structure(),
                Err(BlueprintError::PathPrototypeInPlacement(found)) if found == kind
            ),
            "{kind:?} 出现在 placement.buildings 时应被蓝图结构校验拒绝"
        );
    }
}

/// 校验仅落位几何时不会写入需求区的启动物品、外部配置或库存。
#[test]
fn stamp_only_writes_geometry_and_ignores_requirements() {
    let blueprint = sample_blueprint();
    let factory = blueprint.to_factory().expect("落位应成功");

    assert!(factory.buildings[0].initial_items.is_empty());
    assert!(factory.buildings[0].source.is_none());
    assert!(factory.initial_warehouse.is_empty());
}

/// 校验测试工厂按需求装填建筑初始物品、边界速率与总仓种子。
#[test]
fn to_factory_with_requirements_applies_requirements() {
    let blueprint = sample_blueprint();
    let factory = blueprint
        .to_factory_with_requirements()
        .expect("装配应成功");

    assert_eq!(
        factory.buildings[0].initial_items[&ItemId::OriginiumOre],
        10
    );
    assert_eq!(factory.buildings[0].source, Some(ItemId::OriginiumOre));
    assert_eq!(factory.buildings[0].rate, Some(30));
    assert_eq!(factory.initial_warehouse[&ItemId::OriginiumOre], 500);
}

/// 校验非直角倍数的建筑旋转角在蓝图结构校验中被拒绝。
#[test]
fn invalid_building_rotation_is_rejected() {
    let mut blueprint = sample_blueprint();
    blueprint.placement.buildings[0].placement.rot = 45;
    assert!(matches!(
        blueprint.validate_structure(),
        Err(BlueprintError::InvalidRotation(45))
    ));
}

/// 校验蓝图内重复建筑 ID 被拒绝。
#[test]
fn duplicate_building_id_is_rejected() {
    let mut blueprint = sample_blueprint();
    blueprint.placement.buildings.push(BlueprintBuilding {
        id: "b0".to_string(),
        placement: placement(BuildingId::ThermalBank, [4, 2], 0),
    });
    assert!(blueprint.validate_structure().is_err());
}

/// 校验需求区引用不存在的建筑 ID 时被拒绝。
#[test]
fn dangling_requirement_is_rejected() {
    let mut blueprint = sample_blueprint();
    blueprint.requirements.stash[0].building = "missing".to_string();
    assert!(blueprint.validate_structure().is_err());
}

/// 校验捕获把建筑初始物品、外部来源和边界需求迁入需求区。
#[test]
fn capture_moves_building_config_into_requirements() {
    let mut factory = BaseFactory::default();
    let mut building = placement(BuildingId::ProtocolStash, [1, 1], 0);
    building.initial_items = [(ItemId::OriginiumOre, 5)].into();
    building.source = Some(ItemId::OriginiumOre);
    factory.buildings.push(building);
    factory.belts.push(PathSegment {
        dir_in: Direction::North,
        dir_out: Direction::South,
        pts: vec![[3, 1], [3, 3]],
    });

    let blueprint = Blueprint::capture(&factory, [0, 0, 16, 16]).expect("框选提取应成功");

    assert_eq!(blueprint.placement.buildings.len(), 1);
    assert!(
        blueprint.placement.buildings[0]
            .placement
            .initial_items
            .is_empty()
    );
    assert!(blueprint.placement.buildings[0].placement.source.is_none());
    assert_eq!(blueprint.requirements.stash.len(), 1);
    assert_eq!(blueprint.requirements.boundary.len(), 1);

    let restored = blueprint
        .to_factory_with_requirements()
        .expect("回装应成功");
    assert_eq!(
        restored.buildings[0].initial_items[&ItemId::OriginiumOre],
        5
    );
    assert_eq!(restored.buildings[0].source, Some(ItemId::OriginiumOre));
}

/// 校验捕获后的边界速率可经测试工厂完整往返。
#[test]
fn capture_round_trips_boundary_rate() {
    let mut factory = BaseFactory::default();
    let mut building = placement(BuildingId::BeltAdmission, [1, 1], 0);
    building.source = Some(ItemId::OriginiumOre);
    building.rate = Some(30);
    factory.buildings.push(building);

    let blueprint = Blueprint::capture(&factory, [0, 0, 16, 16]).expect("框选提取应成功");
    assert_eq!(blueprint.requirements.boundary.len(), 1);
    assert_eq!(blueprint.requirements.boundary[0].per_min, Some(30));
    assert!(
        blueprint.placement.buildings[0].placement.rate.is_none(),
        "限流配置应移入 requirements，避免与 boundary.per_min 重复"
    );

    let restored = blueprint
        .to_factory_with_requirements()
        .expect("回装应成功");
    assert_eq!(restored.buildings[0].rate, Some(30));
}

/// 校验旋转蓝图保留建筑 ID 并同步重映射暗管引用。
#[test]
fn rotation_keeps_ids_and_conduit_references() {
    let mut blueprint = sample_blueprint();
    blueprint.placement.buildings.push(BlueprintBuilding {
        id: "b1".to_string(),
        placement: placement(BuildingId::ConduitOutlet, [6, 2], 0),
    });
    blueprint.placement.conduits = vec![["b0".to_string(), "b1".to_string()]];
    let before = blueprint.normalize().conduit_points().collect::<Vec<_>>();

    let mut rotated = blueprint.clone();
    for _ in 0..4 {
        rotated = rotated.rotate_cw(90).expect("旋转应成功");
    }

    assert_eq!(
        rotated
            .placement
            .buildings
            .iter()
            .map(|b| b.id.as_str())
            .collect::<Vec<_>>(),
        ["b0", "b1"]
    );
    assert_eq!(
        rotated.normalize().conduit_points().collect::<Vec<_>>(),
        before
    );
}

/// 校验旋转同步更新建筑朝向与多格占地范围。
#[test]
fn rotation_updates_building_rot_and_transforms_multi_cell_footprint() {
    // 仓库取货口为 3×1（rot=0），配合 1×1 传送带位于 (0,1) 构成 3×2 包围盒
    let blueprint = Blueprint {
        placement: Placement {
            buildings: vec![BlueprintBuilding {
                id: "u0".to_string(),
                placement: placement(BuildingId::WarehouseUnloader, [0, 0], 0),
            }],
            belts: vec![PathSegment {
                dir_in: Direction::North,
                dir_out: Direction::South,
                pts: vec![[0, 1]],
            }],
            ..Default::default()
        },
        info: Default::default(),
        requirements: Default::default(),
    };

    let rot90 = blueprint.rotate_cw(90).expect("90° 旋转应成功");
    let b90 = &rot90.placement.buildings[0].placement;
    assert_eq!(b90.rot, 90, "旋转 90° 后建筑朝向应同步更新");
    assert_eq!(
        b90.pos,
        [1, 0],
        "3×1 建筑在 3×2 包围盒顺时针转 90° 后应落于 [1,0]"
    );
    assert_eq!(rot90.bounds().width, 2);
    assert_eq!(rot90.bounds().height, 3);

    let rot180 = blueprint.rotate_cw(180).expect("180° 旋转应成功");
    let b180 = &rot180.placement.buildings[0].placement;
    assert_eq!(b180.rot, 180);
    assert_eq!(b180.pos, [0, 1]);
    assert_eq!(rot180.bounds().width, 3);
    assert_eq!(rot180.bounds().height, 2);

    let rot270 = blueprint.rotate_cw(270).expect("270° 旋转应成功");
    let b270 = &rot270.placement.buildings[0].placement;
    assert_eq!(b270.rot, 270);
    assert_eq!(b270.pos, [0, 0]);
    assert_eq!(rot270.bounds().width, 2);
    assert_eq!(rot270.bounds().height, 3);
}

/// 校验暗管与占用同格的管道功能件共存时，提取与回装仍按端口解析暗管连接。
#[test]
fn capture_and_from_factory_resolve_conduits_even_when_sharing_cell_with_pipe_fitting() {
    let factory = BaseFactory {
        buildings: vec![
            placement(BuildingId::ConduitInlet, [2, 2], 0),
            placement(BuildingId::PipeSplitter, [2, 2], 0),
            placement(BuildingId::ConduitOutlet, [6, 2], 0),
        ],
        conduits: vec![[[2, 2], [6, 2]]],
        ..BaseFactory::default()
    };

    let full = Blueprint::from_factory(&factory).expect("整基地提取应成功");
    assert_eq!(
        full.placement.conduits,
        vec![["b0".to_string(), "b2".to_string()]]
    );

    let captured = Blueprint::capture(&factory, [0, 0, 10, 10]).expect("框选提取应成功");
    assert_eq!(
        captured.placement.conduits,
        vec![["b0".to_string(), "b2".to_string()]]
    );
}

/// 校验协议核心拆入需求区后可旋转回装，且不得留在可摆放建筑列表。
#[test]
fn protocol_core_is_split_into_requirements_rotated_and_rejected_in_placement() {
    let mut core = placement(BuildingId::ProtocolCore, [2, 2], 0);
    core.outputs.insert("e1".to_string(), ItemId::OriginiumOre);
    let factory = BaseFactory {
        buildings: vec![core, placement(BuildingId::RefiningUnit, [12, 2], 0)],
        ..BaseFactory::default()
    };

    let bp = Blueprint::from_factory(&factory).expect("提取含单核心基地应成功");
    assert_eq!(
        bp.placement.buildings.len(),
        1,
        "协议核心应从 placement 中剥离"
    );
    let core_req = bp
        .requirements
        .core
        .as_ref()
        .expect("协议核心位置与出货口应写入 requirements.core");
    assert_eq!(core_req.kind, BuildingId::ProtocolCore);
    assert_eq!(core_req.pos, [2, 2]);
    assert_eq!(core_req.outputs.get("e1"), Some(&ItemId::OriginiumOre));
    bp.validate_structure().expect("剥离核心后的蓝图结构应合法");

    // 粘贴到游戏只放可建造设备，不重复新建协议核心
    let stamped = bp.to_factory().expect("常规落位应成功");
    assert_eq!(stamped.buildings.len(), 1);
    assert_eq!(stamped.buildings[0].kind, BuildingId::RefiningUnit);

    // 测试装配会自动还原建议协议核心
    let test_factory = bp.to_factory_with_requirements().expect("测试装配应成功");
    assert_eq!(test_factory.buildings.len(), 2);
    assert!(
        test_factory
            .buildings
            .iter()
            .any(|b| b.kind == BuildingId::ProtocolCore && b.pos == [2, 2])
    );

    // 旋转应同步变换 requirements.core 坐标与角度
    let rotated = bp.rotate_cw(90).expect("旋转蓝图应成功");
    let rot_core = rotated.requirements.core.as_ref().unwrap();
    assert_eq!(rot_core.rot, 90);
    assert_eq!(rot_core.pos, [0, 0]);

    // 若手工把协议核心塞进 placement.buildings，校验必须报错拦截
    let mut invalid = bp;
    invalid.placement.buildings.push(BlueprintBuilding {
        id: "bad_core".to_string(),
        placement: placement(BuildingId::ProtocolCore, [0, 0], 0),
    });
    assert!(
        invalid.validate_structure().is_err(),
        "不可建造的协议核心写入 placement.buildings 必须被校验拦截"
    );
}

/// 蓝图提取遇到多台协议核心必须报错，不得静默丢弃前一个核心。
#[test]
fn capture_rejects_multiple_protocol_cores() {
    let multi_core_factory = BaseFactory {
        buildings: vec![
            placement(BuildingId::ProtocolCore, [2, 2], 0),
            placement(BuildingId::ProtocolCoreSub, [14, 2], 0),
        ],
        ..BaseFactory::default()
    };
    assert!(
        matches!(
            Blueprint::from_factory(&multi_core_factory),
            Err(aic_blueprint::BlueprintError::MultipleProtocolCores { count: 2 })
        ),
        "from_factory 遇到多台协议核心应返回 MultipleProtocolCores"
    );
    assert!(
        matches!(
            Blueprint::capture(&multi_core_factory, [0, 0, 30, 30]),
            Err(aic_blueprint::BlueprintError::MultipleProtocolCores { count: 2 })
        ),
        "capture 遇到多台协议核心应返回 MultipleProtocolCores"
    );
}

/// 目录中同地区同基地出现两份蓝图必须报错，不得由后写覆盖前写。
#[test]
fn directory_load_rejects_duplicate_zone_blueprint() {
    let dir = std::env::temp_dir().join(format!(
        "aic-bp-dup-zone-{}-{}",
        std::process::id(),
        line!()
    ));
    std::fs::create_dir_all(&dir).expect("创建临时蓝图目录失败");

    let mut bp = sample_blueprint();
    bp.requirements.intended = Some(aic_blueprint::BlueprintScope {
        region: "wuling".to_string(),
        zone: "city".to_string(),
    });
    bp.save_to_file(&dir.join("a_city.json"))
        .expect("写入第一份冲突蓝图失败");
    bp.save_to_file(&dir.join("b_city.json"))
        .expect("写入第二份冲突蓝图失败");

    let err = aic_blueprint::load_region_from_dir(&dir, aic_data::RegionId::Wuling)
        .expect_err("同地区同基地重复蓝图必须报错");
    assert!(
        matches!(
            err,
            aic_blueprint::BlueprintError::DuplicateZoneBlueprint {
                region: aic_data::RegionId::Wuling,
                ref zone,
                ..
            } if zone == "city"
        ),
        "应返回 DuplicateZoneBlueprint 错误，实际：{err:?}"
    );

    std::fs::remove_dir_all(&dir).ok();
}

/// 校验带偏移和旋转的需求落位到已有建筑工厂时仍对齐原坐标。
#[test]
fn stamp_with_mode_aligns_requirements_on_non_empty_factory_with_offset_and_rotation() {
    // 已有 1 台建筑的目标工厂，再带偏移与 90° 旋转落位带 stash/boundary/core 的蓝图
    let mut target = BaseFactory {
        buildings: vec![placement(BuildingId::RefiningUnit, [0, 0], 0)],
        ..BaseFactory::default()
    };

    let mut bp = Blueprint {
        placement: Placement {
            buildings: vec![BlueprintBuilding {
                id: "s0".to_string(),
                placement: placement(BuildingId::ProtocolStash, [0, 0], 0),
            }],
            ..Default::default()
        },
        info: Default::default(),
        requirements: BlueprintRequirements {
            stash: vec![aic_blueprint::StashRequirement {
                building: "s0".to_string(),
                items: [(ItemId::OriginiumOre, 12)].into(),
            }],
            boundary: vec![aic_blueprint::BoundaryRequirement {
                building: "s0".to_string(),
                flow: aic_blueprint::BoundaryFlow::Input,
                item: Some(ItemId::OriginiumOre),
                per_min: None,
            }],
            core: Some(aic_blueprint::CoreRequirement {
                kind: BuildingId::ProtocolCore,
                pos: [4, 0],
                rot: 0,
                outputs: std::collections::BTreeMap::new(),
            }),
            initial_stock: [(ItemId::OriginiumOre, 500)].into(),
            ..Default::default()
        },
    };
    bp.requirements.intended = None;

    bp.stamp_with_mode(
        &mut target,
        [10, 5],
        90,
        aic_blueprint::StampMode::WithRequirements,
    )
    .expect("带偏移与旋转的 stamp_with_mode 应成功");

    assert!(
        target.buildings[0].initial_items.is_empty(),
        "目标基地原有建筑不应被后续蓝图的 requirements 串位污染"
    );
    assert_eq!(
        target.buildings[1].initial_items.get(&ItemId::OriginiumOre),
        Some(&12),
        "新贴入建筑应准确获得对应的 stash 预装"
    );
    assert_eq!(target.buildings[1].source, Some(ItemId::OriginiumOre));
    assert_eq!(target.buildings[1].rot, 90);
    assert_eq!(
        target.initial_warehouse.get(&ItemId::OriginiumOre),
        Some(&500)
    );

    let stamped_core = target
        .buildings
        .iter()
        .find(|b| b.kind == BuildingId::ProtocolCore)
        .expect("应落位变换后的协议核心");
    assert_eq!(stamped_core.rot, 90);
    assert!(stamped_core.pos[0] >= 10 && stamped_core.pos[1] >= 5);
}

/// 校验地区蓝图目录装载支持多地区匹配并禁止用文件名猜测归属。
#[test]
fn load_blueprints_by_region_supports_multi_region_glob_and_forbids_filename_guessing() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("data/blueprints/builtin");

    // 1. 通配符选择器加载武陵全部 3 座基地（不依赖 shell 展开）
    let pattern = format!("{}/wuling_*.json", root.display());
    let wuling_only = aic_blueprint::load_blueprints_by_region(&[pattern])
        .expect("通配符选择器应加载武陵 3 座基地");
    assert_eq!(wuling_only.len(), 1);
    assert_eq!(wuling_only[0].region, aic_data::RegionId::Wuling);
    assert_eq!(wuling_only[0].bases.len(), 3);

    // 2. 多文件与整目录支持多地区统一分组加载（先四号谷地、后武陵）
    let all_regions = aic_blueprint::load_blueprints_by_region(&[root.display().to_string()])
        .expect("加载整个内置蓝图目录应按地区自动分组");
    assert_eq!(all_regions.len(), 2, "内置目录应分出四号谷地与武陵两个地区");
    assert_eq!(all_regions[0].region, aic_data::RegionId::ValleyIv);
    assert_eq!(all_regions[0].bases.len(), 4);
    assert_eq!(all_regions[1].region, aic_data::RegionId::Wuling);
    assert_eq!(all_regions[1].bases.len(), 3);

    // 3. 显式多文件自动去重并保留跨地区分组
    let f1 = root.join("wuling_city.json").display().to_string();
    let f2 = root.join("valley_iv_hub.json").display().to_string();
    let multi = aic_blueprint::load_blueprints_by_region(&[f1.clone(), f2, f1])
        .expect("多文件显式加载应去重并按地区分组");
    assert_eq!(multi.len(), 2);
    assert_eq!(multi[0].bases.len(), 1);
    assert_eq!(multi[1].bases.len(), 1);

    // 4. 缺少 requirements.intended 的蓝图必须直接报错，绝不从文件名猜测
    let tmp_dir = std::env::temp_dir().join(format!(
        "aic-bp-no-intended-{}-{}",
        std::process::id(),
        line!()
    ));
    std::fs::create_dir_all(&tmp_dir).expect("创建临时目录失败");
    let no_intended_path = tmp_dir.join("wuling_city.json");
    let mut bp = sample_blueprint();
    bp.requirements.intended = None;
    bp.save_to_file(&no_intended_path)
        .expect("写入无 intended 测试蓝图失败");

    let missing_err =
        aic_blueprint::load_blueprints_by_region(&[no_intended_path.display().to_string()])
            .expect_err("缺少 requirements.intended 的蓝图必须报错，不得靠文件名猜测");
    assert!(matches!(
        missing_err,
        aic_blueprint::BlueprintError::MissingIntendedScope(_)
    ));
    std::fs::remove_dir_all(&tmp_dir).ok();

    // 5. 无匹配通配符必须明确报错
    let miss_pattern = format!("{}/not_exist_*.json", root.display());
    let miss_err = aic_blueprint::load_blueprints_by_region(&[miss_pattern])
        .expect_err("无匹配文件的通配符必须报错");
    assert!(matches!(
        miss_err,
        aic_blueprint::BlueprintError::NoMatchingBlueprints(_)
    ));
}

/// 校验落位坐标溢出时目标工厂保持不变。
#[test]
fn stamp_with_mode_overflow_leaves_target_untouched() {
    let mut bp = Blueprint::default();
    bp.placement.buildings.push(BlueprintBuilding {
        id: "b1".to_string(),
        placement: placement(BuildingId::RefiningUnit, [0, 0], 0),
    });
    bp.requirements
        .initial_stock
        .insert(ItemId::OriginiumOre, 100);
    bp.requirements.core = Some(aic_blueprint::CoreRequirement {
        kind: BuildingId::ProtocolCore,
        pos: [u16::MAX, 0],
        rot: 0,
        outputs: Default::default(),
    });

    let mut target = BaseFactory::default();
    target
        .buildings
        .push(placement(BuildingId::RefiningUnit, [1, 1], 0));

    let err = bp
        .stamp_with_mode(
            &mut target,
            [1, 0],
            0,
            aic_blueprint::StampMode::WithRequirements,
        )
        .expect_err("核心坐标溢出时必须返回 CoordinateOverflow");
    assert!(matches!(
        err,
        aic_blueprint::BlueprintError::CoordinateOverflow { .. }
    ));
    assert_eq!(target.buildings.len(), 1, "落位失败后不得留下半张蓝图建筑");
    assert!(
        target.initial_warehouse.is_empty(),
        "落位失败后不得写入启动总仓库存"
    );
}

/// 校验完整地区种子覆盖全部基地，且每座基地恰有一台匹配层级的协议核心。
#[test]
fn complete_region_saves_cover_every_base_and_keep_exactly_one_core() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("data/blueprints/builtin");

    for region in [RegionId::ValleyIv, RegionId::Wuling] {
        let loaded =
            aic_blueprint::load_region_from_dir(&root, region).expect("应加载该地区的全部内置蓝图");
        let save = loaded.to_complete_save().expect("完整地区种子应装配成功");
        let bases = CATALOG.region(region).bases;

        assert_eq!(
            save.bases.len(),
            bases.len(),
            "蓝图开局存档必须包含该地区的全部工业基地"
        );

        for (base, blueprint) in &loaded.bases {
            let core_requirement = blueprint
                .requirements
                .core
                .as_ref()
                .expect("有内置蓝图的基地必须声明协议核心落点");
            let factory = save.bases.get(base.zone).expect("应存在该基地的工厂");
            let cores: Vec<_> = factory
                .buildings
                .iter()
                .filter(|building| aic_blueprint::is_protocol_core(building.kind))
                .collect();
            assert_eq!(cores.len(), 1, "{} 基地应恰好保留一台协议核心", base.zone);
            assert_eq!(
                cores[0].kind,
                base.kind.core_building(),
                "{} 基地应使用与基地层级匹配的协议核心",
                base.zone
            );
            assert_eq!(cores[0].kind, core_requirement.kind);
            assert_eq!(cores[0].pos, core_requirement.pos);
            assert_eq!(cores[0].rot, core_requirement.rot);
            assert_eq!(cores[0].outputs, core_requirement.outputs);
        }

        for base in bases {
            let factory = save
                .bases
                .get(base.zone)
                .expect("完整地区种子应包含全部工业基地");
            assert_eq!(
                factory
                    .buildings
                    .iter()
                    .filter(|building| aic_blueprint::is_protocol_core(building.kind))
                    .count(),
                1,
                "{} 基地应恰好存在一台协议核心",
                base.zone
            );
            let report = validate_factory(base, factory).expect("完整地区种子应可执行静态校验");
            assert!(
                report.is_valid(),
                "{} 基地蓝图落位后不应产生阻塞性错误：{:?}",
                base.zone,
                report.errors()
            );
        }
    }
}

/// 校验副基地蓝图拒绝使用主基地协议核心。
#[test]
fn sub_base_blueprint_rejects_main_protocol_core() {
    let mut bp = sample_blueprint();
    bp.requirements.intended = Some(BlueprintScope {
        region: "valley_iv".to_string(),
        zone: "pass".to_string(),
    });
    bp.requirements.core = Some(aic_blueprint::CoreRequirement {
        kind: BuildingId::ProtocolCore,
        pos: [10, 10],
        rot: 0,
        outputs: Default::default(),
    });
    let err = bp
        .validate_structure()
        .expect_err("分基地蓝图声明主基地协议核心必须被拦截");
    assert!(matches!(err, BlueprintError::InvalidCoreRequirement(_)));
}

/// 校验不可摆放的阵列占位原型在蓝图结构校验中被拒绝。
#[test]
fn virtual_formation_placeholder_is_rejected_as_placeable_building() {
    let mut blueprint = sample_blueprint();
    blueprint.placement.buildings.push(BlueprintBuilding {
        id: "array".to_string(),
        placement: placement(BuildingId::ArrayLightT1, [20, 20], 0),
    });
    assert!(matches!(
        blueprint.validate_structure(),
        Err(BlueprintError::UnplaceableBuilding(
            BuildingId::ArrayLightT1
        ))
    ));

    let base = CATALOG
        .base(RegionId::Wuling, "city")
        .expect("应存在测试基地");
    let factory = BaseFactory {
        buildings: vec![placement(BuildingId::ArrayLightT1, [20, 20], 0)],
        ..BaseFactory::default()
    };
    let report = validate_factory(base, &factory).expect("静态校验应返回问题报告");
    assert!(report.issues.iter().any(|issue| {
        issue.severity == IssueSeverity::Error && issue.message.contains("配方占位")
    }));
}

/// 校验仅限野外资源带摆放的设施在蓝图结构校验与基地静态校验中都会被拦截，而 Both 建筑放行。
#[test]
fn field_only_building_is_rejected_in_base_blueprint_and_validation() {
    let mut blueprint = sample_blueprint();
    blueprint.placement.buildings.push(BlueprintBuilding {
        id: "miner".to_string(),
        placement: placement(BuildingId::MiningRigElectric, [20, 20], 0),
    });
    assert!(matches!(
        blueprint.validate_structure(),
        Err(BlueprintError::FieldOnlyBuildingInPlacement(
            BuildingId::MiningRigElectric
        ))
    ));

    let base = CATALOG
        .base(RegionId::Wuling, "city")
        .expect("应存在测试基地");
    let invalid = validate_factory(
        base,
        &BaseFactory {
            buildings: vec![placement(BuildingId::PumpFluid, [20, 20], 0)],
            ..BaseFactory::default()
        },
    )
    .expect("静态校验应返回问题报告");
    assert!(invalid.issues.iter().any(|issue| {
        issue.severity == IssueSeverity::Error && issue.message.contains("野外资源带")
    }));

    let both_ok = validate_factory(
        base,
        &BaseFactory {
            buildings: vec![placement(BuildingId::RelayTower, [20, 20], 0)],
            ..BaseFactory::default()
        },
    )
    .expect("Both 范围建筑放基地内应返回报告");
    assert!(
        both_ok.is_valid(),
        "Both 范围建筑（供电桩）放进基地应合法：{:?}",
        both_ok.errors()
    );
}

/// 校验带有推荐协议核心或异常启动要求时，`LayoutOnly` 落位坐标与结果不受 `requirements` 影响。
#[test]
fn stamp_layout_only_ignores_core_requirement_geometry_and_invalid_requirements() {
    let mut base_bp = sample_blueprint();
    base_bp.requirements = Default::default();

    let mut with_core = base_bp.clone();
    with_core.requirements.core = Some(aic_blueprint::CoreRequirement {
        kind: BuildingId::ProtocolCore,
        pos: [0, 0],
        rot: 0,
        outputs: std::collections::BTreeMap::new(),
    });
    with_core
        .requirements
        .stash
        .push(aic_blueprint::StashRequirement {
            building: "nonexistent_id".to_string(),
            items: std::collections::BTreeMap::from([(ItemId::OriginiumOre, 10)]),
        });

    let mut target_plain = BaseFactory::default();
    let mut target_with_core = BaseFactory::default();
    base_bp
        .stamp(&mut target_plain, [10, 12], 90)
        .expect("无推荐核心的 LayoutOnly 落位应成功");
    with_core
        .stamp(&mut target_with_core, [10, 12], 90)
        .expect("含推荐核心及异常 stash 的 LayoutOnly 落位不应受影响");

    assert_eq!(
        target_with_core.buildings.len(),
        target_plain.buildings.len(),
        "LayoutOnly 落位建筑数量不应因 requirements.core 改变"
    );
    for (a, b) in target_plain
        .buildings
        .iter()
        .zip(target_with_core.buildings.iter())
    {
        assert_eq!(a.kind, b.kind);
        assert_eq!(
            a.pos, b.pos,
            "LayoutOnly 旋转落位坐标不应受推荐核心包围盒影响"
        );
        assert_eq!(a.rot, b.rot);
    }
    assert_eq!(target_plain.conduits, target_with_core.conduits);
}
