"""Make the editor's app icons (home screen, install, tab) from reso_logo.png.

The icon is the logo's three diamonds, without the wires that run into them,
scaled up by whole pixels (so the pixel art stays sharp) and centered on the
editor's light background. Icons are opaque: iOS fills transparency with black.

The favicon (favicon.ico, for the editor, the player and the website) is the
spot where the three diamonds meet, zoomed in: a square cut along both
diagonals, from the left clockwise empty, sapphire, orange and lime, with the
logo's one-pixel gaps between them. It is drawn pixel by pixel at each size.

    python3 gen_icons.py          # writes assets/icons/*.png
    python3 gen_icons.py --check  # exits 1 if the PNGs are out of date
"""
import io
import sys
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
LOGO = HERE.parent.parent / "reso_logo.png"
OUT = HERE / "assets" / "icons"
BACKGROUND = (0xF8, 0xFA, 0xFC, 255)  # matches index.html and the manifest

# In logo pixels: reso_logo.png is drawn at 2x, 288x144 native.
NATIVE = (288, 144)
CROP = (184, 0, 288, 144)
# The diamonds' colors (sapphire, orange and lime wire); other pixels are dropped.
COLORS = {(0, 128, 255), (255, 128, 0), (128, 255, 0)}
# The wires that run into the diamonds' left tips: (row, last x of the wire).
WIRES = [(65, 207), (72, 216), (79, 207)]

# name: (size, scale). The 512 icon is also the maskable one, so its diamonds
# stay inside the middle 80% circle that Android keeps.
ICONS = {
    "icon-512.png": (512, 3),
    "icon-192.png": (192, 1),
    "apple-touch-icon.png": (180, 1),
}
# The favicon's sizes, each drawn on the odd grid one smaller (so the diagonals
# cross at a pixel and the triangles come to a one-pixel tip, as in the logo).
FAVICON_SIZES = (16, 32, 48)
SAPPHIRE, ORANGE, LIME = (0, 128, 255, 255), (255, 128, 0, 255), (128, 255, 0, 255)


def diamonds():
    logo = Image.open(LOGO).convert("RGBA").resize(NATIVE, Image.NEAREST)
    px = logo.load()
    for y in range(NATIVE[1]):
        for x in range(CROP[0], CROP[2]):
            if px[x, y][:3] not in COLORS:
                px[x, y] = (0, 0, 0, 0)
    for y, last in WIRES:
        for x in range(CROP[0], last + 1):
            px[x, y] = (0, 0, 0, 0)
    art = logo.crop(CROP)
    return art.crop(art.getbbox())


def icon(art, size, scale):
    big = art.resize((art.width * scale, art.height * scale), Image.NEAREST)
    out = Image.new("RGBA", (size, size), BACKGROUND)
    out.alpha_composite(big, ((size - big.width) // 2, (size - big.height) // 2))
    buf = io.BytesIO()
    out.convert("RGB").save(buf, "PNG", optimize=True)
    return buf.getvalue()


def favicon_art(size):
    n = size - 1
    art = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    px = art.load()
    for y in range(n):
        for x in range(n):
            a, b = x - y, x + y - (n - 1)
            if a == 0 or b == 0:
                continue  # the gaps along the diagonals; the left triangle is empty
            if a > 0:
                px[x, y] = SAPPHIRE if b < 0 else ORANGE
            elif b > 0:
                px[x, y] = LIME
    return art


def favicon():
    arts = [favicon_art(size) for size in FAVICON_SIZES]
    buf = io.BytesIO()
    arts[-1].save(buf, "ICO", sizes=[a.size for a in arts], append_images=arts[:-1])
    return buf.getvalue()


def main():
    check = "--check" in sys.argv[1:]
    art = diamonds()
    stale = []
    OUT.mkdir(parents=True, exist_ok=True)
    files = {name: icon(art, size, scale) for name, (size, scale) in ICONS.items()}
    files["favicon.ico"] = favicon()
    for name, data in files.items():
        path = OUT / name
        if check:
            if not path.exists() or path.read_bytes() != data:
                stale.append(name)
        else:
            path.write_bytes(data)
    if stale:
        sys.exit("out of date: " + ", ".join(stale) + " (run gen_icons.py)")


if __name__ == "__main__":
    main()
