"""Generate the basic Reso examples: an oscillator, OR, AND and XOR gates, a half adder,
a set/reset latch and a full adder.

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
latch        A wire that feeds itself stays on (a constant 1); XOR with it is NOT.
             Q' = S or (Q and not R), with S and R from an 8-stage ring.
full adder   Two half adders and an OR, on three clocks counting 0 to 7. Cin is
             delayed one step by a buffer to meet the first half adder's outputs.

The lamps start in the state they reach at the end of a cycle, so the
animations loop without a seam (a period of 2, 4 or 8 steps).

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
        assert min(x for x, _ in self.grid) >= 1 and min(y for _, y in self.grid) >= 1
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



def ring_8(b, oy, seg, on):
    """Eight stages, rows oy..oy+3, wires seg pixels long: W0 (the left column)
    -> W1 .. W4 along the top, W4 (the right column) -> W5 .. W7 -> W0 along the
    bottom. Wk is on at step t if W(k - t mod 8) starts on; `on` lists those k."""
    colors = "oslsosls"
    w = lambda k: colors[k].upper() if k in on else colors[k]
    x1 = seg + 4 * (seg + 2)                    # the right column
    b.hline(1, seg, oy, w(0)); b.hline(1, seg, oy + 3, w(0)); b.vline(1, oy + 1, oy + 2, w(0))
    for k in range(1, 5):
        x = 1 + seg + (k - 1) * (seg + 2)       # the stage's input; on the bottom, its output
        b.put(x, oy, '+'); b.put(x + 1, oy, '='); b.hline(x + 2, x + 1 + seg, oy, w(k))
        b.put(x, oy + 3, '='); b.put(x + 1, oy + 3, '+')
        b.hline(x + 2, x + 1 + seg, oy + 3, w(4 if k == 4 else 8 - k))
    b.vline(x1, oy + 1, oy + 2, w(4))


# A gate's body, rows 0-7 from its top: (first x, last x) relative to its back.
CURVED_BACK = [(0, 0), (0, 1), (1, 1), (1, 1), (1, 1), (1, 1), (0, 1), (0, 0)]
OR_BODY = [(1, 3), (2, 4), (2, 5), (2, 8), (2, 8), (2, 5), (2, 4), (1, 3)]
XOR_BODY = [(1, 3), (2, 4), (2, 5), (2, 7), (2, 7), (2, 5), (2, 4), (1, 3)]
AND_BODY = [(1, 4), (1, 6), (1, 7), (1, 7), (1, 7), (1, 7), (1, 6), (1, 4)]


def gate(b, kind, top, gx=GX):
    """A gate with its back at column gx, rows top..top+7; its inputs touch the
    back at the top and bottom rows. Its output is at gx+8, rows top+3..top+4."""
    if kind == "and":
        b.vline(gx, top, top + 7, '+')
    else:
        for r, (x0, x1) in enumerate(CURVED_BACK):
            b.hline(gx + x0, gx + x1, top + r, '+')
    body, fill = {"or": (OR_BODY, '='), "xor": (XOR_BODY, '^'), "and": (AND_BODY, '&')}[kind]
    for r, (x0, x1) in enumerate(body):
        b.hline(gx + x0, gx + x1, top + r, fill)
    if kind != "or":
        b.vline(gx + 8, top + 3, top + 4, '=')
    if kind == "xor":       # the XOR symbol's second curve, as decoration
        b.put(gx - 2, top + 1, '#'); b.vline(gx - 1, top + 2, top + 5, '#'); b.put(gx - 2, top + 6, '#')


def lamp(b, x, top, on, color='o'):
    """A wire from column x, rows top+3..top+4, to a 5x6 block at x+2..x+6."""
    c = color.upper() if on else color
    for y in (top + 3, top + 4):
        b.hline(x, x + 1, y, c)
    for y in range(top + 1, top + 7):
        b.hline(x + 2, x + 6, y, c)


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
    gate(b, kind, 3)
    lamp(b, GX + 9, 3, on=kind != "xor")  # the gate of 1, 1 (the last step of a cycle)
    return b


def half_adder_gates(b, a):
    """The XOR (rows 3-10) and AND (rows 13-20) of A and B; A crosses B."""
    b.hline(11, GX - 1, 3, a)           # A to the XOR's top
    b.vline(17, 4, 9, a)                # ... and down, across B, to the AND's bottom
    b.put(17, 10, '+')                  # the crossing
    b.vline(17, 11, 20, a)
    b.hline(18, GX - 1, 20, a)
    b.put(16, 10, 'l')                  # B to the XOR's bottom and the AND's top
    b.hline(18, GX - 1, 10, 'l')
    b.vline(GX - 1, 11, 13, 'l')
    gate(b, "xor", 3)
    gate(b, "and", 13)


def half_adder():
    b = Board()
    a = ring_a(b, first_on=True)
    ring_b(b)
    half_adder_gates(b, a)
    lamp(b, GX + 9, 3, on=False)        # sum of 1 + 1
    lamp(b, GX + 9, 13, on=True)        # carry of 1 + 1
    return b


def latch():
    """A set/reset latch: Q' = S or (Q and not R). S and R pulse 4 steps apart.

    ONE is a wire that feeds itself, so it stays on; NOT R is R XOR ONE. The
    AND's output node also touches an input on S, so it ORs S in."""
    b = Board()
    ring_8(b, 1, 3, on={4})             # W4 pulses at steps 0, 8, ...; W0 at 4, 12, ...
    b.vline(1, 5, 7, 'o'); b.hline(2, 5, 7, 'o'); b.put(5, 8, 'o')     # R (W0) to the NOT
    b.hline(3, 6, 16, 'L'); b.put(5, 17, '+'); b.put(6, 17, '=')       # ONE, holding itself on
    gate(b, "xor", 8, gx=6)             # NOT R = R XOR ONE
    b.hline(15, 16, 11, 'L'); b.hline(15, 16, 12, 'L')                 # NOT R to the AND
    gate(b, "and", 11, gx=17)           # Q and NOT R
    b.vline(26, 14, 15, '=')            # the output node, made longer ...
    b.put(26, 13, '+')                  # ... touches an input on S
    b.vline(23, 5, 6, 'O'); b.hline(24, 26, 6, 'O'); b.vline(26, 7, 12, 'O')  # S (W4)
    b.hline(27, 27, 14, 's'); b.hline(27, 27, 15, 's')                 # Q, to a lamp ...
    for y in range(12, 18):
        b.hline(28, 32, y, 's')
    b.vline(30, 18, 20, 's'); b.hline(16, 29, 20, 's'); b.vline(16, 18, 19, 's')  # ... and back
    return b


