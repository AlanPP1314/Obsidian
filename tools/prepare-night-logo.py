"""Turn the generated night-mountain artwork into transparent PNG + Windows ICO.

Run from the repository root: python tools/prepare-night-logo.py
Input is the saved ImageGen source in crates/ft-app-qt/assets/.
"""

from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / "crates" / "ft-app-qt" / "assets" / "ft-analyzer-night-source.png"
MASTER = ROOT / "crates" / "ft-app-qt" / "assets" / "ft-analyzer-night.png"
ICO = ROOT / "crates" / "ft-app-qt" / "assets" / "ft-analyzer.ico"
WINDOW_ICON = ROOT / "crates" / "ft-app-qt" / "ui" / "app-icon.png"
SIZES = [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]


def remove_white(image):
    work = image.convert("RGB")
    sentinel = (255, 0, 255)
    for seed in ((0, 0), (work.width - 1, 0), (0, work.height - 1), (work.width - 1, work.height - 1)):
        ImageDraw.floodfill(work, seed, sentinel, thresh=18)

    alpha = Image.new("L", work.size, 255)
    source_pixels = work.load()
    alpha_pixels = alpha.load()
    for y in range(work.height):
        for x in range(work.width):
            if source_pixels[x, y] == sentinel:
                alpha_pixels[x, y] = 0
    alpha = alpha.filter(ImageFilter.GaussianBlur(0.7))

    result = image.convert("RGBA")
    result.putalpha(alpha)
    box = result.getbbox()
    return result.crop(box) if box else result


def square(crop, margin=0.04):
    width, height = crop.size
    side = max(width, height)
    pad = round(side * margin)
    side += pad * 2
    canvas = Image.new("RGBA", (side, side), (0, 0, 0, 0))
    canvas.alpha_composite(crop, ((side - width) // 2, (side - height) // 2))
    return canvas.resize((256, 256), Image.LANCZOS)


def main():
    if not SOURCE.exists():
        raise SystemExit(f"missing generated artwork: {SOURCE}")
    icon = square(remove_white(Image.open(SOURCE)))
    MASTER.parent.mkdir(parents=True, exist_ok=True)
    WINDOW_ICON.parent.mkdir(parents=True, exist_ok=True)
    icon.save(MASTER)
    icon.save(WINDOW_ICON)
    icon.save(ICO, sizes=SIZES)
    print(MASTER)
    print(WINDOW_ICON)
    print(ICO)


if __name__ == "__main__":
    main()
