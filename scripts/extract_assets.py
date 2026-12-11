#!/usr/bin/env python3
"""
从 `refs/` 外部参考仓库可复现地提取前端所需的建筑图标、物品图标与参考俯视图，
并按 `aic-data` 内部 `snake_case` ID 输出至 `web/public/assets/`（不入 Git，但会随前端构建打包）。

同时自动校验 `crates/aic-data/src/{buildings,items}/id.rs` 中的全部 ID 覆盖完整性。

用法示例：
  python3 scripts/extract_assets.py
  python3 scripts/extract_assets.py --clean
  python3 scripts/extract_assets.py --check
"""

from __future__ import annotations

import argparse
import importlib
from pathlib import Path
import re
import shutil
import subprocess
import sys


REPO_ROOT = Path(__file__).resolve().parent.parent

# 60 项建筑面板图标映射：aic-data BuildingId -> refs/IndustrialPlanner/public/device-icons/<file>
BUILDING_ICON_MAP: dict[str, str] = {
    "array_dark_t4": "item_bp_magic_spawner_hui.webp",
    "array_equilibrium_t1": "item_bp_magic_spawner_heng.webp",
    "array_light_t4": "item_bp_magic_spawner_ming.webp",
    "belt": "item_log_belt_01.webp",
    "belt_admission": "item_log_admission.webp",
    "belt_connector": "item_log_connector.webp",
    "belt_converger": "item_log_converger.webp",
    "belt_splitter": "item_log_splitter.webp",
    "conduit_inlet": "item_port_udpipe_loader_1.webp",
    "conduit_inlet_manifold": "item_port_udpipe_loader_2.webp",
    "conduit_outlet": "item_port_udpipe_unloader_1.webp",
    "conduit_outlet_manifold": "item_port_udpipe_unloader_2.webp",
    "dismantling_unit": "item_port_dismantler_1.webp",
    "filling_unit": "item_port_filling_pd_mc_1.webp",
    "fitting_unit": "item_port_cmpt_mc_1.webp",
    "fluid_dumper": "item_port_dumper_1.webp",
    "forge_of_equilibrium": "item_port_magic_balancer_1.webp",
    "forge_of_luminance": "item_port_magic_spawner_1.webp",
    "forge_of_luminance_bipolar": "item_port_magic_spawner_2.webp",
    "forge_of_the_sky": "item_port_xiranite_oven_1.webp",
    "gas_dispersing_unit": "vaporizer_1.webp",
    "gas_reactor": "item_port_gas_reactor_1.webp",
    "gear_assembly_unit": "item_port_winder_1.webp",
    "grinding_unit": "item_port_thickener_1.webp",
    "mining_rig_electric": "item_port_miner_2.webp",
    "mining_rig_electric_mk2": "item_port_miner_3.webp",
    "mining_rig_hydro": "item_port_miner_4.webp",
    "moulding_unit": "item_port_shaper_1.webp",
    "packaging_unit": "item_port_tools_asm_mc_1.webp",
    "pipe": "item_log_pipe_01.webp",
    "pipe_admission": "item_pipe_admission.webp",
    "pipe_connector": "item_pipe_connector.webp",
    "pipe_converger": "item_pipe_converger.webp",
    "pipe_splitter": "item_pipe_splitter.webp",
    "planting_unit": "item_port_hydro_planter_1.webp",
    "protocol_core": "item_port_sp_hub_1.webp",
    "protocol_core_sub": "item_port_sp_sub_hub_1.webp",
    "protocol_stash": "item_port_storager_1.webp",
    "pump_acid_mk2": "item_port_water_pump_1.webp",
    "pump_fluid": "item_port_water_pump_1.webp",
    "pump_gas": "gas_pump_1.webp",
    "purification_unit": "item_port_liquid_purifier_1.webp",
    "reactor_crucible": "item_port_mix_pool_1.webp",
    "reactor_crucible_expanded": "item_port_mix_pool_2.webp",
    "rebuilding_supply_port": "item_port_wonder_supply_port_1.webp",
    "refining_unit": "item_port_furnance_1.webp",
    "relay_tower": "item_port_power_diffuser_1.webp",
    "seed_picking_unit": "item_port_seedcol_1.webp",
    "shredding_unit": "item_port_grinder_1.webp",
    "tank_gas": "gas_storager_1.webp",
    "tank_liquid": "item_port_liquid_storager_1.webp",
    "thermal_bank": "item_port_power_sta_1.webp",
    "transmuting_unit_fluid_gas": "transmuter_1_gastrans.webp",
    "transmuting_unit_solid_gas": "transmuter_2_gastrans.webp",
    "warehouse_bus_segment": "item_port_log_hongs_bus.webp",
    "warehouse_bus_source": "item_port_log_hongs_bus_source.webp",
    "warehouse_loader": "item_port_loader_1.webp",
    "warehouse_unloader": "item_port_unloader_1.webp",
    "waste_treatment_unit": "item_liquid_cleaner_1.webp",
}

