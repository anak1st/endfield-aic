#!/usr/bin/env python3
"""
跨平台下载并更新外部参考资料至根目录 `refs/`（不入 Git 版本库）：
- `refs/IndustrialPlanner`：工业设备/物品图标与高清俯视原图；
- `refs/factoriolab`：终末地配方与产能数值交叉核对参考；
- `refs/akedata`：更上游 `data.akedata.wiki` 官方 256×256 建筑面板图标补全（如物品/管道准入口、耐酸水泵）。

用法示例：
  python3 scripts/fetch_refs.py
  python3 scripts/fetch_refs.py --update
  python3 scripts/fetch_refs.py --only akedata
"""

from __future__ import annotations

import argparse
from dataclasses import dataclass
from pathlib import Path
import shutil
import subprocess
import sys
import urllib.error
import urllib.request


@dataclass(frozen=True)
class RefRepo:
    """外部 Git 参考仓库描述。"""

    name: str
    url: str
    branch: str
    purpose: str


@dataclass(frozen=True)
class RemoteFile:
    """外部静态单文件补充源描述。"""

    rel_path: str
    url: str
    note: str


REF_REPOS: tuple[RefRepo, ...] = (
    RefRepo(
        name="IndustrialPlanner",
        url="https://github.com/hsyhhssyy/IndustrialPlanner.git",
        branch="v3",
        purpose="终末地工业设备图标、物品图标与参考俯视图来源",
    ),
    RefRepo(
        name="factoriolab",
        url="https://github.com/endfield-calc/factoriolab.git",
        branch="ark-endfield-3rd-test",
        purpose="终末地配方与产能数值交叉核对参考",
    ),
)

AKEDATA_ITEMICONBIG_BASE = (
    "https://data.akedata.wiki/public/images/"
    "assets/beyond/dynamicassets/gameplay/ui/sprites/itemiconbig"
)

AKEDATA_FILES: tuple[RemoteFile, ...] = (
    RemoteFile(
        rel_path="akedata/device-icons/item_log_conditioner.png",
        url=f"{AKEDATA_ITEMICONBIG_BASE}/item_log_conditioner.png",
        note="物品准入口官方 256×256 面板图标",
    ),
    RemoteFile(
        rel_path="akedata/device-icons/item_log_pipe_conditioner.png",
        url=f"{AKEDATA_ITEMICONBIG_BASE}/item_log_pipe_conditioner.png",
        note="管道准入口官方 256×256 面板图标",
    ),
    RemoteFile(
        rel_path="akedata/device-icons/item_port_pump_2.png",
        url=f"{AKEDATA_ITEMICONBIG_BASE}/item_port_pump_2.png",
        note="耐酸水泵（二型水泵）官方 256×256 面板图标",
    ),
)

REPO_ROOT = Path(__file__).resolve().parent.parent


def run_git(args: list[str], cwd: Path | None = None) -> None:
    """执行 git 子进程命令，失败时抛出异常。"""
    cmd = ["git", *args]
    result = subprocess.run(cmd, cwd=cwd, check=False)
    if result.returncode != 0:
        joined = " ".join(cmd)
        raise RuntimeError(f"命令执行失败（退出码 {result.returncode}）：{joined}")


def read_head_short(repo_dir: Path) -> str:
    """读取目标仓库当前 HEAD 的短提交号与提交标题。"""
    result = subprocess.run(
        ["git", "-C", str(repo_dir), "log", "-1", "--oneline"],
        capture_output=True,
        text=True,
        check=False,
    )
    if result.returncode != 0:
        return "未知提交"
    return result.stdout.strip()


def sync_repo(repo: RefRepo, refs_dir: Path, update: bool) -> None:
    """下载或按需更新单个参考仓库。"""
    dest = refs_dir / repo.name
    if dest.exists():
        if not (dest / ".git").exists():
            raise RuntimeError(f"目标路径已存在但不是 Git 仓库：{dest}")
        if not update:
            print(f"[跳过] {repo.name} 已就绪（{read_head_short(dest)}），传入 --update 可拉取最新")
            return
        print(f"[更新] 正在同步 {repo.name} ({repo.branch})...")
        run_git(["fetch", "--depth", "1", "origin", repo.branch], cwd=dest)
        run_git(["checkout", "-B", repo.branch, "FETCH_HEAD"], cwd=dest)
        print(f"[完成] {repo.name} -> {read_head_short(dest)}")
        return

    print(f"[下载] 正在浅克隆 {repo.name} ({repo.branch}) -> {dest}")
    run_git(
        [
            "clone",
            "--depth",
            "1",
            "--single-branch",
            "--branch",
            repo.branch,
            repo.url,
            str(dest),
        ]
    )
    print(f"[完成] {repo.name} -> {read_head_short(dest)}")


def sync_akedata_files(refs_dir: Path, update: bool) -> None:
    """从 data.akedata.wiki 下载或更新官方 256×256 补充图标。"""
    for item in AKEDATA_FILES:
        dest = refs_dir / item.rel_path
        if dest.is_file() and not update:
            print(f"[跳过] {item.rel_path} 已就绪（{item.note}）")
            continue
        dest.parent.mkdir(parents=True, exist_ok=True)
        print(f"[下载] {item.note} -> {dest.name}")
        req = urllib.request.Request(
            item.url,
            headers={"User-Agent": "endfield-aic-fetch-refs/1.0"},
        )
        try:
            with urllib.request.urlopen(req, timeout=20) as resp:
                data = resp.read()
        except urllib.error.URLError as err:
            raise RuntimeError(f"下载 {item.url} 失败：{err}") from err
        dest.write_bytes(data)
        print(f"[完成] {item.rel_path} ({len(data)} bytes)")


def parse_args() -> argparse.Namespace:
    """解析命令行参数。"""
    choices = [repo.name for repo in REF_REPOS] + ["akedata"]
    parser = argparse.ArgumentParser(
        description="下载或更新外部参考仓库与高清补充图标到项目根目录 refs/（不入 Git）"
    )
    parser.add_argument(
        "--refs-dir",
        type=Path,
        default=REPO_ROOT / "refs",
        help="参考资料存放目录（默认：<repo>/refs）",
    )
    parser.add_argument(
        "--update",
        action="store_true",
        help="若目标已存在，拉取并覆盖更新至最新内容",
    )
    parser.add_argument(
        "--only",
        action="append",
        choices=choices,
        help="仅同步指定来源（可重复传入）",
    )
    return parser.parse_args()


def main() -> int:
    """脚本入口。"""
    args = parse_args()
    refs_dir: Path = args.refs_dir.resolve()
    refs_dir.mkdir(parents=True, exist_ok=True)

    selected = set(args.only) if args.only else None
    repo_targets = [
        repo for repo in REF_REPOS if selected is None or repo.name in selected
    ]
    need_akedata = selected is None or "akedata" in selected

    if repo_targets and shutil.which("git") is None:
        print("错误：未找到 git 可执行文件，请先安装 Git 并加入 PATH。", file=sys.stderr)
        return 1

    for repo in repo_targets:
        try:
            sync_repo(repo, refs_dir, args.update)
        except RuntimeError as err:
            print(f"错误：{err}", file=sys.stderr)
            return 1

    if need_akedata:
        try:
            sync_akedata_files(refs_dir, args.update)
        except RuntimeError as err:
            print(f"错误：{err}", file=sys.stderr)
            return 1

    print(f"全部参考资料已就绪：{refs_dir}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
