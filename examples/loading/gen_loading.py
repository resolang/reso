#!/usr/bin/env python3
"""Generate loading indicators that are working Reso circuits.

    python3 gen_loading.py [reso]     # default: ../../target/release/reso

Writes <name>.png (the circuit) and <name>.gif (two pixels per pixel, see-through, one
period) next to this script. The reso CLI simulates every frame; the script stops if a
circuit does not repeat after its period or does not move. hourglass_turned.gif also has a few
frames in which the finished picture itself is turned around. Needs numpy and Pillow.

Things to know:
- A stage is a wire; between two stages is a gap 2 pixels wide with a small bridge, an input
  and then an output. The gap keeps wires of one color apart (wires are 8-connected).
- A gate looks at each input region alone, so all its wires must touch the same one.
- Colors are only on or off, so tails are made of several stages that are on.
"""
import math
import pathlib
import subprocess
import sys
import tempfile

import numpy as np
from PIL import Image

HERE = pathlib.Path(__file__).resolve().parent
PALETTE = {
    "o": (128, 64, 0), "O": (255, 128, 0), "s": (0, 64, 128), "S": (0, 128, 255),
    "l": (64, 128, 0), "L": (128, 255, 0), "&": (0, 128, 64), "^": (0, 255, 128),
    "+": (64, 0, 128), "=": (128, 0, 255), ".": (0, 0, 0),
}


def blank(w, h=None):
    return np.full((h or w, w), ".")


def lit(color, on):
    return color.upper() if on else color


def ring(b, c, r, half, n, color, on, way=1, bridge=1.0, turn=0.5, skip=()):
    """A ring of n stages around (c, c), stage 0 centred on the top (turn=0.5) or starting
    there (turn=0). Signals run clockwise (way=1) or the other way (-1)."""
    for y in range(b.shape[0]):
        for x in range(b.shape[1]):
            dx, dy = (x - c) * way, y - c
            rho = math.hypot(dx, dy)
            if abs(rho - r) > half:
                continue
            at = (math.atan2(dx, -dy) / (2 * math.pi) * n + turn) % n
            seam = round(at)
            d = rho * math.sin((at - seam) * 2 * math.pi / n) + 1e-6    # pixels past the nearest seam
            if -1 <= d < 1:
                if abs(rho - r) <= bridge and seam % n not in skip:
                    b[y, x] = "+" if d < 0 else "="
            else:
                b[y, x] = lit(color, int(at) % n in on)


def disc(b, cx, cy, r, c):
    for y in range(b.shape[0]):
        for x in range(b.shape[1]):
            if math.hypot(x - cx, y - cy) <= r:
                b[y, x] = c


def tail(head, length, n):
    return {(head - k) % n for k in range(length)}


def vortex():
    """Three rings in step; the shorter tails inside make it a swoosh."""
    n, b = 24, blank(71)
    for r, color, length in ((31.5, "o", 13), (24.5, "l", 9), (17.5, "s", 5)):
        ring(b, 35, r, 2.6, n, color, tail(0, length, n))
    return b, n, 50


def spokes():
    """The Ajax spinner: twelve spokes on a thin ring."""
    n, b, c = 12, blank(65), 32
    on = tail(0, 5, n)
    ring(b, c, 14, 1.2, n, "s", on, bridge=1.2)
    for k in range(n):
        a = 2 * math.pi * k / n
        for y in range(65):
            for x in range(65):
                dx, dy = x - c, y - c
                along, across = dx * math.sin(a) - dy * math.cos(a), dx * math.cos(a) + dy * math.sin(a)
                if math.hypot(along - min(max(along, 16.5), 27.5), across) <= 2.7 and b[y, x] not in "+=":
                    b[y, x] = lit("s", k in on)
    return b, n, 80