# 游戏内无 256×256 面板图标的不可建造固定节点
NO_UI_ICON_BUILDINGS: frozenset[str] = frozenset({"water_purifier_node"})

# 更上游 data.akedata.wiki 256×256 高清图标补全（替代上游低清 30×30 或复用旧图）
AKEDATA_BUILDING_ICON_MAP: dict[str, str] = {
    "belt_admission": "item_log_conditioner.png",
    "pipe_admission": "item_log_pipe_conditioner.png",
    "pump_acid_mk2": "item_port_pump_2.png",
}

# 56 项参考俯视图映射：aic-data BuildingId -> refs/IndustrialPlanner/public/3d-top-view/sprites/<file>
BUILDING_TOPDOWN_MAP: dict[str, str] = {
    "array_dark_t4": "magic_spawner_range_hui.webp",
    "array_equilibrium_t1": "magic_spawner_range_heng.webp",
    "array_light_t4": "magic_spawner_range_ming.webp",
    "belt": "belt_straight_1x1.webp",
    "belt_admission": "item_log_admission.webp",
    "belt_connector": "item_log_connector.webp",
    "belt_converger": "item_log_converger.webp",
    "belt_splitter": "item_log_splitter.webp",
    "conduit_inlet": "item_port_udpipe_loader_1.webp",
    "conduit_inlet_manifold": "item_port_udpipe_loader_2.webp",
    "conduit_outlet": "item_port_udpipe_unloader_1.webp",
    "conduit_outlet_manifold": "item_port_udpipe_unloader_2.webp",
    "dismantling_unit": "item_port_dismantler_1.webp",
    "filling_unit": "item_port_filling_pd_mc_1.webp",
    "fitting_unit": "item_port_cmpt_mc_1.webp",
    "forge_of_equilibrium": "item_port_magic_balancer_1.webp",
    "forge_of_luminance": "item_port_magic_spawner_1.webp",
    "forge_of_luminance_bipolar": "item_port_magic_spawner_2.webp",
    "forge_of_the_sky": "item_port_xiranite_oven_1.webp",
    "gas_dispersing_unit": "vaporizer_1.webp",
    "gas_reactor": "item_port_gas_reactor_1.webp",
    "gear_assembly_unit": "item_port_winder_1.webp",
    "grinding_unit": "item_port_thickener_1.webp",
    "moulding_unit": "item_port_shaper_1.webp",
    "packaging_unit": "item_port_tools_asm_mc_1.webp",
    "pipe": "pipe_straight_1x1.webp",
    "pipe_admission": "item_pipe_admission.webp",
    "pipe_connector": "item_pipe_connector.webp",
    "pipe_converger": "item_pipe_converger.webp",
    "pipe_splitter": "item_pipe_splitter.webp",
    "planting_unit": "item_port_planter_1.webp",
    "protocol_core": "item_port_sp_hub_1.webp",
    "protocol_core_sub": "item_port_sp_sub_hub_1.webp",
    "protocol_stash": "item_port_storager_1.webp",
    "pump_acid_mk2": "item_port_water_pump_1.webp",
    "pump_fluid": "item_port_water_pump_1.webp",
    "pump_gas": "gas_pump_1.webp",
    "purification_unit": "item_port_liquid_purifier_1.webp",
    "reactor_crucible": "item_port_mix_pool_1.webp",
    "reactor_crucible_expanded": "item_port_mix_pool_2.webp",
    "rebuilding_supply_port": "item_port_wonder_supply_port_1.webp",
    "refining_unit": "item_port_furnance_1.webp",
    "relay_tower": "item_port_power_diffuser_1.webp",
    "seed_picking_unit": "item_port_seedcol_1.webp",
    "shredding_unit": "item_port_grinder_1.webp",
    "tank_gas": "gas_storager_1.webp",
    "tank_liquid": "item_port_liquid_storager_1.webp",
    "thermal_bank": "item_port_power_sta_1.webp",
    "transmuting_unit_fluid_gas": "transmuter_1_gastrans.webp",
    "transmuting_unit_solid_gas": "transmuter_2_solidtrans.webp",
    "warehouse_bus_segment": "item_port_log_hongs_bus.webp",
    "warehouse_bus_source": "item_port_log_hongs_bus_source.webp",
    "warehouse_loader": "item_port_loader_1.webp",
    "warehouse_unloader": "item_port_unloader_1.webp",
    "waste_treatment_unit": "item_liquid_cleaner_1.webp",
    "water_purifier_node": "item_water_purifier_node_1.webp",
}

