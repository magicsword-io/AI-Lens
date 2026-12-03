#!/usr/bin/env python3
"""Draw site/public/share.png (1200x630). Regenerates the committed OG image.

Requires Pillow and the system Inter fonts. Not part of the npm build.
"""

from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

WIDTH, HEIGHT = 1200, 630
BG = (9, 9, 11)
MINT = (75, 221, 168)
TEXT = (244, 244, 245)
MUTED = (172, 179, 176)
QUIET = (133, 142, 139)
ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "public" / "share.png"
def font(candidates: list[str], size: int) -> ImageFont.FreeTypeFont:
    for path in candidates:
        if Path(path).is_file():
            return ImageFont.truetype(path, size)
    raise SystemExit("No Inter or DejaVu font found for the share image")


BOLD_PATHS = [
    "/usr/share/fonts/truetype/macos/Inter-Bold.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
]
REGULAR_PATHS = [
    "/usr/share/fonts/truetype/macos/Inter-Regular.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
]
MEDIUM_PATHS = [
    "/usr/share/fonts/truetype/macos/Inter-Medium.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
]


def crosshair(draw: ImageDraw.ImageDraw, cx: int, cy: int, radius: int) -> None:
    width = 5
    draw.ellipse(
        (cx - radius, cy - radius, cx + radius, cy + radius),
        outline=MINT,
        width=width,
    )
    arm, gap = radius + 22, 12
    for start, end in (
        ((cx, cy - arm), (cx, cy - gap)),
        ((cx, cy + gap), (cx, cy + arm)),
        ((cx - arm, cy), (cx - gap, cy)),
        ((cx + gap, cy), (cx + arm, cy)),
    ):
        draw.line((*start, *end), fill=MINT, width=width)
    dot = 8
    draw.ellipse((cx - dot, cy - dot, cx + dot, cy + dot), fill=MINT)


def main() -> None:
    image = Image.new("RGB", (WIDTH, HEIGHT), BG)
    draw = ImageDraw.Draw(image)
    draw.rectangle((0, 0, 12, HEIGHT), fill=MINT)
    crosshair(draw, 168, 250, 58)

    title = font(BOLD_PATHS, 76)
    sub = font(REGULAR_PATHS, 30)
    byline = font(MEDIUM_PATHS, 22)
    draw.text((300, 168), "AI Agent", font=title, fill=TEXT)
    draw.text((300, 252), "Guardrails", font=title, fill=MINT)
    draw.rectangle((300, 360, 460, 364), fill=MINT)
    draw.text(
        (300, 392),
        "Open-source YAML policies and local audit logs",
        font=sub,
        fill=MUTED,
    )
    draw.text((300, 436), "for AI coding agents.", font=sub, fill=MUTED)
    draw.text((300, 530), "by MagicSword", font=byline, fill=QUIET)

    OUT.parent.mkdir(parents=True, exist_ok=True)
    image.save(OUT, "PNG", optimize=True)
    print(f"Wrote {OUT} ({WIDTH}x{HEIGHT})")


if __name__ == "__main__":
    main()
