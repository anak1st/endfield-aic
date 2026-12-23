//! 局内实时编辑核心事务、路径拆分、功能件替换、拆迁退仓与地区上限测试。

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use aic_data::{
    BuildingId, BuildingMode, Direction, FormationPolarity, ItemId, PortKind, RegionId,
};
use aic_sim::DeviceBufferPool;

use crate::editor::{BuildingConfigPatch, DeviceItemTransferOp, EditOperation};
use crate::runtime::{CreateSaveParams, GameRuntime, SaveSeedMode};

static TEST_DIR_SEQ: AtomicU64 = AtomicU64::new(0);

/// 退出作用域时自动清理的临时目录守卫。
struct TempDirGuard(PathBuf);

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// 创建临时空白存档运行时并加载进入暂停会话，返回 `(临时目录守卫, 运行时句柄)`。
async fn start_blank_runtime() -> (TempDirGuard, GameRuntime) {
    let dir = std::env::temp_dir().join(format!(
        "aic_editor_test_{}_{}",
        std::process::id(),
        TEST_DIR_SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("创建临时目录应成功");
    let runtime = GameRuntime::new(dir.clone());
    let params = CreateSaveParams {
        name: "编辑测试".to_string(),
        active_region: RegionId::ValleyIv,
        seed: SaveSeedMode::Blank,
        region_seeds: BTreeMap::new(),
        builtin_blueprints_dir: PathBuf::new(),
        load: true,
        paused: true,
    };
    runtime
        .create_save(params)
        .await
        .expect("空白建档并激活会话应成功");
    (TempDirGuard(dir), runtime)
}

/// 校验协议核心不可删除/不可额外建造，但允许移动与原地旋转。
#[tokio::test]
async fn protocol_core_protected_against_delete_and_duplicate_but_movable() {
    let (_dir, runtime) = start_blank_runtime().await;
    let layout = runtime.layout().await.expect("应存在活跃会话");
    let pass = &layout.regions[&RegionId::ValleyIv].bases["pass"];
    let core_pos = pass.buildings[0].pos;

    // 不能删除协议核心
    let del_err = runtime
        .apply_edit(EditOperation::DeleteBuilding {
            region: RegionId::ValleyIv,
            zone: "pass".to_string(),
            pos: core_pos,
            kind: Some(BuildingId::ProtocolCoreSub),
        })
        .await
        .expect_err("删除协议核心应被拒绝");
    assert!(del_err.to_string().contains("不可删除"));

    // 不能再新建第二台协议核心
    let place_err = runtime
        .apply_edit(EditOperation::PlaceBuilding {
            region: RegionId::ValleyIv,
            zone: "pass".to_string(),
            kind: BuildingId::ProtocolCoreSub,
            pos: [0, 0],
            rot: 0,
        })
        .await
        .expect_err("额外摆放协议核心应被拒绝");
    assert!(place_err.to_string().contains("固定保留一台"));

    // 允许移动并旋转协议核心
    let moved = runtime
        .apply_edit(EditOperation::MoveBuilding {
            region: RegionId::ValleyIv,
            zone: "pass".to_string(),
            pos: core_pos,
            kind: Some(BuildingId::ProtocolCoreSub),
            new_pos: [2, 2],
            new_rot: 90,
        })
        .await
        .expect("移动并旋转协议核心应成功");
    assert_eq!(moved.inspect_moved, Some((core_pos, [2, 2])));
    assert_eq!(moved.layout_rev, 2);
}

/// 校验手动塞料/取料、移动保留缓存、拆迁固态退总仓与配置联动清洗。
#[tokio::test]
async fn transfer_move_delete_refund_solids_and_config_cleanup() {
    let (_dir, runtime) = start_blank_runtime().await;

    // 1. 放一台精炼炉（未配供电桩，允许先建）并往总仓加 20 个源矿
    runtime
        .apply_edit(EditOperation::PlaceBuilding {
            region: RegionId::ValleyIv,
            zone: "pass".to_string(),
            kind: BuildingId::RefiningUnit,
            pos: [2, 2],
            rot: 0,
        })
        .await
        .expect("摆放精炼炉应成功");
    runtime
        .adjust_warehouse(RegionId::ValleyIv, ItemId::OriginiumOre, Some(20), None)
        .await
        .expect("注入总仓应成功");

    // 2. 手动塞入 12 个源矿，取回 2 个，剩余 10 个在炉内、10 个在总仓
    runtime
        .apply_edit(EditOperation::TransferDeviceItem {
            region: RegionId::ValleyIv,
            zone: "pass".to_string(),
            pos: [2, 2],
            pool: DeviceBufferPool::Input,
            op: DeviceItemTransferOp::Deposit {
                item: ItemId::OriginiumOre,
                count: 12,
            },
        })
        .await
        .expect("手动塞料应成功");
    runtime
        .apply_edit(EditOperation::TransferDeviceItem {
            region: RegionId::ValleyIv,
            zone: "pass".to_string(),
            pos: [2, 2],
            pool: DeviceBufferPool::Input,
            op: DeviceItemTransferOp::Withdraw {
                item: ItemId::OriginiumOre,
                count: 2,
            },
        })
        .await
        .expect("手动取料应成功");

    let cap1 = runtime.capture_state().await.unwrap();
    assert_eq!(
        cap1.regions[&RegionId::ValleyIv]
            .warehouse
            .get(&ItemId::OriginiumOre)
            .copied(),
        Some(10)
    );

    // 3. 移动并旋转精炼炉，内部 10 个源矿应完整随设备迁移
    runtime
        .apply_edit(EditOperation::MoveBuilding {
            region: RegionId::ValleyIv,
            zone: "pass".to_string(),
            pos: [2, 2],
            kind: Some(BuildingId::RefiningUnit),
            new_pos: [6, 2],
            new_rot: 90,
        })
        .await
        .expect("移动精炼炉应成功");

    // 4. 拆除精炼炉后，10 个固态源矿应全额退回总仓（回到 20）
    runtime
        .apply_edit(EditOperation::DeleteBuilding {
            region: RegionId::ValleyIv,
            zone: "pass".to_string(),
            pos: [6, 2],
            kind: Some(BuildingId::RefiningUnit),
        })
        .await
        .expect("拆除精炼炉应成功");
    let cap2 = runtime.capture_state().await.unwrap();
    assert_eq!(
        cap2.regions[&RegionId::ValleyIv]
            .warehouse
            .get(&ItemId::OriginiumOre)
            .copied(),
        Some(20),
        "拆除建筑时内部固态物品应退回地区共享总仓"
    );

    // 5. 准入口先配过滤品 + 限速 + 定量，再清空过滤品时应自动联清限速与定量
    runtime
        .apply_edit(EditOperation::PlaceBuilding {
            region: RegionId::ValleyIv,
            zone: "pass".to_string(),
            kind: BuildingId::BeltAdmission,
            pos: [1, 1],
            rot: 0,
        })
        .await
        .expect("摆放物品准入口应成功");
    runtime
        .apply_edit(EditOperation::UpdateBuildingConfig {
            region: RegionId::ValleyIv,
            zone: "pass".to_string(),
            pos: [1, 1],
            kind: Some(BuildingId::BeltAdmission),
            patch: BuildingConfigPatch {
                item: Some(Some(ItemId::OriginiumOre)),
                rate: Some(Some(12)),
                limit: Some(Some(50)),
                ..BuildingConfigPatch::default()
            },
        })
        .await
        .expect("配置准入口过滤品与限速定量应成功");
    let cleared = runtime
        .apply_edit(EditOperation::UpdateBuildingConfig {
            region: RegionId::ValleyIv,
            zone: "pass".to_string(),
            pos: [1, 1],
            kind: Some(BuildingId::BeltAdmission),
            patch: BuildingConfigPatch {
                item: Some(None),
                ..BuildingConfigPatch::default()
            },
        })
        .await
        .expect("清空准入口过滤物品时应自动联清限速与定量");
    let admission = cleared
        .layout_update
        .unwrap()
        .factory
        .buildings
        .into_iter()
        .find(|b| b.pos == [1, 1])
        .unwrap();
    assert_eq!(admission.item, None);
    assert_eq!(admission.rate, None);
    assert_eq!(admission.limit, None);
}

/// 校验路径单格删除自动拆分、在线放置 1×1 功能件打断替换与整段删除。
#[tokio::test]
async fn path_split_online_logistics_replacement_and_whole_segment_delete() {
    let (_dir, runtime) = start_blank_runtime().await;

    // 铺一条 5 格直线传送带 [2,2] → [6,2]
    runtime
        .apply_edit(EditOperation::PlacePath {
            region: RegionId::ValleyIv,
            zone: "pass".to_string(),
            channel: PortKind::Belt,
            dir_in: Direction::West,
            dir_out: Direction::East,
            pts: vec![[2, 2], [6, 2]],
        })
        .await
        .expect("铺设 5 格传送带应成功");

    // 在中间格 [4,2] 直接放一个物品准入口：自动打断成 [2,2]..[3,2] 和 [5,2]..[6,2]
    let replaced = runtime
        .apply_edit(EditOperation::PlaceBuilding {
            region: RegionId::ValleyIv,
            zone: "pass".to_string(),
            kind: BuildingId::BeltAdmission,
            pos: [4, 2],
            rot: 270,
        })
        .await
        .expect("已有路径上放 1×1 功能件应自动打断替换");
    let factory = replaced.layout_update.unwrap().factory;
    assert_eq!(factory.belts.len(), 2, "打断中间格后应拆为 2 条传送带段");
    assert_eq!(factory.belts[0].pts, vec![[2, 2], [3, 2]]);
    assert_eq!(factory.belts[0].dir_out, Direction::East);
    assert_eq!(factory.belts[1].pts, vec![[5, 2], [6, 2]]);
    assert_eq!(factory.belts[1].dir_in, Direction::West);

    // 删除右侧段首格 [5,2]：右侧应缩为单格 [6,2]
    let deleted_cell = runtime
        .apply_edit(EditOperation::DeletePathCell {
            region: RegionId::ValleyIv,
            zone: "pass".to_string(),
            channel: PortKind::Belt,
            cell: [5, 2],
        })
        .await
        .expect("删除单格路径应成功");
    let factory2 = deleted_cell.layout_update.unwrap().factory;
    assert_eq!(factory2.belts.len(), 2);
    assert_eq!(factory2.belts[1].pts, vec![[6, 2]]);

    // 删除整条左侧段（命中 [2,2]）
    let deleted_seg = runtime
        .apply_edit(EditOperation::DeletePathSegment {
            region: RegionId::ValleyIv,
            zone: "pass".to_string(),
            channel: PortKind::Belt,
            cell: [2, 2],
        })
        .await
        .expect("删除整段路径应成功");
    assert_eq!(deleted_seg.layout_update.unwrap().factory.belts.len(), 1);
}

/// 校验武陵自建存取线硬校验、暗管配对/解绑、明晦炉极性与天有洪炉全区 16 台上限。
#[tokio::test]
async fn wuling_bus_conduit_formation_and_region_forge_limit() {
    let (_dir, runtime) = start_blank_runtime().await;

    // 1. 未放源桩时直接放存取线基段应被硬校验拒绝
    let bus_err = runtime
        .apply_edit(EditOperation::PlaceBuilding {
            region: RegionId::Wuling,
            zone: "yinglongguan".to_string(),
            kind: BuildingId::WarehouseBusSegment,
            pos: [0, 0],
            rot: 0,
        })
        .await
        .expect_err("未连源桩的存取线基段应被拒绝");
    assert!(bus_err.to_string().contains("存取线源桩"));

    // 先放源桩再接基段，再删源桩应因基段断连被拒绝
    runtime
        .apply_edit(EditOperation::PlaceBuilding {
            region: RegionId::Wuling,
            zone: "yinglongguan".to_string(),
            kind: BuildingId::WarehouseBusSource,
            pos: [0, 0],
            rot: 0,
        })
        .await
        .expect("摆放存取线源桩应成功");
    runtime
        .apply_edit(EditOperation::PlaceBuilding {
            region: RegionId::Wuling,
            zone: "yinglongguan".to_string(),
            kind: BuildingId::WarehouseBusSegment,
            pos: [4, 0],
            rot: 0,
        })
        .await
        .expect("紧贴源桩摆放存取线基段应成功");
    runtime
        .apply_edit(EditOperation::DeleteBuilding {
            region: RegionId::Wuling,
            zone: "yinglongguan".to_string(),
            pos: [0, 0],
            kind: Some(BuildingId::WarehouseBusSource),
        })
        .await
        .expect_err("存在下游基段时删除源桩应被硬校验拦截");

    // 2. 暗管配对、移动同步坐标与解绑
    runtime
        .apply_edit(EditOperation::PlaceBuilding {
            region: RegionId::Wuling,
            zone: "yinglongguan".to_string(),
            kind: BuildingId::ConduitInlet,
            pos: [0, 10],
            rot: 0,
        })
        .await
        .expect("摆放暗管入口应成功");
    runtime
        .apply_edit(EditOperation::PlaceBuilding {
            region: RegionId::Wuling,
            zone: "yinglongguan".to_string(),
            kind: BuildingId::ConduitOutlet,
            pos: [10, 10],
            rot: 0,
        })
        .await
        .expect("摆放暗管出口应成功");
    let linked = runtime
        .apply_edit(EditOperation::SetConduitLink {
            region: RegionId::Wuling,
            zone: "yinglongguan".to_string(),
            inlet_pos: [0, 10],
            outlet_pos: [10, 10],
        })
        .await
        .expect("暗管配对应成功");
    assert_eq!(
        linked.layout_update.unwrap().factory.conduits,
        vec![[[0, 10], [10, 10]]]
    );

    let moved_inlet = runtime
        .apply_edit(EditOperation::MoveBuilding {
            region: RegionId::Wuling,
            zone: "yinglongguan".to_string(),
            pos: [0, 10],
            kind: Some(BuildingId::ConduitInlet),
            new_pos: [0, 14],
            new_rot: 0,
        })
        .await
        .expect("移动已配对暗管入口应自动更新配对坐标");
    assert_eq!(
        moved_inlet.layout_update.unwrap().factory.conduits,
        vec![[[0, 14], [10, 10]]]
    );

    let unlinked = runtime
        .apply_edit(EditOperation::RemoveConduitLink {
            region: RegionId::Wuling,
            zone: "yinglongguan".to_string(),
            pos: [0, 14],
        })
        .await
        .expect("解绑暗管应成功");
    assert!(unlinked.layout_update.unwrap().factory.conduits.is_empty());

    // 3. 明晦炉默认极性与改极性 + 精炼炉切换液体模式
    runtime
        .apply_edit(EditOperation::PlaceBuilding {
            region: RegionId::Wuling,
            zone: "yinglongguan".to_string(),
            kind: BuildingId::ForgeOfLuminance,
            pos: [0, 20],
            rot: 0,
        })
        .await
        .expect("摆放明晦炉应自动初始化默认极性");
    let dark = runtime
        .apply_edit(EditOperation::UpdateBuildingConfig {
            region: RegionId::Wuling,
            zone: "yinglongguan".to_string(),
            pos: [0, 20],
            kind: Some(BuildingId::ForgeOfLuminance),
            patch: BuildingConfigPatch {
                formations: Some(vec![FormationPolarity::Dark]),
                ..BuildingConfigPatch::default()
            },
        })
        .await
        .expect("修改明晦炉极性应成功");
    assert_eq!(
        dark.layout_update
            .unwrap()
            .factory
            .buildings
            .iter()
            .find(|b| b.pos == [0, 20])
            .unwrap()
            .formations,
        vec![FormationPolarity::Dark]
    );
    runtime
        .apply_edit(EditOperation::PlaceBuilding {
            region: RegionId::Wuling,
            zone: "city".to_string(),
            kind: BuildingId::RefiningUnit,
            pos: [0, 0],
            rot: 0,
        })
        .await
        .expect("摆放精炼炉应成功");
    runtime
        .apply_edit(EditOperation::UpdateBuildingConfig {
            region: RegionId::Wuling,
            zone: "city".to_string(),
            pos: [0, 0],
            kind: Some(BuildingId::RefiningUnit),
            patch: BuildingConfigPatch {
                mode: Some(Some(BuildingMode::Liquid)),
                ..BuildingConfigPatch::default()
            },
        })
        .await
        .expect("切换精炼炉至液体模式应成功");

    // 4. 武陵全区天有洪炉上限 16 台（在武陵城摆满 16 台后，第 17 台在任何基地均被拒绝）
    for i in 0..16u16 {
        let col = (i % 8) * 6;
        let row = 5 + (i / 8) * 6;
        runtime
            .apply_edit(EditOperation::PlaceBuilding {
                region: RegionId::Wuling,
                zone: "city".to_string(),
                kind: BuildingId::ForgeOfTheSky,
                pos: [col, row],
                rot: 0,
            })
            .await
            .unwrap_or_else(|err| panic!("第 {} 台天有洪炉应允许摆放：{err}", i + 1));
    }
    let cap_err = runtime
        .apply_edit(EditOperation::PlaceBuilding {
            region: RegionId::Wuling,
            zone: "yinglongguan".to_string(),
            kind: BuildingId::ForgeOfTheSky,
            pos: [40, 40],
            rot: 0,
        })
        .await
        .expect_err("武陵全区第 17 台天有洪炉应被上限拦截");
    assert!(cap_err.to_string().contains("超出上限 16"));
}

#[tokio::test]
async fn place_path_auto_bridges_crossing_and_snaps_open_endpoints() {
    let (_guard, runtime) = start_blank_runtime().await;

    // 1. 先铺一条南北向传送带 (10,5) -> (10,11)
    runtime
        .apply_edit(EditOperation::PlacePath {
            region: RegionId::ValleyIv,
            zone: "hub".to_string(),
            channel: PortKind::Belt,
            dir_in: Direction::North,
            dir_out: Direction::South,
            pts: vec![[10, 5], [10, 11]],
        })
        .await
        .expect("首条南北向传送带应成功");

    // 2. 横向铺一条传送带 (7,8) -> (13,8) 十字跨过 (10,8)：应自动生成桥接器并拆成 4 段
    let crossed = runtime
        .apply_edit(EditOperation::PlacePath {
            region: RegionId::ValleyIv,
            zone: "hub".to_string(),
            channel: PortKind::Belt,
            dir_in: Direction::West,
            dir_out: Direction::East,
            pts: vec![[7, 8], [13, 8]],
        })
        .await
        .expect("十字交叉跨过已有直行传送带应自动生成桥接器");
    let factory = crossed.layout_update.unwrap().factory;
    assert!(
        factory
            .buildings
            .iter()
            .any(|b| b.kind == BuildingId::BeltConnector && b.pos == [10, 8]),
        "交叉格 (10,8) 应自动生成传送带桥接器"
    );
    assert_eq!(factory.belts.len(), 4, "两条交叉传送带应被桥接器拆为 4 段");

    // 3. 从 (13,8) 开放尾格（原 dir_out = East）向南拐弯续接 (13,9) -> (13,11)：原段 dir_out 应自动转为 South
    let extended = runtime
        .apply_edit(EditOperation::PlacePath {
            region: RegionId::ValleyIv,
            zone: "hub".to_string(),
            channel: PortKind::Belt,
            dir_in: Direction::North,
            dir_out: Direction::South,
            pts: vec![[13, 9], [13, 11]],
        })
        .await
        .expect("从开放尾格拐弯续接传送带应成功");
    let ext_factory = extended.layout_update.unwrap().factory;
    let tail_seg = ext_factory
        .belts
        .iter()
        .find(|seg| seg.pts.last() == Some(&[13, 8]))
        .expect("应找到尾格在 (13,8) 的原传送带段");
    assert_eq!(
        tail_seg.dir_out,
        Direction::South,
        "原开放尾格出口朝向应自动转向 South 以无缝接通续接段"
    );

    // 4. 在武陵高架管道上十字交叉，同样应自动生成管道桥接器
    runtime
        .apply_edit(EditOperation::PlacePath {
            region: RegionId::Wuling,
            zone: "city".to_string(),
            channel: PortKind::Pipe,
            dir_in: Direction::North,
            dir_out: Direction::South,
            pts: vec![[20, 10], [20, 16]],
        })
        .await
        .expect("武陵南北向高架管道应成功");
    let pipe_cross = runtime
        .apply_edit(EditOperation::PlacePath {
            region: RegionId::Wuling,
            zone: "city".to_string(),
            channel: PortKind::Pipe,
            dir_in: Direction::West,
            dir_out: Direction::East,
            pts: vec![[17, 13], [23, 13]],
        })
        .await
        .expect("高架管道十字交叉应自动生成管道桥接器");
    let pipe_factory = pipe_cross.layout_update.unwrap().factory;
    assert!(
        pipe_factory
            .buildings
            .iter()
            .any(|b| b.kind == BuildingId::PipeConnector && b.pos == [20, 13]),
        "高架管道交叉格 (20,13) 应自动生成管道桥接器"
    );
}
