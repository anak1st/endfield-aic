"""下载自托管字体：MiSans（中文全字重变量字体）与 JetBrains Mono（数字/ID）。

- MiSans：来自 npm 包 misans（按官方切片分包的 woff2），字体族名 `MiSans VF`，
  覆盖 150–700 全字重，等价于“全家桶”变量版本；
- JetBrains Mono：来自 Google Fonts 的 400–600 变量分片，用于数字与内部 ID。

运行：python scripts/fetch_fonts.py
"""

from __future__ import annotations

import argparse
import re
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FONT_DIR = ROOT / "web" / "public" / "fonts"
UA = (
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 "
    "(KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36"
)


def fetch(url: str) -> bytes:
    request = urllib.request.Request(url, headers={"User-Agent": UA})
    with urllib.request.urlopen(request, timeout=90) as response:
        return response.read()


def rewrite_google_css(css_url: str, folder: str) -> str:
    css = fetch(css_url).decode("utf-8")
    blocks = re.findall(r"@font-face\s*\{[^}]*\}", css)
    out: list[str] = []
    target = FONT_DIR / folder
    target.mkdir(parents=True, exist_ok=True)
    for index, block in enumerate(blocks):
        match = re.search(r"url\((https://[^)]+\.woff2)\)", block)
        if not match:
            continue
        filename = f"{index:02d}.woff2"
        (target / filename).write_bytes(fetch(match.group(1)))
        local = block.replace(match.group(0), f"url(/fonts/{folder}/{filename})")
        local = re.sub(r",\s*url\([^)]+\)\s*format\('woff'\)", "", local)
        out.append(local)
    return "\n".join(out)


def download_misans() -> str:
    css_url = "https://cdn.jsdelivr.net/npm/misans@5.0.0/lib/Normal/MiSansVF.min.css"
    css = fetch(css_url).decode("utf-8")
    folder = FONT_DIR / "misans"
    folder.mkdir(parents=True, exist_ok=True)
    hrefs = re.findall(r"url\('([^']+\.woff2)'\)", css)
    for href in hrefs:
        filename = href.split("/")[-1]
        (folder / filename).write_bytes(
            fetch("https://cdn.jsdelivr.net/npm/misans@5.0.0/lib/Normal/" + filename)
        )
    return re.sub(
        r"url\('([^']+\.woff2)'\)",
        lambda match: f"url(/fonts/misans/{match.group(1).split('/')[-1]})",
        css,
    )


def main() -> None:
    parser = argparse.ArgumentParser(description="下载自托管字体")
    parser.add_argument("--force", action="store_true", help="已存在时也重新下载")
    args = parser.parse_args()

    existing = list(FONT_DIR.rglob("*.woff2")) if FONT_DIR.is_dir() else []
    if not args.force and (FONT_DIR / "fonts.css").is_file() and existing:
        print(f"fonts already present ({len(existing)} woff2); use --force to refresh")
        return

    FONT_DIR.mkdir(parents=True, exist_ok=True)
    misans = download_misans()
    jetbrains = rewrite_google_css(
        "https://fonts.googleapis.com/css2?family=JetBrains+Mono:wght@400..600&display=swap",
        "jetbrains-mono",
    )

    (FONT_DIR / "fonts.css").write_text(
        "\n".join(
            [
                "/* 自托管字体：由 scripts/fetch_fonts.py 下载并改写为本地路径。",
                " * MiSans：小米，免费商用（非 OFL），变量字重 150–700。",
                " * JetBrains Mono：SIL Open Font License 1.1，变量字重 400–600。",
                " */",
                misans,
                jetbrains,
            ]
        ),
        encoding="utf-8",
    )

    license_text = fetch(
        "https://raw.githubusercontent.com/JetBrains/JetBrainsMono/master/OFL.txt"
    )
    (FONT_DIR / "JetBrainsMono-OFL.txt").write_bytes(license_text)
    (FONT_DIR / "NOTICE.md").write_text(
        "\n".join(
            [
                "# 字体来源与许可",
                "",
                "- **MiSans**（`misans/`）：© Xiaomi，MiSans 字体免费商用；",
                "  来源 <https://hyperos.mi.com/font/>，经 npm 包 `misans@5.0.0` 的官方切片 woff2 分发。",
                "  该字体不是 OFL，随程序分发时保留本说明。",
                "- **JetBrains Mono**（`jetbrains-mono/`）：SIL Open Font License 1.1；",
                "  来源 <https://www.jetbrains.com/lp/mono/>，完整许可见 `JetBrainsMono-OFL.txt`。",
                "",
            ]
        ),
        encoding="utf-8",
    )

    total = sum(path.stat().st_size for path in FONT_DIR.rglob("*.woff2"))
    print(f"fonts: {total / 1024 / 1024:.1f} MB woff2 -> {FONT_DIR}")


if __name__ == "__main__":
    main()