# 上游仓库暂未提供参考俯视贴图的 4 项矿机/给水设备（由前端矢量重绘图独立覆盖）
NO_TOPDOWN_BUILDINGS: frozenset[str] = frozenset(
    {
        "fluid_dumper",
        "mining_rig_electric",
        "mining_rig_electric_mk2",
        "mining_rig_hydro",
    }
)

# 128 项物品图标映射：aic-data ItemId -> refs/IndustrialPlanner/public/item-icons/<file>
ITEM_ICON_MAP: dict[str, str] = {
    "acid_precipitation": "item_liquid_acid.webp",
    "acridgen": "item_gas_acid.webp",
    "aketine": "item_plant_bbflower_1.webp",
    "aketine_powder": "item_plant_bbflower_powder_1.webp",
    "aketine_seed": "item_plant_bbflower_seed_1.webp",
    "amethyst_bottle": "item_glass_bottle.webp",
    "amethyst_component": "item_equip_script_1.webp",
    "amethyst_fiber": "item_quartz_glass.webp",
    "amethyst_ore": "item_quartz_sand.webp",
    "amethyst_part": "item_glass_cmpt.webp",
    "amethyst_powder": "item_quartz_powder.webp",
    "battery_valley_hc": "item_proc_battery_3.webp",
    "battery_valley_lc": "item_proc_battery_1.webp",
    "battery_valley_sc": "item_proc_battery_2.webp",
    "battery_wuling_hc": "item_proc_battery_6.webp",
    "battery_wuling_lc": "item_proc_battery_4.webp",
    "battery_wuling_sc": "item_proc_battery_5.webp",
    "buck_capsule": "item_bottled_rec_hp_1.webp",
    "buck_capsule_a": "item_bottled_rec_hp_3.webp",
    "buck_capsule_b": "item_bottled_rec_hp_2.webp",
    "buckflower": "item_plant_moss_1.webp",
    "buckflower_powder": "item_plant_moss_powder_1.webp",
    "buckflower_powder_ground": "item_plant_moss_enr_powder_1.webp",
    "buckflower_seed": "item_plant_moss_seed_1.webp",
    "carbon": "item_carbon_mtl.webp",
    "carbon_powder": "item_carbon_powder.webp",
    "carbon_powder_dense": "item_carbon_enr_powder.webp",
    "carbon_stabilized": "item_carbon_enr.webp",
    "citrome": "item_plant_moss_2.webp",
    "citrome_canned": "item_bottled_food_1.webp",
    "citrome_canned_a": "item_bottled_food_3.webp",
    "citrome_canned_b": "item_bottled_food_2.webp",
    "citrome_powder": "item_plant_moss_powder_2.webp",
    "citrome_powder_ground": "item_plant_moss_enr_powder_2.webp",
    "citrome_seed": "item_plant_moss_seed_2.webp",
    "cryston_bottle": "item_glass_enr_bottle.webp",
    "cryston_component": "item_equip_script_3.webp",
    "cryston_fiber": "item_quartz_enr.webp",
    "cryston_part": "item_glass_enr_cmpt.webp",
    "cryston_powder": "item_quartz_enr_powder.webp",
    "cupkg_heavy_ic": "item_copper_xiranite_hui.webp",
    "cupkg_luminarite_component": "item_copper_xiranite_ming.webp",
    "cuprium": "item_copper_nugget.webp",
    "cuprium_bottle": "item_copper_bottle.webp",
    "cuprium_bottle_jincao": "item_copper_bottle_filled_liquid_plant_grass_1.webp",
    "cuprium_bottle_yazhen": "item_copper_bottle_filled_liquid_plant_grass_2.webp",
    "cuprium_bright": "item_copper_bright.webp",
    "cuprium_bright_cube": "item_copper_bright_cube.webp",
    "cuprium_bright_gas_clear": "item_gas_copper_bright_clear.webp",
    "cuprium_bright_gas_turbid": "item_gas_copper_bright_turbid.webp",
    "cuprium_bright_part": "item_copper_bright_cmpt.webp",
    "cuprium_component": "item_equip_script_4_1.webp",
    "cuprium_gas": "item_gas_copper.webp",
    "cuprium_jar": "item_copper_jar.webp",
    "cuprium_lumin": "item_copper_ming.webp",
    "cuprium_lumin_part": "item_copper_ming_cmpt.webp",
    "cuprium_ore": "item_copper_ore.webp",
    "cuprium_part": "item_copper_cmpt.webp",
    "cuprium_powder": "item_copper_powder.webp",
    "cuprium_red": "item_copper_enr.webp",
    "cuprium_red_bottle": "item_copper_enr_bottle.webp",
    "cuprium_red_component": "item_equip_script_4_2.webp",
    "cuprium_red_gas": "item_gas_copper_enr.webp",
    "cuprium_red_part": "item_copper_enr_cmpt.webp",
    "cuprium_red_solution": "item_liquid_copper_enr.webp",
    "cuprium_scorched": "item_copper_enr2.webp",
    "cuprium_scorched_component": "item_equip_script_4_3.webp",
    "cuprium_scorched_gas": "item_gas_copper_enr2.webp",
    "cuprium_scorched_part": "item_copper_enr2_cmpt.webp",
    "cuprium_solution": "item_liquid_copper.webp",
    "cuprium_turbid": "item_copper_hui.webp",
    "cuprium_turbid_part": "item_copper_hui_cmpt.webp",
    "equiranite": "item_xiranite_enr_heng.webp",
    "equiranite_gas": "item_gas_xiranite_enr_heng.webp",
    "equprium": "item_copper_enr_heng.webp",
    "equprium_gas": "item_gas_copper_enr_heng.webp",
    "ferrium": "item_iron_nugget.webp",
    "ferrium_bottle": "item_iron_bottle.webp",
    "ferrium_bottle_jincao": "item_iron_bottle_filled_liquid_plant_grass_1.webp",
    "ferrium_bottle_yazhen": "item_iron_bottle_filled_liquid_plant_grass_2.webp",
    "ferrium_component": "item_equip_script_2.webp",
    "ferrium_ore": "item_iron_ore.webp",
    "ferrium_part": "item_iron_cmpt.webp",
    "ferrium_powder": "item_iron_powder.webp",
    "ferrium_powder_dense": "item_iron_enr_powder.webp",
    "filter_core": "item_filter_core.webp",
    "industrial_explosive": "item_proc_bomb_1.webp",
    "inergen": "item_gas_inert.webp",
    "jincao": "item_plant_grass_1.webp",
    "jincao_drink": "item_bottled_food_4.webp",
    "jincao_powder": "item_plant_grass_powder_1.webp",
    "jincao_seed": "item_plant_grass_seed_1.webp",
    "jincao_solution": "item_liquid_plant_grass_1.webp",
    "jincao_tea": "item_bottled_food_5.webp",
    "luminarite": "item_xiranite_ming.webp",
    "originium_ore": "item_originium_ore.webp",
    "originium_powder": "item_originium_powder.webp",
    "originium_powder_dense": "item_originium_enr_powder.webp",
    "origocrust": "item_crystal_shell.webp",
    "origocrust_packed": "item_crystal_enr.webp",
    "origocrust_powder": "item_crystal_powder.webp",
    "origocrust_powder_dense": "item_crystal_enr_powder.webp",
    "sandleaf": "item_plant_moss_3.webp",
    "sandleaf_powder": "item_plant_moss_powder_3.webp",
    "sandleaf_seed": "item_plant_moss_seed_3.webp",
    "sewage": "item_liquid_sewage.webp",
    "steam": "item_gas_water.webp",
    "steel": "item_iron_enr.webp",
    "steel_bottle": "item_iron_enr_bottle.webp",
    "steel_part": "item_iron_enr_cmpt.webp",
    "turbidarite": "item_xiranite_hui.webp",
    "water_clean": "item_liquid_water.webp",
    "xiragen": "item_gas_xiranite.webp",
    "xiragen_heavy": "item_gas_xiranite_enr.webp",
    "xiranite": "item_xiranite_powder.webp",
    "xiranite_component": "item_equip_script_4.webp",
    "xiranite_heavy": "item_xiranite_enr_powder.webp",
    "xiranite_heavy_liquid": "item_liquid_xiranite_enr.webp",
    "xiranite_liquid": "item_liquid_xiranite.webp",
    "xircon": "item_xiranite_poly.webp",
    "xircon_effluent": "item_liquid_xiranite_poly.webp",
    "xircon_effluent_inert": "item_liquid_xiranite_lowpoly.webp",
    "yazhen": "item_plant_grass_2.webp",
    "yazhen_powder": "item_plant_grass_powder_2.webp",
    "yazhen_seed": "item_plant_grass_seed_2.webp",
    "yazhen_solution": "item_liquid_plant_grass_2.webp",
    "yazhen_syringe": "item_bottled_rec_hp_4.webp",
    "yazhen_syringe_a": "item_bottled_rec_hp_5.webp",
}


