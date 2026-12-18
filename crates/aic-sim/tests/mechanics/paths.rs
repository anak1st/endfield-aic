//! 路径原型约束与相邻连续路径段规范化测试。

use super::*;

/// 连续路径原型只能通过 belts / pipes 声明，不能作为普通建筑混入 buildings 后被静默丢弃。
#[test]
fn path_prototypes_are_rejected_as_building_placements() {
    for kind in [BuildingId::Belt, BuildingId::Pipe] {
        let factory = BaseFactory {
            buildings: vec![place(kind, [6, 6])],
            ..BaseFactory::default()
        };
        let report = factory_validate(
            CATALOG.base(RegionId::Wuling, "yinglongguan").unwrap(),
            &factory,
        )
        .expect("校验路径原型误放应正常返回报告");
        assert!(
            report
                .errors()
                .iter()
                .any(|message| message.contains("连续路径原型")),
            "{kind:?} 应产生明确的路径原型误放错误：{:?}",
            report.issues
        );
        assert!(
            aic_sim::region_compile(
                RegionId::Wuling,
                &[(
                    CATALOG.base(RegionId::Wuling, "yinglongguan").unwrap(),
                    &factory
                )]
            )
            .is_err(),
            "{kind:?} 误放进 buildings 时不得静默编译成空拓扑"
        );
    }
}

/// 同一物理连续传送带拆成相邻两段存储时，编译结果与单段完全等价，逐拍运行态也一致。
#[test]
fn adjacent_path_segments_are_canonicalized_as_one_topological_node() {
    use std::sync::Arc;

    use aic_sim::compiler::LogisticsNodeKind;
    use aic_sim::{PowerMode, SimWorld, region_compile};

    let base = CATALOG.base(RegionId::Wuling, "city").unwrap();
    let mut unloader = place(BuildingId::WarehouseUnloader, [1, 5]);
    unloader.item = Some(ItemId::OriginiumOre);
    let loader = place(BuildingId::WarehouseLoader, [1, 8]);
    let buildings = vec![
        unloader,
        loader,
        place(BuildingId::WarehouseBusSource, [1, 1]),
        place(BuildingId::WarehouseBusSource, [1, 9]),
    ];
    let merged_factory = BaseFactory {
        buildings: buildings.clone(),
        belts: vec![path(
            Direction::North,
            Direction::South,
            vec![[2, 6], [2, 7]],
        )],
        initial_warehouse: BTreeMap::from([(ItemId::OriginiumOre, 20)]),
        ..BaseFactory::default()
    };
    let split_factory = BaseFactory {
        buildings,
        belts: vec![
            path(Direction::North, Direction::South, vec![[2, 6]]),
            path(Direction::North, Direction::South, vec![[2, 7]]),
        ],
        initial_warehouse: BTreeMap::from([(ItemId::OriginiumOre, 20)]),
        ..BaseFactory::default()
    };
    for factory in [&merged_factory, &split_factory] {
        let report = factory_validate(base, factory).expect("校验应成功返回");
        assert!(
            report.is_valid(),
            "相邻路径段应被静态校验接受：{:?}",
            report.errors()
        );
    }

    let merged_compiled =
        region_compile(RegionId::Wuling, &[(base, &merged_factory)]).expect("单段路径应可编译");
    let split_compiled =
        region_compile(RegionId::Wuling, &[(base, &split_factory)]).expect("相邻两段应可编译");
    let split_nodes: Vec<_> = split_compiled
        .nodes
        .iter()
        .filter(|node| node.kind == LogisticsNodeKind::BeltSegment)
        .collect();
    assert_eq!(split_nodes.len(), 1, "相邻两段应合并为一个拓扑节点");
    assert_eq!(split_nodes[0].cell_len, 2, "合并后的节点应保留两个连续格槽");
    assert_eq!(split_nodes[0].start_pos, [2, 6]);
    assert_eq!(split_nodes[0].end_pos, [2, 7]);
    assert_eq!(
        split_compiled.transfer_schedule.len(),
        merged_compiled.transfer_schedule.len(),
        "分段方式不应增加调度动作数量"
    );

    let options = || SimOptions {
        power_mode: PowerMode::Infinite,
        stop_on_blackout: false,
        ..SimOptions::default()
    };
    let mut merged_world = SimWorld::new(Arc::new(merged_compiled), options());
    let mut split_world = SimWorld::new(Arc::new(split_compiled), options());
    for tick in 0..40 {
        assert_eq!(
            merged_world.step(),
            split_world.step(),
            "第 {tick} 拍世界是否终止应一致"
        );
        assert_eq!(
            merged_world.capture_save(BTreeMap::new()).runtime,
            split_world.capture_save(BTreeMap::new()).runtime,
            "第 {tick} 拍完整运行态应逐字段一致"
        );
    }
}
