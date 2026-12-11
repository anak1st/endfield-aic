#!/usr/bin/env python3
"""
生成 Windows / Linux 桌面图标（Windows 多尺寸 ICO + Linux hicolor PNG 集）。

图形构成：
  - 立方体取自游戏物品原画 `web/public/assets/icons/items/cuprium_bright_cube.webp`，连同原画自带的柔和投影；
  - 底板为白色圆角矩形，竖向近白渐变，圆角半径占底板边长的 22.5%。

各平台产物：
  - Windows：底板贴满画布、圆角之外透明；`icon.ico` 覆盖 16~256 共 10 档，≤64px 用 32 位 BMP 帧，其余用 PNG 帧；
  - Linux：同一构图输出 16~512 共 9 档 PNG，供 hicolor 主题按尺寸取用；
  - macOS：`icon.icns` 为 1024 画布、824 圆角底板（占画布 80.5%），本脚本不改动。

依赖 Pillow（`pip install Pillow`）。

用法示例：
  python3 scripts/make_icons.py
"""

from __future__ import annotations

import io
import struct
import sys
from pathlib import Path

try:
    from PIL import Image, ImageDraw, ImageFilter
except ImportError:  # pragma: no cover - 仅在缺少依赖时触发
    print("缺少 Pillow：请先执行 pip install Pillow", file=sys.stderr)
    raise SystemExit(1)


REPO_ROOT = Path(__file__).resolve().parent.parent
ICON_DIR = REPO_ROOT / "desktop" / "icons"
CUBE_PATH = REPO_ROOT / "web" / "public" / "assets" / "icons" / "items" / "cuprium_bright_cube.webp"

# 原画中判定“有效内容”的 alpha 阈值（原画边缘有零星极淡噪点，需要滤掉）
CONTENT_ALPHA_THRESHOLD = 24
# 底板圆角半径占底板边长的比例
TILE_RADIUS_RATIO = 0.225
# 底板竖向渐变的顶端与底端颜色
TILE_COLOR_TOP = (253, 253, 255)
TILE_COLOR_BOTTOM = (238, 239, 242)
# 底板边长占画布边长的比例：1.0 表示底板贴满画布，四角之外为透明区域
TILE_FILL = 1.0
# 立方体连同投影的宽度占底板边长的比例
CUBE_FILL = 0.82
# 圆角抗锯齿采用的超采样倍率
SUPERSAMPLE = 4
# 小尺寸锐化：Lanczos 缩小后细节会发虚，≤该边长时按预乘空间做一次轻锐化
SHARPEN_MAX_SIZE = 64
SHARPEN_RADIUS = 1.0
SHARPEN_PERCENT = 85

# Windows ICO 帧尺寸：覆盖 100%~400% 缩放下的标题栏、任务栏、Alt-Tab 与资源管理器各视图
ICO_SIZES = (16, 20, 24, 32, 40, 48, 64, 96, 128, 256)
# 该尺寸及以下用 BMP 帧，以上用 PNG 帧
ICO_BMP_MAX_SIZE = 64
# Linux hicolor 产物：文件名 -> 边长（@2x 为 Tauri 约定的 256 档，另补一份标准 256x256）
PNG_OUTPUTS = {
    "16x16.png": 16,
    "24x24.png": 24,
    "32x32.png": 32,
    "48x48.png": 48,
    "64x64.png": 64,
    "128x128.png": 128,
    "128x128@2x.png": 256,
    "256x256.png": 256,
    "icon.png": 512,
}
# 完全透明像素的 alpha 上限：低于该值的像素在 BMP 透明掩码中标记为“透明”
TRANSPARENT_ALPHA_MAX = 8


def load_cube() -> Image.Image:
    """裁出原画中立方体与投影的有效范围（顺带滤掉边缘极淡噪点）。"""
    source = Image.open(CUBE_PATH).convert("RGBA")
    solid = source.getchannel("A").point(
        lambda alpha: 255 if alpha >= CONTENT_ALPHA_THRESHOLD else 0
    )
    box = solid.getbbox()
    if box is None:
        raise SystemExit(f"未在 {CUBE_PATH.name} 中找到不透明主体，请确认原画是否正常")
    return source.crop(box)


def resize_premultiplied(image: Image.Image, size: tuple[int, int]) -> Image.Image:
    """按预乘 alpha 缩放，避免半透明边缘在缩放时出现暗边或白边。"""
    return image.convert("RGBa").resize(size, Image.LANCZOS).convert("RGBA")


def sharpen_small_size(frame: Image.Image, size: int) -> Image.Image:
    """对小尺寸结果做一次轻锐化，补偿缩放导致的发虚（预乘空间处理，不污染透明边缘）。"""
    if size > SHARPEN_MAX_SIZE:
        return frame
    premultiplied = frame.convert("RGBa").filter(
        ImageFilter.UnsharpMask(radius=SHARPEN_RADIUS, percent=SHARPEN_PERCENT, threshold=0)
    )
    return premultiplied.convert("RGBA")