def johnson():
    """A ring that feeds itself through a NOT (XOR with a wire that stays on): a Johnson
    counter. It fills up, then empties."""
    n, c, b = 20, 32, blank(65)
    ring(b, c, 27, 3.6, n, "l", (), turn=0, skip=(0,))
    top = c - 27
    b[top - 4:top + 5, c - 1:c + 2] = "."
    b[top - 1:top + 2, c - 1] = "+"
    b[top - 2:top + 3, c] = "^"
    b[top - 1:top + 2, c + 1] = "="
    b[top + 2:top + 4, c - 1] = b[top + 3, c] = "+"    # one input for both: a gate looks at each input alone
    disc(b, c, c, 6.5, "O")            # always on, through its own bridge
    b[top + 4:c, c] = "O"
    b[c, c + 7:c + 9] = ("+", "=")
    b[c - 1, c + 8:c + 10] = "."
    b[c + 1, c + 8] = "O"
    b[c + 1, c + 7] = "O"
    return b, 2 * n, 50


def barber():
    """Candy stripes. The board's edges wrap, so the end feeds the start."""
    pitch, stages, h = 8, 16, 14
    w, b = pitch * stages, blank(pitch * stages, 20)
    inset = {0: 5, 1: 3, 2: 2, 3: 1, 4: 1}
    for y in range(h):
        edge = inset.get(min(y, h - 1 - y), 0)
        for x in range(w):
            if min(x, w - 1 - x) < edge:
                continue
            t = (x + y) % w
            k, p = divmod(t, pitch)
            if p < 6:
                b[y + 3, x] = lit("s", k % 4 < 2)
            elif abs(y - 6.5) < 2:
                b[y + 3, x] = "+" if p == 6 else "="
    return b, 4, 110