def read_rust_enum_ids(path: Path) -> set[str]:
    """解析 `define_id_enum!` 源码中的全部 `snake_case` ID。"""
    text = path.read_text(encoding="utf-8")
    return set(re.findall(r'=>\s*"([a-z0-9_]+)"', text))


def verify_catalog_coverage() -> list[str]:
    """核对映射表是否与 `crates/aic-data` 建筑及物品 ID 定义完全一致。"""
    errors: list[str] = []
    building_ids = read_rust_enum_ids(REPO_ROOT / "crates/aic-data/src/buildings/id.rs")
    item_ids = read_rust_enum_ids(REPO_ROOT / "crates/aic-data/src/items/id.rs")

    expected_bld_icons = building_ids - NO_UI_ICON_BUILDINGS
    missing_bld_icons = sorted(expected_bld_icons - set(BUILDING_ICON_MAP))
    extra_bld_icons = sorted(set(BUILDING_ICON_MAP) - expected_bld_icons)
    if missing_bld_icons:
        errors.append(f"建筑图标映射缺失：{', '.join(missing_bld_icons)}")
    if extra_bld_icons:
        errors.append(f"建筑图标映射多余：{', '.join(extra_bld_icons)}")

    expected_topdown = building_ids - NO_TOPDOWN_BUILDINGS
    missing_topdown = sorted(expected_topdown - set(BUILDING_TOPDOWN_MAP))
    extra_topdown = sorted(set(BUILDING_TOPDOWN_MAP) - expected_topdown)
    if missing_topdown:
        errors.append(f"建筑参考俯视图映射缺失：{', '.join(missing_topdown)}")
    if extra_topdown:
        errors.append(f"建筑参考俯视图映射多余：{', '.join(extra_topdown)}")

    missing_items = sorted(item_ids - set(ITEM_ICON_MAP))
    extra_items = sorted(set(ITEM_ICON_MAP) - item_ids)
    if missing_items:
        errors.append(f"物品图标映射缺失：{', '.join(missing_items)}")
    if extra_items:
        errors.append(f"物品图标映射多余：{', '.join(extra_items)}")

    return errors


