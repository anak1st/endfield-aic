//! 存档与实时会话场景：设备/暗管恢复、空白地区启动、欠电推进与原子落盘。

use super::*;

/// 回归测试：储液罐/储气罐存档恢复保留液/气内容并拒绝错误物态；暗管恢复按实机规则保留 1 种、上限 500 缓存。
#[test]
fn tank_and_conduit_save_roundtrip_preserves_matter_and_conduit_cap() {
    use aic_data::ItemMatter;
    use aic_sim::save::{
        DeviceSnapshot, RegionSave, SAVE_FORMAT_VERSION, SlotSnapshot, WorldSnapshot,
    };

    let liquid = CATALOG
        .items()
        .find(|it| it.matter() == ItemMatter::Liquid)
        .expect("应存在液态物品")
        .id;
    let gas = CATALOG
        .items()
        .find(|it| it.matter() == ItemMatter::Gas)
        .expect("应存在气态物品")
        .id;

    let mut bases = BTreeMap::new();
    bases.insert(
        "yinglongguan".to_string(),
        BaseFactory {
            buildings: vec![
                place(BuildingId::TankLiquid, [0, 0]),
                place(BuildingId::TankGas, [6, 0]),
                place(BuildingId::ConduitInlet, [12, 0]),
            ],
            ..BaseFactory::default()
        },
    );

    let runtime = WorldSnapshot {
        tick: 10,
        power_outage: false,
        consecutive_blackout_ticks: 0,
        rng_state: 0,
        quotas: BTreeMap::new(),
        rebuilding_supply: BTreeMap::new(),
        nodes: Vec::new(),
        devices: vec![
            DeviceSnapshot {
                zone: "yinglongguan".to_string(),
                kind: BuildingId::TankLiquid,
                pos: [0, 0],
                inputs: vec![
                    SlotSnapshot {
                        item: liquid,
                        count: 120,
                    },
                    SlotSnapshot {
                        item: gas,
                        count: 10,
                    },
                ],
                outputs: Vec::new(),
                activation: Vec::new(),
                channels: Vec::new(),
                activation_energy: 0,
                active_environment: None,
                recent_recipes: Vec::new(),
                out_cursor: 0,
                port_cooldowns: Vec::new(),
            },
            DeviceSnapshot {
                zone: "yinglongguan".to_string(),
                kind: BuildingId::TankGas,
                pos: [6, 0],
                inputs: vec![SlotSnapshot {
                    item: gas,
                    count: 80,
                }],
                outputs: Vec::new(),
                activation: Vec::new(),
                channels: Vec::new(),
                activation_energy: 0,
                active_environment: None,
                recent_recipes: Vec::new(),
                out_cursor: 0,
                port_cooldowns: Vec::new(),
            },
            DeviceSnapshot {
                zone: "yinglongguan".to_string(),
                kind: BuildingId::ConduitInlet,
                pos: [12, 0],
                inputs: vec![
                    SlotSnapshot {
                        item: liquid,
                        count: 350,
                    },
                    SlotSnapshot {
                        item: gas,
                        count: 20,
                    },
                ],
                outputs: Vec::new(),
                activation: Vec::new(),
                channels: Vec::new(),
                activation_energy: 0,
                active_environment: None,
                recent_recipes: Vec::new(),
                out_cursor: 0,
                port_cooldowns: Vec::new(),
            },
        ],
    };

    let save = RegionSave {
        version: SAVE_FORMAT_VERSION,
        region: RegionId::Wuling,
        warehouse: BTreeMap::new(),
        bases,
        runtime: Some(runtime),
    };

    let (_report, next_save) = save
        .simulate(SimOptions {
            duration_secs: 1,
            warmup_secs: 0,
            power_mode: PowerMode::Infinite,
            ..SimOptions::default()
        })
        .expect("含储罐与暗管快照的存档应可正常续跑");

    let snap = next_save.runtime.expect("续跑后应产出新快照");
    let liquid_tank = snap
        .devices
        .iter()
        .find(|d| d.kind == BuildingId::TankLiquid)
        .expect("应保留储液罐运行态");
    assert_eq!(
        liquid_tank.inputs,
        vec![SlotSnapshot {
            item: liquid,
            count: 120
        }],
        "储液罐应完整保留液态物品并丢弃非法混入的气态物品"
    );

    let gas_tank = snap
        .devices
        .iter()
        .find(|d| d.kind == BuildingId::TankGas)
        .expect("应保留储气罐运行态");
    assert_eq!(
        gas_tank.inputs,
        vec![SlotSnapshot {
            item: gas,
            count: 80
        }],
        "储气罐应完整保留气态物品"
    );

    let conduit = snap
        .devices
        .iter()
        .find(|d| d.kind == BuildingId::ConduitInlet)
        .expect("应保留暗管运行态");
    assert_eq!(
        conduit.inputs,
        vec![SlotSnapshot {
            item: liquid,
            count: 350
        }],
        "暗管恢复应保留单种流体且支持 500 容量，丢弃超出单槽限制的第 2 种流体"
    );
}