def crossing_strand(path, w, h, n, half, on, smooth=True):
    """A closed strand of n stages along `path`, points around the board's middle. It starts
    in the middle going up right and passes it again halfway, going down right. There the
    lower strand is a thread one pixel wide, which passes between the other's pixels: wires
    are 8-connected. Give smooth=False if the path has sharp corners."""
    path = np.array(path)
    step = np.hypot(*(np.roll(path, -1, 0) - path).T)
    s = np.cumsum(step) - step
    # Where each stage ends; the two at the crossing (0 and n/2) are twice as long
    unit = step.sum() / (n + 2)
    ends = [unit * (k + 1 + (k >= n // 2)) for k in range(n)]
    b = blank(w, h)
    color = lambda k: lit("o" if k < n // 2 else "s", k in on)
    for y in range(h):
        for x in range(w):
            X, Y = x - w // 2, y - h // 2
            if abs(X) + abs(Y) <= 11:
                rise, fall = X + Y, X - Y
                if abs(rise) <= 3 and fall != 0:
                    b[y, x] = color(0)
                elif rise == 0 or fall == 0 or (abs(fall) <= 3 and abs(rise) >= 7):
                    b[y, x] = color(n // 2)
                continue
            dist = np.hypot(path[:, 0] - X, path[:, 1] - Y)
            i = int(dist.argmin())
            if dist[i] > half:
                continue
            seam = min(range(n), key=lambda k: abs(ends[k] - s[i]))
            j = i if smooth else int(np.searchsorted(s, ends[seam])) % len(path)
            nx, ny = path[(j + 1) % len(path)] - path[j - 1]
            px, py = np.array([np.interp(ends[seam], s, path[:, j]) for j in (0, 1)])
            t = ((X - px) * nx + (Y - py) * ny) / math.hypot(nx, ny) + 1e-6
            if -1 <= t < 1:
                if dist[i] <= 1.1:
                    b[y, x] = "+" if t < 0 else "="
            else:
                b[y, x] = color(sum(e <= s[i] for e in ends) % n)
    return b


def infinity():
    """A figure eight."""
    n, r, steps = 20, 15, 400
    d, q = r * math.sqrt(2), r / math.sqrt(2)
    path = []
    for side in (1, -1):               # out along one diagonal, around the lobe, and back
        for k in range(steps):
            path.append((side * q * k / steps, -q * k / steps))
        for k in range(3 * steps):
            a = math.radians(-135 + 270 * k / (3 * steps))
            path.append((side * (d + r * math.cos(a)), r * math.sin(a)))
        for k in range(steps):
            path.append((side * q * (1 - k / steps), q * (1 - k / steps)))
    return crossing_strand(path, 83, 41, n, 2.9, tail(0, 6, n)), n, 60


def feed():
    """The feed icon: a dot, two arcs, and a thin wire back."""
    b, x0, y0 = blank(46), 9, 34
    for y in range(46):
        for x in range(46):
            rho = math.hypot(x - x0, y - y0)
            if rho <= 5.3:
                b[y, x] = "O"
            elif x >= x0 - 5 and y <= y0 + 5:
                for color, a, z in (("o", 13, 19), ("o", 24, 30)):
                    if a <= rho < z:
                        b[y, x] = color
    # up from the dot to each arc, with a bridge
    b[y0 - 10:y0 - 5, x0] = "O"
    b[y0 - 11, x0], b[y0 - 12, x0] = "+", "="
    b[y0 - 13, x0] = "o"
    b[y0 - 20:y0 - 18, x0] = "o"
    b[y0 - 21, x0] = "+"
    b[y0 - 22, x0] = "="
    b[y0 - 23, x0] = "o"
    # back under everything
    b[y0 + 6, x0 + 27], b[y0 + 7, x0 + 27] = "+", "="
    b[y0 + 8, x0:x0 + 28] = "s"
    b[y0 + 7, x0], b[y0 + 6, x0] = "+", "="
    return b, 4, 200


def scanner():
    """KITT's scanner: a signal runs right along the top and left along the bottom, and each
    lamp lights for both."""
    m, pitch = 10, 8
    b = blank(m * pitch + 7, 24)
    on = tail(0, 3, 2 * m)
    for k in range(m):
        x = 3 + k * pitch
        for y, stage in ((3, k), (20, 2 * m - 1 - k)):
            b[y, x:x + 6] = lit("s", stage in on)
            if k < m - 1:
                b[y, x + 6:x + 8] = ("+", "=") if y == 3 else ("=", "+")
        b[4, x + 2:x + 4] = b[19, x + 2:x + 4] = "+"
        b[5, x + 2:x + 4] = b[18, x + 2:x + 4] = "="
        b[6:18, x:x + 6] = "o"
        for y in (6, 17):
            b[y, x] = b[y, x + 5] = "."
    left, right = 1, m * pitch + 3
    b[3, right - 2:right + 1] = lit("s", m - 1 in on)
    b[4:11, right] = lit("s", m - 1 in on)
    b[11, right], b[12, right] = "+", "="
    b[13:21, right] = b[20, right - 2:right + 1] = lit("s", m in on)
    b[20, left:4] = b[13:21, left] = lit("s", 2 * m - 1 in on)
    b[12, left], b[11, left] = "+", "="
    b[3, left:4] = b[3:11, left] = lit("s", 0 in on)
    return b, 2 * m, 60


def rendezvous():
    """Two rings turn opposite ways, one in 12 steps and one in 8. When both signals are at
    the top, or both at the bottom, an AND lights the ring between them."""
    c, b = 33, blank(67)
    ring(b, c, 29, 2.6, 12, "o", tail(0, 3, 12))
    ring(b, c, 12, 2.6, 8, "s", tail(0, 3, 8), way=-1)
    for y in range(67):
        for x in range(67):
            if abs(math.hypot(x - c, y - c) - 20.5) <= 2.6 and abs(x - c) >= 4:
                b[y, x] = "l"
    for up in (-1, 1):
        for k in range(15, 27):        # one input, from ring to ring
            b[c + up * k, c] = "+"
        for k in (19, 20, 21):
            b[c + up * k, c - 1] = b[c + up * k, c + 1] = "&"
            b[c + up * k, c - 3:c - 1] = b[c + up * k, c + 2:c + 4] = "="
    return b, 24, 100


def dots():
    """Three dots, and a wire back under them."""
    b = blank(39, 19)
    for k, color in enumerate("Ols"):
        disc(b, 8 + 11 * k, 7, 4.3, color)
        if k:
            b[7, 8 + 11 * k - 6:8 + 11 * k - 4] = ("+", "=")
    b[7, 35:37] = ("+", "=")
    b[7:16, 37] = b[15, 1:38] = b[7:16, 1] = "o"
    b[7, 2:4] = ("+", "=")
    return b, 4, 180


# Hourglasses. In the first three, the sand is a ring with half of its stages on, so opposite
# stages are each other's NOT: when a piece of the top goes out, one at the bottom comes on.
# Each side of the glass is a stage too, the way from one bulb to the other. After half a
# period the picture is upside down, as if the glass had been turned.

def glass(w, h, sand, near, wall, stages, links):
    """Sand, bulb by bulb, in a glass. `sand(x, d)` is the stage (0 is first in the bottom
    bulb), '+', '=' or None at x from the middle and d from the waist, for the bottom bulb;
    the top one is the same turned around. `near(x, y)` is the distance to the inside of the
    glass, which is `wall` thick. `links(n)` are the pixels from the last stage to the wall
    (out) and from the wall to the first (in), at the right."""
    b, half, tall = blank(w, h), stages // 2, near.tall
    on = tail(half - 1, half, stages)
    for y in range(h):
        for x in range(w):
            X, Y = x - w // 2, y - h // 2
            side = 1 if Y > 0 else -1
            c = sand(side * X, abs(Y)) if Y else None
            if c is not None:
                b[y, x] = c if isinstance(c, str) else lit("o", c + (0 if side > 0 else half) in on)
            elif 2 < near(X, Y) <= 2 + wall:
                right = Y < -tall or (X > 0 and Y <= tall)      # with the lid; the left has the floor
                if (right and Y <= tall - 2) or (not right and Y >= 2 - tall):
                    b[y, x] = lit("s", (half - 1 if right else stages - 1) in on)
    for X, Y, c in links:
        b[h // 2 + Y, w // 2 + X] = b[h // 2 - Y, w // 2 - X] = c
    return b


def poured(rows, thick, wide, wall):
    """Sand in level rows."""
    pitch = thick + 2
    tall = rows * pitch - 2

    def width(d):
        return 2 + round((wide - 2) * math.sin(math.pi / 2 * min(1, max(0, d - thick - 1) / (0.7 * tall))))

    inside = np.array([(x, y) for y in range(-tall, tall + 1) for x in range(-width(abs(y)), width(abs(y)) + 1)])

    def near(x, y):
        return np.hypot(inside[:, 0] - x, inside[:, 1] - y).min()
    near.tall = tall

    def sand(x, d):
        if d > tall or abs(x) > width(d):
            return None
        k, p = divmod(d - 1, pitch)
        if p < thick:
            return rows - 1 - k
        return ("=" if p == thick else "+") if abs(x) <= 1 else None

    y, first = 1 + thick // 2, tall - thick // 2
    links = [(3, y, "+"), (4, y, "="), (wide + 1, -first, "="), (wide + 2, -first, "+")]
    margin = math.ceil(wall) + 4
    return glass(2 * (wide + margin) + 1, 2 * (tall + margin) + 1, sand, near, wall, 2 * rows + 2, links), 2 * rows + 2


def hourglass_sand():
    """Row by row, from the top bulb to the bottom one, then turned."""
    b, period = poured(8, 3, 17, 2.3)
    return b, period, 120


def hourglass_cursor():
    """The same, as small as a mouse pointer."""
    b, period = poured(3, 2, 6, 1)
    return b, period, 200


def hourglass_grains():
    """Ten grains, one at a time."""
    rows, r = 4, 4.3
    spots = []
    for k in range(rows - 1, -1, -1):          # back and forth, from the floor to the waist
        row = [((j - k / 2) * 12, 6 + k * 10.4) for j in range(k + 1)]
        spots += row if (rows - k) % 2 else row[::-1]
    base, top = 18, round(6 + 3 * 10.4)

    def near(x, y):
        """Distance to 4.5 around the triangle of the grains' middles."""
        x, y = abs(x), abs(y)
        def to(ax, ay, bx, by):
            t = min(1, max(0, ((x - ax) * (bx - ax) + (y - ay) * (by - ay)) / ((bx - ax) ** 2 + (by - ay) ** 2)))
            return math.hypot(x - ax - t * (bx - ax), y - ay - t * (by - ay))
        if 6 <= y <= top and x <= base * (y - 6) / (top - 6):
            return 0
        return min(to(0, 6, base, top), to(0, top, base, top)) - 4.5
    near.tall = top + 4

    def sand(x, d):
        for k, (px, py) in enumerate(spots):
            if math.hypot(x - px, d - py) <= r:
                return k
        for k, ((px, py), (qx, qy)) in enumerate(zip(spots, spots[1:])):
            length = math.hypot(qx - px, qy - py)
            ux, uy = (qx - px) / length, (qy - py) / length
            t = (x - px) * ux + (d - py) * uy - length / 2 + 1e-6
            if abs(t) <= length / 2 and abs((x - px) * uy - (d - py) * ux) <= 1.1:
                return "+" if -1 <= t < 0 else "=" if 0 <= t < 1 else k + (t > 0)
        return None

    links = [(5, 6, "+"), (6, 6, "="), (7, 6, "="), (base + 5, -top, "="), (base + 6, -top, "+")]
    return glass(61, 101, sand, near, 2.3, 22, links), 22, 100


def hourglass_flow():
    """Sand that never runs out: it sinks to the waist and spreads below. The board's edges
    wrap, so the lower lid feeds the upper one."""
    tall, wide, pitch, bands = 34, 18, 5, 14       # bands + 2 lids: a multiple of the period
    w, h = 2 * wide + 13, 2 * tall + 15        # beyond the sand: gap 2, lid 3, half a seam
    b = blank(w, h)

    def width(d):
        return 3 + (wide - 3) * math.sin(math.pi / 2 * min(1, max(0, d - 3) / (0.75 * tall)))

    inside = np.array([(x, y) for y in range(-tall, tall + 1) for x in range(-wide, wide + 1)
                       if abs(x) <= width(abs(y))])
    for y in range(h):
        for x in range(w):
            X, Y = x - w // 2, y - h // 2
            if abs(Y) <= tall and abs(X) <= width(abs(Y)):
                # V-shaped bands above the waist, and the other way up below it
                t = math.floor(Y + 0.5 * abs(X) * (1 if Y < 0 else -1)) + tall + 1
                k, p = divmod(t, pitch)
                if p >= 2:
                    b[y, x] = lit("o", k % 4 < 2)
                elif abs(X) <= 1:
                    b[y, x] = "+" if p == 0 else "="
            elif tall + 3 <= abs(Y) <= tall + 5 and abs(X) <= wide + 5:
                b[y, x] = lit("s", (bands if Y > 0 else -1) % 4 < 2)     # the lids
            elif abs(Y) <= tall and 2 < np.hypot(inside[:, 0] - X, inside[:, 1] - Y).min() <= 4:
                b[y, x] = "s"          # the glass: no output touches it
    for x in (w // 2 - 1, w // 2, w // 2 + 1):
        for y, c in ((-tall - 2, "+"), (-tall - 1, "="), (tall + 1, "+"), (tall + 2, "="),
                     (tall + 6, "+"), (tall + 7, "="), (-tall - 7, "="), (-tall - 6, "=")):
            b[h // 2 + y, x] = c
    return b, 4, 140


def hourglass_turn():
    """Two opposite wedges are an hourglass, so a ring of wedges can turn one around."""
    n, b = 16, blank(79)
    on = {(k + side) % n for k in (-1, 0, 1) for side in (0, n // 2)}
    ring(b, 39, 19.5, 12.3, n, "o", on)
    ring(b, 39, 35.5, 1.4, n, "s", on)
    return b, n // 2, 120


def hourglass_outline():
    """One line drawing the glass."""
    n, a, steps = 22, 23, 460            # 22: the corners are in the middle of a stage
    corners = [(0, 0), (a, -a), (-a, -a), (0, 0), (a, a), (-a, a), (0, 0)]
    path = []
    for (px, py), (qx, qy) in zip(corners, corners[1:]):
        m = round(math.hypot(qx - px, qy - py) * steps / a)
        path += [(px + (qx - px) * k / m, py + (qy - py) * k / m) for k in range(m)]
    path, r = np.array(path), steps // 4       # round the corners
    path = sum(np.roll(path, k, 0) for k in range(-r, r + 1)) / (2 * r + 1)
    return crossing_strand(path, 59, 57, n, 2.9, tail(0, 6, n), smooth=False), n, 60


ALL = [vortex, spokes, johnson, barber, infinity, feed, scanner, rendezvous, dots,
       hourglass_sand, hourglass_grains, hourglass_flow, hourglass_turn, hourglass_outline, hourglass_cursor]


def make(reso, fn):
    b, period, delay = fn()
    rgb = np.array([[PALETTE[c] for c in row] for row in b], np.uint8)
    warm = 2 * period                  # until lamps and the like have settled
    with tempfile.TemporaryDirectory() as tmp:
        tmp = pathlib.Path(tmp)
        Image.fromarray(rgb).save(tmp / "in.png")
        subprocess.run([reso, "-i", tmp / "in.png", "-o", tmp / "step_", "-n", str(warm + period)],
                       check=True, stdout=subprocess.DEVNULL)
        steps = [np.array(Image.open(f).convert("RGB")) for f in sorted(tmp.glob("step_*.png"))]
    frames = steps[warm - 1:warm - 1 + period]
    assert (steps[-1] == frames[0]).all(), f"{fn.__name__}: does not repeat after {period} steps"
    assert len({f.tobytes() for f in frames}) == period, f"{fn.__name__}: repeats too soon"
    Image.fromarray(frames[0]).save(HERE / f"{fn.__name__}.png", optimize=True)

    save_gif(fn.__name__, frames, [delay] * period)
    if fn is hourglass_sand:
        turned(frames)
    return frames


def save_gif(name, frames, delays):
    colors = [(0, 0, 0)] + [c for k, c in PALETTE.items() if k != "."]
    images = []
    for f in frames:
        index = np.zeros(f.shape[:2], np.uint8)
        for i, color in enumerate(colors):
            index[(f == color).all(2)] = i
        im = Image.fromarray(index.repeat(2, 0).repeat(2, 1), "P")
        im.putpalette([v for color in colors for v in color])
        images.append(im)
    path = HERE / f"{name}.gif"
    images[0].save(path, save_all=True, append_images=images[1:], duration=delays, loop=0,
                   transparency=0, background=0, disposal=2, optimize=False)
    h, w = frames[0].shape[:2]
    print(f"{name}: {w} x {h}, {len(frames)} frames, {sum(delays)} ms, {path.stat().st_size} bytes")


def turned(frames):
    """hourglass_turned.gif: half a period of hourglass_sand, then the picture itself turns
    around (those frames are not simulation steps), which gives the first frame again."""
    half = len(frames) // 2
    start = next(t for t in range(len(frames)) if (frames[t][:frames[t].shape[0] // 2] == PALETTE["o"]).all(2).sum() == 0
                 and (frames[t][frames[t].shape[0] // 2:] == PALETTE["O"]).all(2).sum() == 0)
    run = [frames[(start + k) % len(frames)] for k in range(half + 1)]
    assert (run[-1][::-1, ::-1] == run[0]).all(), "half a period is not half a turn"
    h, w = run[0].shape[:2]
    size = math.ceil(math.hypot(h, w)) | 1
    def place(f, angle):
        big = np.zeros((size, size, 3), np.uint8)
        y, x = (size - h) // 2, (size - w) // 2
        big[y:y + h, x:x + w] = f
        return np.array(Image.fromarray(big).rotate(-angle))
    turn = [place(run[-1], a) for a in (12, 38, 66, 90, 114, 142, 168)]
    save_gif("hourglass_turned", [place(f, 0) for f in run] + turn, [120] * half + [360] + [50] * len(turn))


def main():
    reso = sys.argv[1] if len(sys.argv) > 1 else str(HERE.parents[1] / "target" / "release" / "reso")
    for fn in ALL:
        make(reso, fn)


if __name__ == "__main__":
    main()
