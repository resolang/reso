#!/usr/bin/env python3
"""Write the palette downloads into book/src/palettes/, in Lospec's formats:
PNG (1x, 8x, 32x), JASC PAL, Photoshop ASE, Paint.NET TXT, GIMP GPL and HEX.

  RESO-12: the twelve colors the compiler knows (book/src/palette.md).
           The files mirror lospec.com/palette-list/reso-12 byte for byte,
           except the PNGs, whose pixels match.
  RESO-48: the 48 reserved colors, by hue, each as saturated, dark, light and
           unsaturated (the "Reserved 48-color palette" table in palette.md).

The website (build.sh) and the book serve these files.
Run from anywhere: python3 website/gen_palettes.py [--check]
--check writes nothing and exits 1 if any file is missing or out of date.
"""
import io
import pathlib
import struct
import sys

from PIL import Image

OUT = pathlib.Path(__file__).resolve().parent.parent / "book" / "src" / "palettes"

RESO_12 = [
    "804000", "ff8000", "004080", "0080ff", "408000", "80ff00",
    "008040", "00ff80", "400080", "8000ff", "ffffff", "000000",
]

# Rows: hues. Columns: saturated (1), dark (2), light (3), unsaturated (4).
RESO_48 = [
    "ff0000", "800000", "ff8080", "804040",  # red
    "ffff00", "808000", "ffff80", "808040",  # yellow
    "00ff00", "008000", "80ff80", "408040",  # green
    "00ffff", "008080", "80ffff", "408080",  # cyan
    "0000ff", "000080", "8080ff", "404080",  # blue
    "ff00ff", "800080", "ff80ff", "804080",  # magenta
    "ff8000", "804000", "ffc080", "806040",  # orange
    "80ff00", "408000", "c0ff80", "608040",  # lime
    "00ff80", "008040", "80ffc0", "408060",  # teal
    "0080ff", "004080", "80c0ff", "406080",  # sapphire
    "8000ff", "400080", "c080ff", "604080",  # purple
    "ff0080", "800040", "ff80c0", "804060",  # violet
]

# RESO-12's description, as on Lospec.
DESCRIPTION_12 = (
    "Bisecting the RGB cube yields the six tertiary hues of RGB. We select two shades from five of "
    "these hues, plus black and white. This yields twelve colors which can be arranged in particular "
    "patterns to be interpreted as a circuit by the Reso compiler. In doing so, the piece comes to "
    "life, blinking its state for any to see. This language is Turing complete. Beyond these twelve, "
    "all other colors are free, allowing one to embed a Reso circuit into pixel-art of any palette. "
    "(Reso is FOSS and is in the 0.0.x release, with more details at https://resolang.dev/)"
)
DESCRIPTION_48 = (
    "The 48 colors reserved by Reso for current and future features: twelve hues, each saturated, "
    "dark, light and unsaturated. More at https://resolang.dev/"
)

PALETTES = [
    # (file stem, name, description, colors, from Lospec)
    ("reso-12", "RESO-12", DESCRIPTION_12, RESO_12, True),
    ("reso-48", "RESO-48", DESCRIPTION_48, RESO_48, False),
]

NL = "\r\n"  # Lospec's files use CRLF


def rgb(hex_):
    return tuple(int(hex_[i:i + 2], 16) for i in (0, 2, 4))


def lines(rows):
    return (NL.join(rows) + NL).encode("ascii")


def gpl(name, desc, colors, lospec):
    rows = ["GIMP Palette", f"#Palette Name: {name}", f"#Description: {desc}", f"#Colors: {len(colors)}"]
    rows += ["{}\t{}\t{}\t{}".format(*rgb(c), c) for c in colors]
    return lines(rows)


def paint_net(name, desc, colors, lospec):
    rows = [";paint.net Palette File"]
    if lospec:
        rows.append(";Downloaded from Lospec.com/palette-list")
    rows += [f";Palette Name: {name}", f";Description: {desc}", f";Colors: {len(colors)}"]
    rows += ["FF" + c for c in colors]
    return lines(rows)


def hex_file(name, desc, colors, lospec):
    return lines(colors)


def jasc_pal(name, desc, colors, lospec):
    return lines(["JASC-PAL", "0100", str(len(colors))] + ["{} {} {}".format(*rgb(c)) for c in colors])


def ase(name, desc, colors, lospec):
    """Adobe Swatch Exchange 1.0: one global RGB swatch per color, named by its hex code."""
    out = b"ASEF" + struct.pack(">HHI", 1, 0, len(colors))
    for c in colors:
        title = (c + "\0").encode("utf-16-be")
        body = struct.pack(">H", len(c) + 1) + title + b"RGB "
        body += struct.pack(">3f", *(v / 255 for v in rgb(c))) + struct.pack(">H", 0)
        out += struct.pack(">HI", 1, len(body)) + body
    return out


def png(scale):
    def make(name, desc, colors, lospec):
        im = Image.new("P", (len(colors), 1))
        im.putpalette([v for c in colors for v in rgb(c)])
        im.putdata(range(len(colors)))
        im = im.resize((len(colors) * scale, scale), Image.NEAREST)
        buf = io.BytesIO()
        im.save(buf, "PNG", optimize=True)
        return buf.getvalue()
    return make


FORMATS = [
    ("-1x.png", png(1)), ("-8x.png", png(8)), ("-32x.png", png(32)),
    (".pal", jasc_pal), (".ase", ase), (".txt", paint_net), (".gpl", gpl), (".hex", hex_file),
]


def same(path, data):
    if not path.exists():
        return False
    if path.suffix == ".png":  # encoders differ: compare pixels
        a, b = Image.open(path).convert("RGB"), Image.open(io.BytesIO(data)).convert("RGB")
        return a.size == b.size and a.tobytes() == b.tobytes()
    return path.read_bytes() == data


def main():
    check = "--check" in sys.argv[1:]
    stale = []
    for stem, name, desc, colors, lospec in PALETTES:
        for suffix, make in FORMATS:
            path = OUT / (stem + suffix)
            data = make(name, desc, colors, lospec)
            if same(path, data):
                continue
            stale.append(path)
            if not check:
                path.write_bytes(data)
    verb = "out of date" if check else "wrote"
    for path in stale:
        print(f"{verb}: {path.relative_to(OUT.parent.parent.parent)}")
    if check and stale:
        sys.exit(1)


if __name__ == "__main__":
    main()