GX2 = 40                    # the back of the second half adder's gates


def full_adder():
    """Two half adders and an OR. A, B and Cin count from 0 to 7.

    The first half adder gives X1 = A XOR B and C1 = A AND B one step later, so
    Cin goes through one buffer (input, output) to keep up. The second gives
    the sum, X1 XOR Cin, and X1 AND Cin, whose output node also touches an
    input on C1 (the OR). Both outputs follow the inputs two steps later."""
    b = Board()
    a = ring_a(b, first_on=True)
    ring_b(b)
    ring_8(b, 14, 1, on={1, 2, 3, 4})   # W0 is Cin: 0 0 0 0 1 1 1 1
    half_adder_gates(b, a)
    # Cin, down from W0 and along the bottom, through the buffer, then up as Cd
    b.vline(1, 18, 24, 'o'); b.hline(2, 25, 24, 'o'); b.put(26, 24, '+'); b.put(27, 24, '=')
    b.hline(28, 33, 24, 'L'); b.put(33, 23, 'L'); b.put(33, 22, '+')    # crossing C1
    b.vline(33, 10, 21, 'L'); b.put(34, 10, 'L'); b.put(35, 10, '+')    # crossing X1
    b.hline(36, GX2 - 1, 10, 'L'); b.vline(GX2 - 1, 11, 13, 'L')       # to XOR2 and AND2
    # X1, from the first XOR, to the second XOR's top and, across Cd, the AND's bottom
    b.vline(31, 6, 7, 's'); b.vline(32, 3, 7, 's'); b.hline(33, GX2 - 1, 3, 's')
    b.vline(35, 4, 9, 's'); b.vline(35, 11, 20, 's'); b.hline(36, GX2 - 1, 20, 's')
    # C1, from the first AND, under everything to an input on the second AND's output
    b.vline(31, 16, 21, 'O'); b.hline(31, 32, 22, 'O'); b.hline(34, GX2 + 9, 22, 'O')
    b.vline(GX2 + 9, 19, 21, 'O'); b.put(GX2 + 9, 18, '+')
    gate(b, "xor", 3, gx=GX2)
    gate(b, "and", 13, gx=GX2)
    b.vline(GX2 + 9, 16, 17, '=')       # the AND's output, made longer to reach C1's input
    lamp(b, GX2 + 9, 3, on=False, color='l')    # sum of 0 + 1 + 1 (two steps back)
    b.vline(GX2 + 10, 16, 17, 'L')
    for y in range(14, 20):
        b.hline(GX2 + 11, GX2 + 15, y, 'L')     # carry of 0 + 1 + 1
    return b


