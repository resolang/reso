"""Generate the basic Reso examples: an oscillator, OR, AND and XOR gates, a half adder.

    python3 gen_basics.py [--check] [reso ...]   # writes the PNGs; --check also simulates them

Each image is written as <name>.png next to this script. With --check, each is
simulated with the reso CLI (default: target/release/reso) and its wires are
checked step by step.

Design
------
oscillator   Wire -> input -> output -> wire -> input -> output -> the first wire:
             a ring of two wires, one on. They swap every step.
clocks       The gate examples share two rings: A (two stages, one token) blinks
             0 1 0 1 ..., B (four stages, two tokens) goes 0 0 1 1 ..., so
             together they cycle through 00, 01, 10, 11.
gates        A and B both touch one input region, the gate's flat or curved back.
             OR is just that input and a big output region; AND and XOR put a
             big logic region between the input and a small output. Nodes can be
             any size and shape, so the gates are drawn as gates. The result
             goes to a big wire block, a lamp, one step later.
half adder   The clocks drive an XOR (sum) and an AND (carry). A reaches the AND
             over B's wire through a wire crossing.

The lamps start in the state they reach at the end of a cycle, so the
animations loop without a seam (a period of 4 steps).

Pixels: wires are 8-connected per color, everything else 4-connected; regions
touch only orthogonally. `put` refuses to overwrite a pixel with something
else, so the layout can't silently collide.
"""
import subprocess
import sys
import tempfile
from pathlib import Path

from PIL import Image

PAL = {
    'o': (128, 64, 0), 'O': (255, 128, 0),
    's': (0, 64, 128), 'S': (0, 128, 255),
    'l': (64, 128, 0), 'L': (128, 255, 0),
    '&': (0, 128, 64), '^': (0, 255, 128),
    '+': (64, 0, 128), '=': (128, 0, 255),
    '#': (160, 160, 160),   # decoration (off-palette): the XOR symbol's extra curve
}
EMPTY = (0, 0, 0)

GX = 22                     # the column of a gate's input (its back)


class Board:
    def __init__(self):
        self.grid = {}

    def put(self, x, y, c):
        old = self.grid.get((x, y))
        if old is not None and old != c:
            raise ValueError(f"pixel ({x}, {y}) is {old!r}, can't make it {c!r}")
        self.grid[(x, y)] = c

    def hline(self, x0, x1, y, c):
        for x in range(min(x0, x1), max(x0, x1) + 1):
            self.put(x, y, c)

    def vline(self, x, y0, y1, c):
        for y in range(min(y0, y1), max(y0, y1) + 1):
            self.put(x, y, c)

    def image(self):
        w = max(x for x, _ in self.grid) + 2    # a margin, so nothing touches across the torus edge
        h = max(y for _, y in self.grid) + 2
        img = Image.new("RGB", (w, h), EMPTY)
        for (x, y), c in self.grid.items():
            img.putpixel((x, y), PAL[c])
        return img


def ring_a(b, first_on):
    """Two stages, rows 1-4: orange -> sapphire along the top, back along the bottom."""
    o, s = ('O', 's') if first_on else ('o', 'S')
    b.hline(1, 4, 1, o); b.put(5, 1, '+'); b.put(6, 1, '='); b.hline(7, 10, 1, s)
    b.vline(1, 2, 3, o); b.vline(10, 2, 3, s)
    b.hline(1, 4, 4, o); b.put(5, 4, '='); b.put(6, 4, '+'); b.hline(7, 10, 4, s)
    return s       # the sapphire wire is A


def ring_b(b):
    """Four stages, rows 8-11: orange -> sapphire -> lime along the top, lime ->
    sapphire -> orange along the bottom. Orange and the bottom sapphire start on,
    so lime (B) goes 0 0 1 1."""
    b.hline(1, 4, 8, 'O'); b.put(5, 8, '+'); b.put(6, 8, '='); b.hline(7, 9, 8, 's')
    b.put(10, 8, '+'); b.put(11, 8, '='); b.hline(12, 15, 8, 'l')
    b.vline(1, 9, 10, 'O'); b.vline(15, 9, 10, 'l')
    b.hline(1, 4, 11, 'O'); b.put(5, 11, '='); b.put(6, 11, '+'); b.hline(7, 9, 11, 'S')
    b.put(10, 11, '='); b.put(11, 11, '+'); b.hline(12, 15, 11, 'l')


# A gate's body, rows 0-7 from its top: (first x, last x) relative to GX.
CURVED_BACK = [(0, 0), (0, 1), (1, 1), (1, 1), (1, 1), (1, 1), (0, 1), (0, 0)]
OR_BODY = [(1, 3), (2, 4), (2, 5), (2, 8), (2, 8), (2, 5), (2, 4), (1, 3)]
XOR_BODY = [(1, 3), (2, 4), (2, 5), (2, 7), (2, 7), (2, 5), (2, 4), (1, 3)]
AND_BODY = [(1, 4), (1, 6), (1, 7), (1, 7), (1, 7), (1, 7), (1, 6), (1, 4)]