/// 校验空白开局地区存档自动居中放置协议核心，能直接通过静态校验、编译并推进出地区自然资源。
#[test]
fn blank_region_save_compiles_and_steps_for_both_regions() {
    for region in [RegionId::ValleyIv, RegionId::Wuling] {
        let save = aic_sim::RegionSave::new_blank_region(region);
        let reports = save.validate().expect("空白地区存档校验不应异常");
        assert_eq!(
            reports.len(),
            CATALOG.region(region).bases.len(),
            "空白开局存档应包含地区全部基地"
        );
        assert!(
            reports.iter().all(|r| r.is_valid()),
            "空白开局存档全部基地应无阻塞性静态错误"
        );

        let mut world = save
            .into_world(SimOptions {
                stop_on_blackout: false,
                ..SimOptions::default()
            })
            .expect("空白开局存档应能直接编译为 SimWorld");

        // 推进 20 拍（10 秒），地区有限矿机应向共享总仓入库源矿
        for _ in 0..20 {
            assert!(world.step(), "空白地区开局推进不应中止");
        }
        assert_eq!(world.tick(), 20);
        assert!(
            world.warehouse()[ItemId::OriginiumOre.index()] > 0,
            "空白开局 10 秒后地区矿机应自动注入源矿至总仓"
        );
    }
}

/// 校验实时会话模式（`stop_on_blackout = false`）下欠电保持断电停机，但世界拍号持续推进不中断。
#[test]
fn realtime_session_mode_keeps_stepping_during_power_outage() {
    // 3 台扩容反应池（300W > 200W 协议核心基础供电）且无热能池，制造必欠电场景
    let buildings = vec![
        place(BuildingId::ReactorCrucibleExpanded, [0, 0]),
        place(BuildingId::ReactorCrucibleExpanded, [7, 0]),
        place(BuildingId::ReactorCrucibleExpanded, [14, 0]),
    ];

    let mut bases = BTreeMap::new();
    bases.insert(
        "city".to_string(),
        BaseFactory {
            buildings,
            ..BaseFactory::default()
        },
    );
    let save = aic_sim::RegionSave {
        version: aic_sim::SAVE_FORMAT_VERSION,
        region: RegionId::Wuling,
        warehouse: BTreeMap::new(),
        bases,
        runtime: None,
    };

    // 批处理默认 stop_on_blackout = true：第 1 拍即中止
    let mut batch_world = save
        .into_world(SimOptions::default())
        .expect("批处理世界编译应成功");
    assert!(
        !batch_world.step(),
        "批处理模式无热能池且欠电时应立即中止仿真"
    );

    // 实时会话 stop_on_blackout = false：保持断电状态但持续推进
    let mut live_world = save
        .into_world(SimOptions {
            stop_on_blackout: false,
            ..SimOptions::default()
        })
        .expect("实时会话世界编译应成功");
    for _ in 0..10 {
        assert!(live_world.step(), "实时会话模式下欠电不应中止世界时间推进");
    }
    assert_eq!(live_world.tick(), 10);
    assert!(live_world.power_outage(), "欠电时仍应准确置位断电状态");
    assert!(!live_world.terminated_by_blackout());
}

