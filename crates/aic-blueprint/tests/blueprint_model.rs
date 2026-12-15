//! 蓝图模型边界：摆放与要求分离、id 引用校验、反向提取。

use aic_blueprint::{
    Blueprint, BlueprintBuilding, BlueprintRequirements, BlueprintScope, BoundaryFlow,
    BoundaryRequirement, Placement, StashRequirement,
};
use aic_data::{BuildingId, Direction, ItemId};
use aic_sim::factory::{BaseFactory, BuildingPlacement, PathSegment};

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
        projections: Vec::new(),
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
            per_min: Some(30.0),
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

#[test]
fn stamp_only_writes_geometry_and_ignores_requirements() {
    let blueprint = sample_blueprint();
    let factory = blueprint.to_factory().expect("落位应成功");

    assert!(factory.buildings[0].initial_items.is_empty());
    assert!(factory.buildings[0].source.is_none());
    assert!(factory.initial_warehouse.is_empty());
}

#[test]
fn test_factory_applies_requirements() {
    let blueprint = sample_blueprint();
    let factory = blueprint.to_test_factory().expect("装配应成功");

    assert_eq!(
        factory.buildings[0].initial_items[&ItemId::OriginiumOre],
        10
    );
    assert_eq!(factory.buildings[0].source, Some(ItemId::OriginiumOre));
    assert_eq!(factory.initial_warehouse[&ItemId::OriginiumOre], 500);
}

#[test]
fn duplicate_building_id_is_rejected() {
    let mut blueprint = sample_blueprint();
    blueprint.placement.buildings.push(BlueprintBuilding {
        id: "b0".to_string(),
        placement: placement(BuildingId::ThermalBank, [4, 2], 0),
    });
    assert!(blueprint.validate_structure().is_err());
}

#[test]
fn dangling_requirement_is_rejected() {
    let mut blueprint = sample_blueprint();
    blueprint.requirements.stash[0].building = "missing".to_string();
    assert!(blueprint.validate_structure().is_err());
}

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

    let blueprint = Blueprint::capture(&factory, [0, 0, 16, 16]);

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

    let restored = blueprint.to_test_factory().expect("回装应成功");
    assert_eq!(
        restored.buildings[0].initial_items[&ItemId::OriginiumOre],
        5
    );
    assert_eq!(restored.buildings[0].source, Some(ItemId::OriginiumOre));
}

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

    let full = Blueprint::from_factory(&factory);
    assert_eq!(
        full.placement.conduits,
        vec![["b0".to_string(), "b2".to_string()]]
    );

    let captured = Blueprint::capture(&factory, [0, 0, 10, 10]);
    assert_eq!(
        captured.placement.conduits,
        vec![["b0".to_string(), "b2".to_string()]]
    );
}

#[test]
fn protocol_core_is_split_into_requirements_rotated_and_rejected_in_placement() {
    let mut core = placement(BuildingId::ProtocolCore, [2, 2], 0);
    core.outputs.insert("e1".to_string(), ItemId::OriginiumOre);
    let factory = BaseFactory {
        buildings: vec![core, placement(BuildingId::RefiningUnit, [12, 2], 0)],
        ..BaseFactory::default()
    };

    let bp = Blueprint::from_factory(&factory);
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
    let test_factory = bp.to_test_factory().expect("测试装配应成功");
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