def copy_or_convert_to_webp(src_path: Path, dest_path: Path) -> None:
    """将源文件输出为目标 WebP 文件：若为 `.webp` 直接拷贝，若为 `.png` 优先无损转码为 WebP。"""
    if src_path.suffix.lower() == ".webp":
        shutil.copy2(src_path, dest_path)
        return

    cwebp_bin = shutil.which("cwebp")
    if cwebp_bin:
        res = subprocess.run(
            [cwebp_bin, "-quiet", "-lossless", str(src_path), "-o", str(dest_path)],
            check=False,
        )
        if res.returncode == 0:
            return

    try:
        pil_image = importlib.import_module("PIL.Image")
        with pil_image.open(src_path) as img:
            img.save(dest_path, format="WEBP", lossless=True)
        return
    except Exception:
        pass

    ffmpeg_bin = shutil.which("ffmpeg")
    if ffmpeg_bin:
        res = subprocess.run(
            [
                ffmpeg_bin,
                "-y",
                "-loglevel",
                "error",
                "-i",
                str(src_path),
                "-lossless",
                "1",
                str(dest_path),
            ],
            check=False,
        )
        if res.returncode == 0:
            return

    print(
        f"[提示] 未检测到 cwebp / Pillow / ffmpeg，直接拷贝 PNG 内容至 {dest_path.name}",
        file=sys.stderr,
    )
    shutil.copy2(src_path, dest_path)


