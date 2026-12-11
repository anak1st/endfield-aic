#!/usr/bin/env python3
"""
从 `refs/` 外部参考仓库可复现地提取建筑参考俯视图至 `web/public/assets/topdown/reference/`
（参考俯视图不入 Git，仅用于图鉴对照及打包；全量 256×256 建筑与物品图标已直接入库，本脚本不再触碰 `icons/`）。

同时自动校验 `crates/aic-data/src/buildings/id.rs` 中的全部建筑 ID 覆盖完整性。

用法示例：
  python3 scripts/extract_assets.py
  python3 scripts/extract_assets.py --clean
  python3 scripts/extract_assets.py --check
"""

from __future__ import annotations

import argparse
from pathlib import Path
import re
import shutil
import sys


REPO_ROOT = Path(__file__).resolve().parent.parent

# 56 项参考俯视图映射：aic-data BuildingId -> 上游参考文件名
# 优先读取 resources/device-sprite-original/v15 高清原图，缺失时回退 public/3d-top-view/sprites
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


def read_rust_enum_ids(path: Path) -> set[str]:
    """解析 `define_id_enum!` 源码中的全部 `snake_case` ID。"""
    text = path.read_text(encoding="utf-8")
    return set(re.findall(r'=>\s*"([a-z0-9_]+)"', text))


def verify_catalog_coverage() -> list[str]:
    """核对参考俯视图映射表是否与 `crates/aic-data` 建筑 ID 定义完全一致。"""
    errors: list[str] = []
    building_ids = read_rust_enum_ids(REPO_ROOT / "crates/aic-data/src/buildings/id.rs")
    expected_topdown = building_ids - NO_TOPDOWN_BUILDINGS

    missing = sorted(expected_topdown - set(BUILDING_TOPDOWN_MAP))
    extra = sorted(set(BUILDING_TOPDOWN_MAP) - expected_topdown)
    if missing:
        errors.append(f"建筑参考俯视图映射缺失：{', '.join(missing)}")
    if extra:
        errors.append(f"建筑参考俯视图映射多余：{', '.join(extra)}")
    return errors


def extract_topdown(
    src_dirs: list[Path],
    dest_dir: Path,
    clean: bool,
    dry_run: bool,
) -> tuple[int, list[str]]:
    """按候选源目录优先级提取全部参考俯视图。"""
    missing: list[str] = []
    pairs: list[tuple[Path, Path]] = []

    for target_id, src_name in sorted(BUILDING_TOPDOWN_MAP.items()):
        found_path: Path | None = None
        for src_dir in src_dirs:
            candidate = src_dir / src_name
            if candidate.is_file():
                found_path = candidate
                break
        if found_path is None:
            missing.append(f"{target_id} -> {src_dirs[-1] / src_name}")
            continue
        pairs.append((found_path, dest_dir / f"{target_id}.webp"))

    if missing or dry_run:
        return len(pairs), missing

    if clean and dest_dir.exists():
        shutil.rmtree(dest_dir)
    dest_dir.mkdir(parents=True, exist_ok=True)

    for src_path, dest_path in pairs:
        shutil.copy2(src_path, dest_path)

    return len(pairs), missing


def parse_args() -> argparse.Namespace:
    """解析命令行参数。"""
    parser = argparse.ArgumentParser(
        description="从 refs/ 提取建筑参考俯视图至 web/public/assets/topdown/reference/"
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
        default=REPO_ROOT / "web/public/assets/topdown/reference",
        help="参考俯视图输出目录（默认：<repo>/web/public/assets/topdown/reference）",
    )
    parser.add_argument(
        "--clean",
        action="store_true",
        help="写入前先清空目标目录，避免残留过期文件",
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
    planner_topdown_hd = planner_root / "resources/device-sprite-original/v15"
    planner_topdown_fallback = planner_root / "public/3d-top-view/sprites"

    if not planner_topdown_fallback.is_dir():
        print(
            f"错误：未找到参考俯视图目录 {planner_topdown_fallback}\n"
            "请先执行：python3 scripts/fetch_refs.py",
            file=sys.stderr,
        )
        return 1

    count, missing = extract_topdown(
        src_dirs=[planner_topdown_hd, planner_topdown_fallback],
        dest_dir=out_dir,
        clean=args.clean,
        dry_run=args.check,
    )
    if missing:
        print("错误：以下上游参考源文件缺失：", file=sys.stderr)
        for line in missing:
            print(f"  - {line}", file=sys.stderr)
        return 1

    mode_tag = "校验通过（未写入）" if args.check else "提取完成"
    print(f"[{mode_tag}] 参考俯视图 {count}/{len(BUILDING_TOPDOWN_MAP)}")
    if not args.check:
        print(f"输出目录：{out_dir}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
