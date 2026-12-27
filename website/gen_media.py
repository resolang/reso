#!/usr/bin/env python3
"""Make the website's small versions of files that are kept elsewhere in the repository:

  website/images/*.webp: the GIFs on the home page, as lossless WebP with one image pixel
      per circuit pixel (the page scales them up, with sharp edges).
  crates/reso-editor/assets/fonts/web/*.woff2: the fonts, for web pages. (The editor and
      player themselves have the .ttf files built in.)

    python3 website/gen_media.py [--check]

--check writes nothing and exits 1 if a file is missing or shows something else than its
source. Needs numpy, Pillow, fonttools and brotli. Run it after changing one of the GIFs.
"""
import pathlib
import shutil
import sys

import numpy as np
from fontTools.pens.recordingPen import RecordingPen
from fontTools.ttLib import TTFont
from PIL import Image

ROOT = pathlib.Path(__file__).resolve().parent.parent
IMAGES = ROOT / "website" / "images"
FONTS = ROOT / "crates" / "reso-editor" / "assets" / "fonts"
GIFS = [ROOT / "reso_logo.gif", ROOT / "book/src/images/demo.gif", ROOT / "examples/seven_segment/seven_segment.gif",
        *sorted((ROOT / "examples/basics").glob("*.gif"))]


def frames(path):
    """All frames (see-through pixels as zeros), and how long each shows (ms)."""
    with Image.open(path) as im:
        found, times = [], []
        for n in range(im.n_frames):
            im.seek(n)
            im.load()
            a = np.array(im.convert("RGBA"))   # the logo is see-through around the letters
            a[a[..., 3] == 0] = 0
            found.append(a)
            times.append(im.info["duration"])
        return np.array(found), times


def shrink(a):
    """Undo the GIF's scaling: one pixel for each block of equal ones."""
    for k in range(min(a.shape[1:3]), 1, -1):
        if a.shape[1] % k == 0 and a.shape[2] % k == 0:
            small = a[:, ::k, ::k]
            if (small.repeat(k, 1).repeat(k, 2) == a).all():
                return small
    return a


def timeline(a, times):
    """The image at each change, with its time: encoders may join equal frames."""
    out = []
    for image, ms in zip(a, times):
        if out and (out[-1][0] == image).all():
            out[-1][1] += ms
        else:
            out.append([image, ms])
    return out


def same_animation(path, want, times):
    if not path.exists():
        return False
    a, b = timeline(*frames(path)), timeline(want, times)
    return len(a) == len(b) and all(x[1] == y[1] and x[0].shape == y[0].shape and (x[0] == y[0]).all() for x, y in zip(a, b))


def same_font(path, source):
    """The same characters, widths and outlines (WOFF2 stores the tables differently)."""
    if not path.exists():
        return False
    a, b = TTFont(path), TTFont(source)
    if a.getBestCmap() != b.getBestCmap() or a["hmtx"].metrics != b["hmtx"].metrics or set(a.keys()) != set(b.keys()):
        return False
    glyphs = a.getGlyphSet(), b.getGlyphSet()
    for name in b.getGlyphOrder():
        pens = RecordingPen(), RecordingPen()
        for pen, glyph_set in zip(pens, glyphs):
            glyph_set[name].draw(pen)
        if pens[0].value != pens[1].value:
            return False
    return True


def main():
    check, stale = "--check" in sys.argv[1:], []
    IMAGES.mkdir(exist_ok=True)
    (FONTS / "web").mkdir(exist_ok=True)

    def report(path, source):
        print(f"{path.name}: {source.stat().st_size} -> {path.stat().st_size} bytes")

    for gif in GIFS:
        path = IMAGES / (gif.stem + ".webp")
        a, times = frames(gif)
        a = shrink(a)
        if not same_animation(path, a, times):
            if not check:
                first, *rest = map(Image.fromarray, a)
                first.save(path, save_all=True, append_images=rest, duration=times, loop=0, lossless=True, quality=80, method=4)
                report(path, gif)
            if check or not same_animation(path, a, times):
                stale.append(path)
    for ttf in sorted(FONTS.glob("*.ttf")):
        path = FONTS / "web" / (ttf.stem + ".woff2")
        if not same_font(path, ttf):
            if not check:
                font = TTFont(ttf)
                font.flavor = "woff2"
                font.save(path)
                report(path, ttf)
            if check or not same_font(path, ttf):
                stale.append(path)
    license_copy = FONTS / "web" / "OFL.txt"
    if not license_copy.exists() or license_copy.read_bytes() != (FONTS / "OFL.txt").read_bytes():
        if check:
            stale.append(license_copy)
        else:
            shutil.copyfile(FONTS / "OFL.txt", license_copy)
    for path in stale:
        print(f"out of date: {path.relative_to(ROOT)}")
    sys.exit(1 if stale else print("ok"))


if __name__ == "__main__":
    main()
