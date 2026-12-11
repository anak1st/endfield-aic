#!/usr/bin/env python3
"""
跨平台下载并更新外部参考仓库至根目录 `refs/`（不入 Git 版本库）：
- `refs/IndustrialPlanner`：参考俯视原图与工程行为交叉参考；
- `refs/factoriolab`：终末地配方与产能数值交叉核对参考。

用法示例：
  python3 scripts/fetch_refs.py
  python3 scripts/fetch_refs.py --update
  python3 scripts/fetch_refs.py --only IndustrialPlanner
"""

from __future__ import annotations

import argparse
from dataclasses import dataclass
from pathlib import Path
import shutil
import subprocess
import sys


@dataclass(frozen=True)
class RefRepo:
    """外部 Git 参考仓库描述。"""

    name: str
    url: str
    branch: str
    purpose: str


REF_REPOS: tuple[RefRepo, ...] = (
    RefRepo(
        name="IndustrialPlanner",
        url="https://github.com/hsyhhssyy/IndustrialPlanner.git",
        branch="v3",
        purpose="终末地建筑参考俯视图与布局行为参考",
    ),
    RefRepo(
        name="factoriolab",
        url="https://github.com/endfield-calc/factoriolab.git",
        branch="ark-endfield-3rd-test",
        purpose="终末地配方与产能数值交叉核对参考",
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


def parse_args() -> argparse.Namespace:
    """解析命令行参数。"""
    parser = argparse.ArgumentParser(
        description="下载或更新外部参考仓库到项目根目录 refs/（不入 Git）"
    )
    parser.add_argument(
        "--refs-dir",
        type=Path,
        default=REPO_ROOT / "refs",
        help="参考仓库存放目录（默认：<repo>/refs）",
    )
    parser.add_argument(
        "--update",
        action="store_true",
        help="若目标仓库已存在，拉取并重置到对应分支最新提交",
    )
    parser.add_argument(
        "--only",
        action="append",
        choices=[repo.name for repo in REF_REPOS],
        help="仅同步指定参考仓库（可重复传入）",
    )
    return parser.parse_args()


def main() -> int:
    """脚本入口。"""
    if shutil.which("git") is None:
        print("错误：未找到 git 可执行文件，请先安装 Git 并加入 PATH。", file=sys.stderr)
        return 1

    args = parse_args()
    refs_dir: Path = args.refs_dir.resolve()
    refs_dir.mkdir(parents=True, exist_ok=True)

    selected = set(args.only) if args.only else None
    targets = [repo for repo in REF_REPOS if selected is None or repo.name in selected]

    for repo in targets:
        try:
            sync_repo(repo, refs_dir, args.update)
        except RuntimeError as err:
            print(f"错误：{err}", file=sys.stderr)
            return 1

    print(f"全部参考仓库已就绪：{refs_dir}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
