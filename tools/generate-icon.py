"""Generate the original geometric trace concept (kept as a design option).

The active icon is the night-mountain mark; regenerate it with
tools/prepare-night-logo.py instead of this file.
"""

from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
PNG = ROOT / "crates" / "ft-app-qt" / "assets" / "logo-concepts" / "1-trace.png"
ICO = ROOT / "crates" / "ft-app-qt" / "assets" / "logo-concepts" / "1-trace.ico"

TOP = (30, 115, 214)
BOTTOM = (11, 78, 158)
TRACE = (255, 255, 255, 255)
END_DOT = (169, 228, 255, 255)
GRID = (255, 255, 255, 42)
SPEC = (255, 255, 255, 82)


def lerp(a, b, t):
    return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3))


def dashed_line(draw, x1, y1, x2, y2, width, fill, dash=3, gap=3):
    x, sign = x1, 1 if x2 >= x1 else -1
    while (x2 - x) * sign > 0:
        nx = x + dash * sign
        draw.line((x, y1, min(nx, x2) if sign > 0 else max(nx, x2), y2), fill=fill, width=width)
        x = nx + gap * sign


def render(size):
    scale = 4
    canvas = size * scale
    unit = canvas / 64.0

    def px(value):
        return round(value * unit)

    tile = Image.new("RGBA", (canvas, canvas), (0, 0, 0, 0))
    band = Image.new("RGBA", (canvas, canvas), (0, 0, 0, 0))
    band_draw = ImageDraw.Draw(band)
    for y in range(canvas):
        color = lerp(TOP, BOTTOM, y / max(1, canvas - 1))
        band_draw.line((0, y, canvas, y), fill=color + (255,), width=1)

    mask = Image.new("L", (canvas, canvas), 0)
    ImageDraw.Draw(mask).rounded_rectangle(
        (px(1.5), px(1.5), px(62.5), px(62.5)), radius=px(14), fill=255
    )
    tile.paste(band, (0, 0), mask)

    # 淡色元素画在独立图层上再合成，避免 RGBA 直写把半透明像素变成亮白。
    overlay = Image.new("RGBA", (canvas, canvas), (0, 0, 0, 0))
    faint = ImageDraw.Draw(overlay)
    for gx in (18, 32, 46):
        for gy in (18, 32, 46):
            r = px(2.1)
            faint.ellipse((px(gx) - r, px(gy) - r, px(gx) + r, px(gy) + r), fill=GRID)

    for spec_y in (22, 44):
        dashed_line(faint, px(11), px(spec_y), px(53), px(spec_y), max(1, px(1.4)), SPEC)

    tile = Image.alpha_composite(tile, overlay)
    draw = ImageDraw.Draw(tile, "RGBA")

    trace = [(12, 42), (23, 42), (31, 31), (39, 36), (51, 18)]
    points = [(px(x), px(y)) for x, y in trace]
    draw.line(points, fill=TRACE, width=max(2, px(4.8)), joint="curve")
    for x, y in points[1:-1]:
        r = px(2.4)
        draw.ellipse((x - r, y - r, x + r, y + r), fill=TRACE)

    cx, cy, r = px(51), px(18), px(5.4)
    draw.ellipse((cx - r, cy - r, cx + r, cy + r), fill=END_DOT, outline=TRACE, width=max(1, px(1.8)))

    return tile.resize((size, size), Image.LANCZOS)


def main():
    PNG.parent.mkdir(parents=True, exist_ok=True)
    ICO.parent.mkdir(parents=True, exist_ok=True)
    render(256).save(PNG)
    render(256).save(ICO, sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
    print(PNG)
    print(ICO)


if __name__ == "__main__":
    main()
