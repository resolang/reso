"""Generate a Reso hex counter: a clock, a 4-bit counter, and a seven-segment display.

    python3 gen_seven_segment.py [out.png]          # writes seven_segment.png
    python3 gen_seven_segment.py --check [reso]     # also simulates it and checks every digit

Design
------
clock     A ring of 8 buffers (input, output) with one token in it. The token
          passes stage W0 every 8 steps: that is the pulse P.
counter   Synchronous: T0 = P, Tk = P & Q0 & ... & Q(k-1), all in one step,
          and each bit is an XOR register, Qk' = Qk ^ Tk. Each bit has a
          complement register too, NQk, built the same way and starting on,
          so the decoder gets NOT for free and every bit flips on the same step.
decoder   Two planes of taps: 16 ANDs (one per hex digit, over Qk or NQk) make
          the minterm lines m0..m15; 7 ORs over those make the segments.
          A plane's lines are columns of input pixels with a wire pixel at
          each of their own taps; each tap runs straight to its gate, crossing
          the other lines (wire crossings), so nothing needs to be planar.
display   Seven big orange blocks, one wire each, routed without crossings.

Timing: a pulse at step t gives T at t+1, the new count at t+2, minterms at
t+3, and segments at t+4. The display shows 0, 1, ... F, 0, ... one digit per
8 steps.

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
}
EMPTY = (0, 0, 0)

# Segments of each hex digit, as on a calculator: 0-9, A, b, C, d, E, F
SEGMENTS = "abcdefg"
DIGITS = ["abcdef", "bc", "abdeg", "abcdg", "bcfg", "acdfg", "acdefg", "abc",
          "abcdefg", "abcdfg", "abcefg", "cdefg", "adef", "bcdeg", "adefg", "aefg"]

grid = {}


def put(x, y, c):
    old = grid.get((x, y))
    if old is not None and old != c:
        raise ValueError(f"pixel ({x}, {y}) is {old!r}, can't make it {c!r}")
    grid[(x, y)] = c


def wire(color, on):
    return color.upper() if on else color


def hline(x0, x1, y, c):
    for x in range(min(x0, x1), max(x0, x1) + 1):
        put(x, y, c)


def vline(x, y0, y1, c):
    for y in range(min(y0, y1), max(y0, y1) + 1):
        put(x, y, c)


# ---------------------------------------------------------------- layout
Y2 = 4                      # top of the AND plane
X2 = 30                     # the Q0 column
LIT = [X2 + 4 * j for j in range(8)]   # Q0, NQ0, Q1, NQ1, Q2, NQ2, Q3, NQ3
XP = X2 - 4                 # the P column (pulse)
XA = LIT[7] + 4             # gate column: input bar, then AND, output, line

def lit(bit, value):
    """Column index of Qbit (value 1) or NQbit (value 0)."""
    return 2 * bit + (0 if value else 1)

# AND plane: one block of 4 taps per digit
products = []               # (gate, [column], first row, output row)
row = Y2
for d in range(16):
    products.append(("and", [lit(b, (d >> b) & 1) for b in range(4)], row, row + 3))
    row += 8
MINTERM_ROW = [p[3] for p in products]

# T plane, under it: T0 = P, Tk = P & Q0 & ... & Q(k-1). Column "P" is -1.
Y1 = row
for k in range(4):
    cols = [-1] + [lit(b, 1) for b in range(k)]
    products.append(("and", cols, row, row))
    row += 2 * len(cols) + 2
T_ROW = [p[3] for p in products[16:]]
LAST_TAP = row - 4
YB = LAST_TAP + 3           # register row: the bottom of each column

def colx(j):
    return XP if j == -1 else LIT[j]

# Taps: each runs right from its column to the gate column
own = {j: set() for j in range(-1, 8)}
for gate, cols, top, out in products:
    rows = [top + 2 * i for i in range(len(cols))]
    for j, y in zip(cols, rows):
        own[j].add(y)
    for y in rows:          # the input bar
        put(XA, y, '+')
    for y in range(top, rows[-1] + 1):
        put(XA, y, '+')
        put(XA + 1, y, '&')
    put(XA + 2, out, '=')

# Initial state: count 0, so Q off and NQ on
def lit_on(j):
    return j >= 0 and j % 2 == 1

def lit_color(j):
    return 's' if j == -1 else 'l'

for j in range(-1, 8):
    x = colx(j)
    if j == -1:
        top, bottom = Y1 - 1, max(own[j])
        put(x, top, wire('s', False))
    else:
        top, bottom = Y2, YB
    for y in range(top if j >= 0 else Y1, bottom + 1):
        if y in own[j] or (j >= 0 and y == YB):
            put(x, y, wire(lit_color(j), lit_on(j)))
        else:
            put(x, y, '+')

for gate, cols, top, out in products:
    for i, j in enumerate(cols):
        y = top + 2 * i
        for x in range(colx(j) + 1, XA):
            if x in LIT and LIT.index(x) > j:
                assert grid[(x, y)] == '+', (x, y)
            else:
                put(x, y, wire(lit_color(j), lit_on(j)))

# Registers at the bottom of each column: input under R, XOR, output beside R.
# Tk reaches both Qk's and NQk's input with a U under them.
for j in range(8):
    x = LIT[j]
    put(x, YB + 1, '+')
    put(x + 1, YB + 1, '^')
    put(x + 1, YB, '=')
for k in range(4):
    x = LIT[2 * k]
    put(x, YB + 2, 's'); put(x + 4, YB + 2, 's')
    hline(x, x + 4, YB + 3, 's')

# T wires: from the gates, right to their own lane, down under the registers, left, up
for k in range(4):
    lane = XA + 5 + 2 * (3 - k)
    bottom = YB + 5 + 2 * (3 - k)
    hline(XA + 3, lane, T_ROW[k], 's')
    vline(lane, T_ROW[k], bottom, 's')
    hline(LIT[2 * k] + 2, lane, bottom, 's')
    vline(LIT[2 * k] + 2, YB + 4, bottom, 's')

# Clock: a ring of 8 buffers; P is taken from stage W0, at the ring's bottom right
CX, CY, CW, CH = 2, Y1 - 16, 20, 6
ring = ([(CX + i, CY) for i in range(CW)] + [(CX + CW, CY + i) for i in range(CH)]
        + [(CX + CW - i, CY + CH) for i in range(CW)] + [(CX, CY + CH - i) for i in range(CH)])
corner = ring.index((CX + CW, CY + CH))
starts = [corner + 3 + i * len(ring) // 8 for i in range(8)]       # buffer inputs
starts = [s % len(ring) for s in starts]
buffer_pixels = {}
for s in starts:
    buffer_pixels[s] = '+'
    buffer_pixels[(s + 1) % len(ring)] = '='
stage = 0
stage_of = {}
for i in range(len(ring)):
    n = (corner + i) % len(ring)
    if n in buffer_pixels:
        if buffer_pixels[n] == '=':
            stage += 1
        continue
    stage_of[n] = stage % 8       # the stage holding the corner is W0
TOKEN = 1                          # start the token in W1: the first pulse is at step 7
for n, (x, y) in enumerate(ring):
    put(x, y, buffer_pixels.get(n) or wire('s', stage_of[n] == TOKEN))
# P: from the ring's corner down and right, into the top of the P column
vline(CX + CW, CY + CH + 1, Y1 - 4, 's')
hline(CX + CW, XP, Y1 - 4, 's')
vline(XP, Y1 - 4, Y1 - 2, 's')

# OR plane: the minterm lines run right; each segment's taps run down to its bar.
ORDER = "degfabc"           # left to right, so the routes to the display don't cross
X3 = XA + 20
tap_cols = {}               # segment -> [(column, digit)]
x = X3
for s in ORDER:
    if s in "ab":           # room for the display between the left and right routes
        x += 20
    tap_cols[s] = []
    for d in range(16):
        if s in DIGITS[d]:
            tap_cols[s].append((x, d))
            x += 2
    x += 4
X_LAST = x - 6
YBAR = MINTERM_ROW[15] + 2

own3 = {d: set() for d in range(16)}
for s in ORDER:
    for c, d in tap_cols[s]:
        own3[d].add(c)
for d in range(16):
    y, on = MINTERM_ROW[d], d == 0
    for x in range(XA + 3, X_LAST + 1):
        put(x, y, wire('s', on) if x < X3 - 1 or x in own3[d] else '+')
for s in ORDER:
    for c, d in tap_cols[s]:
        for y in range(MINTERM_ROW[d] + 1, YBAR):
            if y in MINTERM_ROW:
                assert grid[(c, y)] == '+'
            else:
                put(c, y, wire('s', d == 0))
    cols = [c for c, _ in tap_cols[s]]
    hline(cols[0], cols[-1], YBAR, '+')

# Display
T, L, G = 6, 24, 2
W, H = 2 * T + 2 * G + L, 3 * T + 4 * G + 2 * L
out_x = {}
for s in ORDER:
    cols = [c for c, _ in tap_cols[s]]
    out_x[s] = cols[-1] if s in "degf" else cols[0] if s in "bc" else cols[len(cols) // 2]
DX = out_x["a"] - W // 2
BUS = YBAR + 4
DY = BUS + 10
rects = {
    "a": (DX + T + G, DY, L, T),
    "f": (DX, DY + T + G, T, L),
    "b": (DX + T + 2 * G + L, DY + T + G, T, L),
    "g": (DX + T + G, DY + T + 2 * G + L, L, T),
    "e": (DX, DY + 2 * T + 3 * G + L, T, L),
    "c": (DX + T + 2 * G + L, DY + 2 * T + 3 * G + L, T, L),
    "d": (DX + T + G, DY + 2 * T + 4 * G + 2 * L, L, T),
}
for s, (x0, y0, w, h) in rects.items():
    on = s in DIGITS[0]
    for x in range(x0, x0 + w):
        for y in range(y0, y0 + h):
            put(x, y, wire('o', on))

def route(s, points):
    """A wire from segment s's gate output through `points` (corners)."""
    c = wire('o', s in DIGITS[0])
    put(out_x[s], YBAR + 1, '=')
    pts = [(out_x[s], YBAR + 2)] + points
    for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
        hline(x0, x1, y0, c) if y0 == y1 else vline(x0, y0, y1, c)