# The clocks: A = 0 1 0 1 ..., B = 0 0 1 1 ..., C = 0 0 0 0 1 1 1 1 ...
A = lambda t: t % 2 == 1
B = lambda t: t % 4 >= 2
C = lambda t: t % 8 >= 4
CLOCKS = {(12, 3): A, (16, 10): B}
LAMP, LAMP2 = (GX + 13, 6), (GX + 13, 16)
EXAMPLES = {
    # name: (board, {pixel: its wire's state at step t})
    "oscillator": (oscillator(), {(1, 1): lambda t: t % 2 == 0, (10, 1): lambda t: t % 2 == 1}),
    "or_gate": (one_gate("or"), {**CLOCKS, LAMP: lambda t: A(t - 1) or B(t - 1)}),
    "and_gate": (one_gate("and"), {**CLOCKS, LAMP: lambda t: A(t - 1) and B(t - 1)}),
    "xor_gate": (one_gate("xor"), {**CLOCKS, LAMP: lambda t: A(t - 1) != B(t - 1)}),
    "half_adder": (half_adder(), {**CLOCKS, LAMP: lambda t: A(t - 1) != B(t - 1),
                                  LAMP2: lambda t: A(t - 1) and B(t - 1)}),
    "latch": (latch(), {(26, 7): lambda t: t % 8 == 0,              # S
                        (2, 7): lambda t: t % 8 == 4,               # R
                        (4, 16): lambda t: True,                    # ONE
                        (15, 11): lambda t: (t - 1) % 8 != 4,       # NOT R
                        (30, 14): lambda t: 1 <= t % 8 <= 5}),      # Q
    "full_adder": (full_adder(), {**CLOCKS, (1, 20): C,
                                  (GX2 + 13, 6): lambda t: A(t - 2) ^ B(t - 2) ^ C(t - 2),
                                  (GX2 + 13, 16): lambda t: A(t - 2) + B(t - 2) + C(t - 2) >= 2}),
}


def lit(img, xy):
    return img.getpixel(xy) in (PAL['O'], PAL['S'], PAL['L'])


def check(name, png, probes, reso):
    """Simulate 16 steps with the reso CLI and check each probed wire."""
    with tempfile.TemporaryDirectory() as tmp:
        subprocess.run([*reso, "-i", str(png), "-o", f"{tmp}/f_", "-n", "16"], check=True,
                       stdout=subprocess.DEVNULL)
        frames = [Image.open(f).convert("RGB") for f in [png] + sorted(Path(tmp).glob("f_*.png"))]
    for t, img in enumerate(frames):
        for xy, f in probes.items():
            if lit(img, xy) != f(t):
                sys.exit(f"{name}, step {t}: the wire at {xy} is {lit(img, xy)}, expected {f(t)}")
    print(f"ok: {name}")


if __name__ == "__main__":
    args = sys.argv[1:]
    checking = "--check" in args
    args = [a for a in args if a != "--check"]
    here = Path(__file__).parent
    reso = args or [str(here.parent.parent / "target/release/reso")]
    for name, (board, probes) in EXAMPLES.items():
        out = here / f"{name}.png"
        img = board.image()
        img.save(out)
        print(f"wrote {out} ({img.width}x{img.height})")
        if checking:
            check(name, out, probes, reso)