def gate(b, kind, top, lamp_on):
    """A gate with its back at column GX, rows top..top+7; its inputs touch the
    back at the top and bottom rows. Its output feeds a lamp."""
    if kind == "and":
        b.vline(GX, top, top + 7, '+')
    else:
        for r, (x0, x1) in enumerate(CURVED_BACK):
            b.hline(GX + x0, GX + x1, top + r, '+')
    body, fill = {"or": (OR_BODY, '='), "xor": (XOR_BODY, '^'), "and": (AND_BODY, '&')}[kind]
    for r, (x0, x1) in enumerate(body):
        b.hline(GX + x0, GX + x1, top + r, fill)
    if kind != "or":
        b.vline(GX + 8, top + 3, top + 4, '=')
    if kind == "xor":       # the XOR symbol's second curve, as decoration
        b.put(GX - 2, top + 1, '#'); b.vline(GX - 1, top + 2, top + 5, '#'); b.put(GX - 2, top + 6, '#')
    lamp = 'O' if lamp_on else 'o'
    for y in (top + 3, top + 4):
        b.hline(GX + 9, GX + 10, y, lamp)
    for y in range(top + 1, top + 7):
        b.hline(GX + 11, GX + 15, y, lamp)


def oscillator():
    b = Board()
    ring_a(b, first_on=True)
    return b


def one_gate(kind):
    b = Board()
    a = ring_a(b, first_on=True)
    ring_b(b)
    b.hline(11, GX - 1, 3, a)           # A to the gate's top
    b.hline(16, GX - 1, 10, 'l')        # B to its bottom
    gate(b, kind, 3, lamp_on=kind != "xor")  # the gate of 1, 1 (the last step of a cycle)
    return b


def half_adder():
    b = Board()
    a = ring_a(b, first_on=True)
    ring_b(b)
    b.hline(11, GX - 1, 3, a)           # A to the XOR's top
    b.vline(17, 4, 9, a)                # ... and down, across B, to the AND's bottom
    b.put(17, 10, '+')                  # the crossing
    b.vline(17, 11, 20, a)
    b.hline(18, GX - 1, 20, a)
    b.put(16, 10, 'l')                  # B to the XOR's bottom and the AND's top
    b.hline(18, GX - 1, 10, 'l')
    b.vline(GX - 1, 11, 13, 'l')
    gate(b, "xor", 3, lamp_on=False)    # sum of 1 + 1
    gate(b, "and", 13, lamp_on=True)    # carry of 1 + 1
    return b


LAMP = (GX + 13, 6)
EXAMPLES = {
    # name: (board, {lamp pixel: its value as a function of A and B one step before})
    "oscillator": (oscillator(), {}),
    "or_gate": (one_gate("or"), {LAMP: lambda a, b: a or b}),
    "and_gate": (one_gate("and"), {LAMP: lambda a, b: a and b}),
    "xor_gate": (one_gate("xor"), {LAMP: lambda a, b: a != b}),
    "half_adder": (half_adder(), {LAMP: lambda a, b: a != b, (GX + 13, 16): lambda a, b: a and b}),
}


def lit(img, xy):
    return img.getpixel(xy) in (PAL['O'], PAL['S'], PAL['L'])


def check(name, png, lamps, reso):
    """Simulate 8 steps with the reso CLI and check the clocks and the lamps."""
    with tempfile.TemporaryDirectory() as tmp:
        subprocess.run([*reso, "-i", str(png), "-o", f"{tmp}/f_", "-n", "8"], check=True,
                       stdout=subprocess.DEVNULL)
        frames = [Image.open(f).convert("RGB") for f in [png] + sorted(Path(tmp).glob("f_*.png"))]
    for t, img in enumerate(frames):
        if name == "oscillator":
            got, want = (lit(img, (1, 1)), lit(img, (10, 1))), (t % 2 == 0, t % 2 == 1)
        else:
            a, b = (t - 1) % 2 == 1, (t - 1) % 4 >= 2
            got = (lit(img, (12, 3)), lit(img, (16, 10)), *(lit(img, p) for p in lamps))
            want = (t % 2 == 1, t % 4 >= 2, *(f(a, b) for f in lamps.values()))
        if got != want:
            sys.exit(f"{name}, step {t}: {got}, expected {want}")
    print(f"ok: {name}")


if __name__ == "__main__":
    args = sys.argv[1:]
    checking = "--check" in args
    args = [a for a in args if a != "--check"]
    here = Path(__file__).parent
    reso = args or [str(here.parent.parent / "target/release/reso")]
    for name, (board, lamps) in EXAMPLES.items():
        out = here / f"{name}.png"
        img = board.image()
        img.save(out)
        print(f"wrote {out} ({img.width}x{img.height})")
        if checking:
            check(name, out, lamps, reso)
