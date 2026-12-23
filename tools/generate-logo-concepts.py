"""Generate alternative FT Analyzer logo concepts for review.

Run from the repository root: python tools/generate-logo-concepts.py
Outputs 256px PNGs plus a comparison sheet (Pillow only, 4x supersampled).
"""

from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "crates" / "ft-app-qt" / "assets" / "logo-concepts"
SHEET = ROOT / "target" / "perf" / "logo-concepts.png"

TOP = (30, 115, 214)
BOTTOM = (11, 78, 158)
WHITE = (255, 255, 255, 255)
ACCENT = (169, 228, 255, 255)
FAINT = (255, 255, 255, 48)
SPEC = (255, 255, 255, 96)


def lerp(a, b, t):
    return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3))


def base(unit):
    canvas = 256 * 4
    tile = Image.new("RGBA", (canvas, canvas), (0, 0, 0, 0))
    band = Image.new("RGBA", (canvas, canvas), (0, 0, 0, 0))
    painter = ImageDraw.Draw(band)
    for y in range(canvas):
        color = lerp(TOP, BOTTOM, y / max(1, canvas - 1))
        painter.line((0, y, canvas, y), fill=color + (255,), width=1)
    mask = Image.new("L", (canvas, canvas), 0)
    ImageDraw.Draw(mask).rounded_rectangle(
        (round(1.5 * unit), round(1.5 * unit), round(62.5 * unit), round(62.5 * unit)),
        radius=round(14 * unit),
        fill=255,
    )
    tile.paste(band, (0, 0), mask)
    return tile


def dashed(draw, x1, y1, x2, y2, width, fill, dash=3, gap=3):
    x, sign = x1, 1 if x2 >= x1 else -1
    while (x2 - x) * sign > 0:
        nx = x + dash * sign
        end = min(nx, x2) if sign > 0 else max(nx, x2)
        draw.line((x, y1, end, y2), fill=fill, width=width)
        x = nx + gap * sign


def trace(unit):
    image = base(unit)
    draw = ImageDraw.Draw(image, "RGBA")
    pts = [(12, 42), (23, 42), (31, 31), (39, 36), (51, 18)]
    draw.line([(round(x * unit), round(y * unit)) for x, y in pts], fill=WHITE, width=round(4.8 * unit), joint="curve")
    for x, y in pts[1:-1]:
        r = round(2.4 * unit)
        draw.ellipse((round(x * unit) - r, round(y * unit) - r, round(x * unit) + r, round(y * unit) + r), fill=WHITE)
    cx, cy, r = round(51 * unit), round(18 * unit), round(5.4 * unit)
    draw.ellipse((cx - r, cy - r, cx + r, cy + r), fill=ACCENT, outline=WHITE, width=round(1.8 * unit))
    return image


def monogram(unit):
    image = base(unit)
    draw = ImageDraw.Draw(image, "RGBA")
    draw.rounded_rectangle((16 * unit, 17 * unit, 23 * unit, 48 * unit), radius=1.5 * unit, fill=WHITE)
    draw.rounded_rectangle((16 * unit, 17 * unit, 43 * unit, 23.5 * unit), radius=1.5 * unit, fill=WHITE)
    draw.rounded_rectangle((16 * unit, 30 * unit, 37 * unit, 36.5 * unit), radius=1.5 * unit, fill=WHITE)
    draw.rounded_rectangle((40 * unit, 24 * unit, 47 * unit, 48 * unit), radius=1.5 * unit, fill=WHITE)
    draw.rounded_rectangle((35 * unit, 17 * unit, 49 * unit, 23.5 * unit), radius=1.5 * unit, fill=WHITE)
    r = round(3.4 * unit)
    draw.ellipse((47 * unit - r, 48 * unit - r, 47 * unit + r, 48 * unit + r), fill=ACCENT)
    return image


def wafer(unit):
    image = base(unit)
    overlay = Image.new("RGBA", image.size, (0, 0, 0, 0))
    soft = ImageDraw.Draw(overlay)
    size = round(10.5 * unit)
    for gx in (20, 32, 44):
        for gy in (20, 32, 44):
            x, y = round(gx * unit), round(gy * unit)
            soft.rounded_rectangle((x - size / 2, y - size / 2, x + size / 2, y + size / 2), radius=1.5 * unit, outline=SPEC, width=round(1.2 * unit))
    image = Image.alpha_composite(image, overlay)
    draw = ImageDraw.Draw(image, "RGBA")
    x, y = round(32 * unit), round(32 * unit)
    draw.rounded_rectangle((x - size / 2, y - size / 2, x + size / 2, y + size / 2), radius=1.5 * unit, fill=ACCENT)
    draw.rounded_rectangle((11 * unit, 11 * unit, 53 * unit, 53 * unit), radius=3 * unit, outline=WHITE, width=round(1.6 * unit))
    return image


def gauge(unit):
    image = base(unit)
    draw = ImageDraw.Draw(image, "RGBA")
    box = (12 * unit, 14 * unit, 52 * unit, 50 * unit)
    draw.arc(box, start=200, end=340, fill=WHITE, width=round(4.6 * unit))
    draw.line((32 * unit, 40 * unit, 45 * unit, 24 * unit), fill=WHITE, width=round(4.0 * unit))
    r = round(4.6 * unit)
    draw.ellipse((32 * unit - r, 40 * unit - r, 32 * unit + r, 40 * unit + r), fill=WHITE)
    r = round(3.4 * unit)
    draw.ellipse((45 * unit - r, 24 * unit - r, 45 * unit + r, 24 * unit + r), fill=ACCENT)
    return image


CONCEPTS = [
    ("1-trace", trace, "测量轨迹：规格线 + 折线 + 终点"),
    ("2-monogram", monogram, "FT 字母组合：仪器面板式几何字"),
    ("3-wafer", wafer, "晶圆点阵：3×3 die，中心高亮"),
    ("4-gauge", gauge, "仪表指针：量程弧 + 指针"),
]


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    SHEET.parent.mkdir(parents=True, exist_ok=True)
    unit = 4 * 256 / 64
    for name, fn, _ in CONCEPTS:
        big = fn(unit)
        big.resize((256, 256), Image.LANCZOS).save(OUT / f"{name}.png")
    sheet = Image.new("RGBA", (4 * 276, 320), (236, 238, 241, 255))
    font = ImageFont.load_default()
    painter = ImageDraw.Draw(sheet)
    for index, (name, fn, caption) in enumerate(CONCEPTS):
        x = index * 276
        image = fn(unit).resize((256, 256), Image.LANCZOS)
        sheet.paste(image, (x + 10, 10), image)
        painter.text((x + 12, 274), f"{name}  {caption}", fill=(40, 44, 50, 255), font=font)
    sheet.convert("RGB").save(SHEET)
    print(SHEET)


if __name__ == "__main__":
    main()