def extract_group(
    label: str,
    mapping: dict[str, str],
    src_dirs: list[Path],
    dest_dir: Path,
    clean: bool,
    dry_run: bool,
    override_dir: Path | None = None,
    override_map: dict[str, str] | None = None,
) -> tuple[int, list[str]]:
    """按优先级依次从候选源目录提取单组素材，返回成功数量与缺失文件列表。"""
    missing: list[str] = []
    pairs: list[tuple[Path, Path]] = []

    for target_id, src_name in sorted(mapping.items()):
        found_path: Path | None = None
        if override_dir and override_map and target_id in override_map:
            override_candidate = override_dir / override_map[target_id]
            if override_candidate.is_file():
                found_path = override_candidate

        if found_path is None:
            for src_dir in src_dirs:
                candidate = src_dir / src_name
                if candidate.is_file():
                    found_path = candidate
                    break
        if found_path is None:
            missing.append(f"{label} {target_id} -> {src_dirs[-1] / src_name}")
            continue
        pairs.append((found_path, dest_dir / f"{target_id}.webp"))

    if missing or dry_run:
        return len(pairs), missing

    if clean and dest_dir.exists():
        shutil.rmtree(dest_dir)
    dest_dir.mkdir(parents=True, exist_ok=True)

    for src_path, dest_path in pairs:
        copy_or_convert_to_webp(src_path, dest_path)

    return len(pairs), missing


def parse_args() -> argparse.Namespace:
    """解析命令行参数。"""
    parser = argparse.ArgumentParser(
        description="从 refs/ 提取前端所需的建筑图标、物品图标与参考俯视图"
    )
    parser.add_argument(
        "--refs-dir",
        type=Path,
        default=REPO_ROOT / "refs",
        help="外部参考仓库目录（默认：<repo>/refs）",
    )
    parser.add_argument(
        "--out-dir",
        type=Path,
        default=REPO_ROOT / "web/public/assets",
        help="提取素材输出目录（默认：<repo>/web/public/assets）",
    )
    parser.add_argument(
        "--clean",
        action="store_true",
        help="写入前先清空各输出子目录，避免残留过期文件",
    )
    parser.add_argument(
        "--check",
        action="store_true",
        help="仅校验映射与源文件完整性，不写入输出目录",
    )
    return parser.parse_args()


def main() -> int:
    """脚本入口。"""
    args = parse_args()
    coverage_errors = verify_catalog_coverage()
    if coverage_errors:
        for msg in coverage_errors:
            print(f"映射校验失败：{msg}", file=sys.stderr)
        return 1

    refs_dir: Path = args.refs_dir.resolve()
    out_dir: Path = args.out_dir.resolve()
    planner_root = refs_dir / "IndustrialPlanner"
    planner_public = planner_root / "public"
    planner_topdown_hd = planner_root / "resources/device-sprite-original/v15"
    akedata_icons = refs_dir / "akedata/device-icons"

    if not planner_public.is_dir():
        print(
            f"错误：未找到参考素材目录 {planner_public}\n"
            "请先执行：python3 scripts/fetch_refs.py",
            file=sys.stderr,
        )
        return 1

    groups = [
        (
            "建筑图标",
            BUILDING_ICON_MAP,
            [planner_public / "device-icons"],
            out_dir / "icons/buildings",
            akedata_icons,
            AKEDATA_BUILDING_ICON_MAP,
        ),
        (
            "参考俯视图",
            BUILDING_TOPDOWN_MAP,
            [planner_topdown_hd, planner_public / "3d-top-view/sprites"],
            out_dir / "topdown/reference",
            None,
            None,
        ),
        (
            "物品图标",
            ITEM_ICON_MAP,
            [planner_public / "item-icons"],
            out_dir / "icons/items",
            None,
            None,
        ),
    ]

    all_missing: list[str] = []
    summaries: list[str] = []
    for label, mapping, src_dirs, dest_dir, override_dir, override_map in groups:
        count, missing = extract_group(
            label=label,
            mapping=mapping,
            src_dirs=src_dirs,
            dest_dir=dest_dir,
            clean=args.clean,
            dry_run=args.check,
            override_dir=override_dir,
            override_map=override_map,
        )
        all_missing.extend(missing)
        summaries.append(f"{label} {count}/{len(mapping)}")

    if all_missing:
        print("错误：以下上游参考源文件缺失：", file=sys.stderr)
        for line in all_missing:
            print(f"  - {line}", file=sys.stderr)
        return 1

    mode_tag = "校验通过（未写入）" if args.check else "提取完成"
    print(f"[{mode_tag}] " + " · ".join(summaries))
    if not args.check:
        print(f"输出目录：{out_dir}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