mid = lambda s: rects[s][1] + rects[s][3] // 2
lanes = {"f": (DX - 3, BUS), "g": (DX - 5, BUS + 2), "e": (DX - 7, BUS + 4), "d": (DX - 9, BUS + 6),
         "b": (DX + W + 2, BUS), "c": (DX + W + 4, BUS + 2)}
for s in "fe":
    lx, by = lanes[s]
    route(s, [(out_x[s], by), (lx, by), (lx, mid(s)), (DX - 1, mid(s))])
lx, by = lanes["g"]
route("g", [(out_x["g"], by), (lx, by), (lx, mid("g")), (DX + T + G - 1, mid("g"))])
lx, by = lanes["d"]
route("d", [(out_x["d"], by), (lx, by), (lx, DY + H + 1), (DX + W // 2, DY + H + 1), (DX + W // 2, DY + H)])
for s in "bc":
    lx, by = lanes[s]
    route(s, [(out_x[s], by), (lx, by), (lx, mid(s)), (DX + W, mid(s))])
route("a", [(out_x["a"], DY - 1)])

# ---------------------------------------------------------------- image
def image():
    xs = [x for x, _ in grid]
    ys = [y for _, y in grid]
    assert min(xs) >= 2 and min(ys) >= 2
    w, h = max(xs) + 3, max(ys) + 3     # a margin, so nothing touches across the torus edge
    img = Image.new("RGB", (w, h), EMPTY)
    for (x, y), c in grid.items():
        img.putpixel((x, y), PAL[c])
    return img


def check(png, reso):
    """Simulate with the reso CLI and check the display reads 0, 1, ... F, 0."""
    with tempfile.TemporaryDirectory() as tmp:
        n = 8 * 18 + 12
        subprocess.run([*reso, "-i", str(png), "-o", f"{tmp}/f_", "-n", str(n)], check=True,
                       stdout=subprocess.DEVNULL)
        frames = sorted(Path(tmp).glob("f_*.png"))
        seen = []
        for f in [png] + frames:
            img = Image.open(f).convert("RGB")
            lit_segs = "".join(s for s in SEGMENTS
                               if img.getpixel((rects[s][0] + 1, rects[s][1] + 1)) == PAL['O'])
            seen.append(lit_segs)
    # The pulse is at step 7, then every 8; the display follows 4 steps later.
    for t, segs in enumerate(seen):
        want = DIGITS[0] if t < 11 else DIGITS[((t - 11) // 8 + 1) % 16]
        if segs != want:
            sys.exit(f"step {t}: segments {segs!r}, expected {want!r}")
    print(f"ok: {len(seen) - 1} steps, the display counts 0 to F and wraps")


if __name__ == "__main__":
    args = sys.argv[1:]
    checking = "--check" in args
    args = [a for a in args if a != "--check"]
    here = Path(__file__).parent
    out = Path(args[0]) if args and args[0].endswith(".png") else here / "seven_segment.png"
    img = image()
    img.save(out)
    print(f"wrote {out} ({img.width}x{img.height})")
    if checking:
        reso = args[1:] or [str(here.parent.parent / "target/release/reso")]
        check(out, reso)