def render_icon(size: int, cube: Image.Image) -> Image.Image:
    """渲染一张指定边长的图标：居中白色圆角底板 + 居中立方体。"""
    tile_side = size * TILE_FILL
    offset = (size - tile_side) / 2

    # 底板按 4 倍超采样绘制，使亚像素圆心与圆角在小尺寸下也能平滑落地
    big_side = size * SUPERSAMPLE
    big_mask = Image.new("L", (big_side, big_side), 0)
    ImageDraw.Draw(big_mask).rounded_rectangle(
        (
            round(offset * SUPERSAMPLE),
            round(offset * SUPERSAMPLE),
            round((offset + tile_side) * SUPERSAMPLE) - 1,
            round((offset + tile_side) * SUPERSAMPLE) - 1,
        ),
        radius=round(tile_side * SUPERSAMPLE * TILE_RADIUS_RATIO),
        fill=255,
    )
    mask = big_mask.resize((size, size), Image.LANCZOS)

    # 竖向近白渐变：以底板上下边界为渐变起止，避免底板外区域干扰色阶
    tile = Image.new("RGBA", (size, size))
    draw = ImageDraw.Draw(tile)
    denominator = max(1.0, tile_side - 1)
    for y in range(size):
        ratio = min(1.0, max(0.0, (y - offset) / denominator))
        color = tuple(
            round(top + (bottom - top) * ratio)
            for top, bottom in zip(TILE_COLOR_TOP, TILE_COLOR_BOTTOM)
        )
        draw.line([(0, y), (size - 1, y)], fill=(*color, 255))
    tile.putalpha(mask)

    target_width = max(1, round(tile_side * CUBE_FILL))
    target_height = max(1, round(target_width * cube.height / cube.width))
    scaled = resize_premultiplied(cube, (target_width, target_height))
    left = round((size - target_width) / 2)
    top = round((size - target_height) / 2)
    tile.alpha_composite(scaled, (left, top))
    return sharpen_small_size(tile, size)


def encode_dib(frame: Image.Image) -> bytes:
    """编码 32 位 BMP 帧：BITMAPINFOHEADER + 自底向上的 BGRA 像素 + 1 位透明掩码。"""
    width, height = frame.size
    pixels = frame.load()
    stride = width * 4
    xor_pixels = bytearray(stride * height)
    for y in range(height):
        row = (height - 1 - y) * stride
        for x in range(width):
            red, green, blue, alpha = pixels[x, y]
            offset = row + x * 4
            xor_pixels[offset : offset + 4] = bytes((blue, green, red, alpha))

    mask_stride = ((width + 31) // 32) * 4
    mask_pixels = bytearray(mask_stride * height)
    for y in range(height):
        row = (height - 1 - y) * mask_stride
        for x in range(width):
            if pixels[x, y][3] < TRANSPARENT_ALPHA_MAX:
                mask_pixels[row + x // 8] |= 0x80 >> (x % 8)

    header = struct.pack(
        "<IiiHHIIiiII",
        40,
        width,
        height * 2,
        1,
        32,
        0,
        len(xor_pixels) + len(mask_pixels),
        0,
        0,
        0,
        0,
    )
    return bytes(header) + bytes(xor_pixels) + bytes(mask_pixels)


def encode_png(frame: Image.Image) -> bytes:
    """编码 PNG 帧（用于较大尺寸，兼顾体积与兼容性）。"""
    buffer = io.BytesIO()
    frame.save(buffer, "PNG", optimize=True)
    return buffer.getvalue()


def write_ico(path: Path, frames: list[Image.Image]) -> None:
    """按 ICO 目录手工拼装多尺寸图标文件。"""
    frames = sorted(frames, key=lambda frame: frame.width)
    blobs = [
        encode_dib(frame) if frame.width <= ICO_BMP_MAX_SIZE else encode_png(frame)
        for frame in frames
    ]

    entries = bytearray()
    offset = 6 + 16 * len(frames)
    for frame, blob in zip(frames, blobs):
        width = frame.width if frame.width < 256 else 0
        height = frame.height if frame.height < 256 else 0
        entries += struct.pack("<BBBBHHII", width, height, 0, 0, 1, 32, len(blob), offset)
        offset += len(blob)

    path.write_bytes(struct.pack("<HHH", 0, 1, len(frames)) + bytes(entries) + b"".join(blobs))


def assert_corners_transparent(path: Path, frames: list[Image.Image]) -> None:
    """校验带圆角的帧四角确实透明，避免小尺寸帧退化成白方块。"""
    for frame in frames:
        if frame.width < 24:
            continue
        last = frame.width - 1
        corners = {
            "左上": (0, 0),
            "右上": (last, 0),
            "左下": (0, last),
            "右下": (last, last),
        }
        for label, point in corners.items():
            alpha = frame.getpixel(point)[3]
            if alpha >= TRANSPARENT_ALPHA_MAX:
                raise SystemExit(
                    f"{path.name} 的 {frame.width}px 帧{label}角不透明（alpha={alpha}）"
                )


def main() -> None:
    cube = load_cube()
    print(f"立方体原画：{CUBE_PATH.name} 裁切后 {cube.width}x{cube.height}px")

    ico_frames = [render_icon(size, cube) for size in ICO_SIZES]
    ico_path = ICON_DIR / "icon.ico"
    write_ico(ico_path, ico_frames)
    assert_corners_transparent(ico_path, ico_frames)
    print(
        f"已写入 icon.ico：{len(ico_frames)} 帧"
        f"（≤{ICO_BMP_MAX_SIZE}px 用 BMP 帧并轻锐化，其余用 PNG 帧）"
    )

    for name, size in PNG_OUTPUTS.items():
        render_icon(size, cube).save(ICON_DIR / name, "PNG", optimize=True)
        print(f"已写入 {name}：{size}x{size}")


if __name__ == "__main__":
    main()