/// 校验存档原子落盘后目标文件完整可读，且同目录不残留临时文件。
#[test]
fn save_to_file_uses_atomic_replace_without_leaving_temp_files() {
    let dir = std::env::temp_dir().join(format!(
        "aic-sim-atomic-save-{}-{}",
        std::process::id(),
        line!()
    ));
    std::fs::create_dir_all(&dir).expect("创建临时测试目录失败");
    let path = dir.join("region_save.json");

    let save = aic_sim::RegionSave::new_blank_region(RegionId::Wuling);
    save.save_to_file(&path).expect("原子写入存档应成功");

    let reloaded = aic_sim::RegionSave::from_file(&path).expect("回读存档应成功");
    assert_eq!(reloaded.region, RegionId::Wuling);
    assert_eq!(reloaded.bases.len(), save.bases.len());

    let leftover_tmp: Vec<_> = std::fs::read_dir(&dir)
        .expect("读取测试目录失败")
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
        .collect();
    assert!(
        leftover_tmp.is_empty(),
        "原子替换完成后目录内不应残留临时文件"
    );

    std::fs::remove_dir_all(&dir).ok();
}

/// 校验携带 `runtime = Some(WorldSnapshot::default())` 时无条件以快照为准，不残留冷启动 `initial_items`。
#[test]
fn zero_tick_empty_runtime_snapshot_clears_cold_start_initial_items() {
    use aic_sim::{RegionSave, WorldSnapshot};

    let base = CATALOG.base(RegionId::ValleyIv, "pass").unwrap();
    let mut refining = place(BuildingId::RefiningUnit, [4, 2]);
    refining.initial_items.insert(ItemId::OriginiumOre, 25);
    let mut save = RegionSave::from_bases(
        RegionId::ValleyIv,
        &[(
            base,
            &BaseFactory {
                buildings: vec![refining],
                ..BaseFactory::default()
            },
        )],
    );
    save.runtime = Some(WorldSnapshot::default());

    let world = save
        .into_world(SimOptions {
            power_mode: PowerMode::Infinite,
            ..SimOptions::default()
        })
        .expect("加载零拍空运行态快照应成功");
    assert!(
        world.device_states()[0].inputs.slots.is_empty(),
        "携带运行态快照时必须无条件清空冷启动预装底料，不得残留 25 件源矿"
    );
}

/// 校验篡改 `active_environment` 与当前供气种类不一致时，恢复逻辑会清除伪造环境并记录告警。
#[test]
fn tampered_active_environment_is_cleared_with_warning_on_restore() {
    use aic_sim::{DeviceSnapshot, RegionSave, SlotSnapshot, WorldSnapshot};

    let base = CATALOG.base(RegionId::Wuling, "city").unwrap();
    let disperser = place(BuildingId::GasDispersingUnit, [6, 6]);
    let mut save = RegionSave::from_bases(
        RegionId::Wuling,
        &[(
            base,
            &BaseFactory {
                buildings: vec![disperser],
                ..BaseFactory::default()
            },
        )],
    );
    save.runtime = Some(WorldSnapshot {
        tick: 20,
        devices: vec![DeviceSnapshot {
            zone: "city".to_string(),
            kind: BuildingId::GasDispersingUnit,
            pos: [6, 6],
            inputs: Vec::new(),
            outputs: Vec::new(),
            activation: vec![SlotSnapshot {
                item: ItemId::Acridgen,
                count: 2,
            }],
            activation_energy: 20,
            active_environment: Some(aic_data::EnvironmentKind::InertGas),
            channels: Vec::new(),
            recent_recipes: Vec::new(),
            out_cursor: 0,
            port_cooldowns: Vec::new(),
        }],
        ..WorldSnapshot::default()
    });

    let world = save
        .into_world(SimOptions {
            power_mode: PowerMode::Infinite,
            ..SimOptions::default()
        })
        .expect("容错恢复应成功");
    assert_eq!(
        world.device_states()[0].active_environment,
        None,
        "酸气供气槽伪装稳定环境必须被清除"
    );
    assert!(
        world
            .restore_warnings()
            .iter()
            .any(|w| w.contains("不匹配，已清除")),
        "清除伪造环境应写入恢复告警：{:?}",
        world.restore_warnings()
    );
}
