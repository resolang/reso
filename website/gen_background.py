#!/usr/bin/env python3
"""Make the website's background: a Celtic knot that is a working Reso circuit.

    python3 website/gen_background.py [--check] [reso]

Writes three files next to this script, which style.css puts on top of each other:
background-tile.png (one tile, all off, which repeats), background-signals.webp (only the
pixels that differ from it, running) and background-still.png (the same at step 0, for
reduced motion). Always simulates the circuit with the reso CLI (default:
../target/release/reso) and stops if a signal gets lost or leaks; --check writes nothing
and exits 1 if the files are out of date. Needs numpy and Pillow.

The knot lives on a lattice: strands run at 45 degrees and meet at the points (i, j) with
i + j odd, U pixels apart. TURNS says what happens at each: they cross (0), or both turn
back, left and right (1) or up and down (2). Crossings alternate over and under along each
strand by themselves, if "\\" is on top where i is even.

Things to know:
- Wires are 8-connected, so the strand below passes through the one on top as a diagonal
  line one pixel wide, and neither is cut: no crossing nodes. This needs two colors, so
  TURNS is chosen so that orange only ever meets sapphire.
- Each tile has two closed knots (they reach into the next tiles), each a ring of STAGES wires. The board is COLS x ROWS
  tiles, so that the few signals in SIGNALS do not repeat in every tile.
"""
import math
import pathlib
import subprocess
import sys
import tempfile
from collections import deque

import numpy as np
from PIL import Image

HERE = pathlib.Path(__file__).resolve().parent
N, U = 8, 20                # lattice points per tile, pixels between them
COLS, ROWS = 5, 4           # tiles on the board
TILE = N * U
STAGES = 16                 # wires in each knot, so also the steps until the picture repeats
DELAY = 240                 # ms per step
TURNS = "01100101011000200000002001100101"
GATES = [(0, 0), (4, 2), (4, 6), (2, 0)]   # AND and XOR in turn, in spaces with a crossing at each corner
# Where signals start: tile column, tile row, knot (0 or 1), stage
SIGNALS = [(0, 0, 0, 3), (2, 1, 1, 9), (4, 0, 1, 0), (1, 2, 0, 12), (3, 3, 0, 6), (0, 3, 1, 14)]

PALETTE = {
    "o": (128, 64, 0), "O": (255, 128, 0), "s": (0, 64, 128), "S": (0, 128, 255),
    "l": (64, 128, 0), "L": (128, 255, 0), "&": (0, 128, 64), "^": (0, 255, 128),
    "+": (64, 0, 128), "=": (128, 0, 255), ".": (0, 0, 0),
}

POINTS = [(i, j) for i in range(N) for j in range(N) if (i + j) % 2]
TURN = dict(zip(POINTS, map(int, TURNS)))


def strands():
    """Each closed strand of a tile, as a list of (point, direction in, direction out)."""
    seen, found = set(), []
    for start in POINTS:
        for way in ((1, 1), (1, -1), (-1, 1), (-1, -1)):
            if (start, way) in seen:
                continue
            strand, p, d = [], start, way
            while True:
                seen.add((p, d))
                p = ((p[0] + d[0]) % N, (p[1] + d[1]) % N)
                seen.add((p, (-d[0], -d[1])))   # the same strand, walked backwards
                out = {0: d, 1: (-d[0], d[1]), 2: (d[0], -d[1])}[TURN[p]]
                strand.append((p, d, out))
                d = out
                if (p, d) == (start, way):
                    break
            found.append(strand)
    return found


def in_strand(point, d, dx, dy):
    """Is the pixel at (dx, dy) from a lattice point part of the strand that enters it along d?"""
    if TURN[point]:
        cx, cy = (-d[0] * U, 0) if TURN[point] == 1 else (0, -d[1] * U)
        return abs(math.hypot(dx - cx, dy - cy) - U / math.sqrt(2)) <= 2.35
    falling = d[0] * d[1] > 0
    across, along = (dx - dy, dx + dy) if falling else (dx + dy, dx - dy)
    if falling == (point[0] % 2 == 0):                      # on top: whole, but for the thread below
        return abs(across) <= 3 and along != 0
    return across == 0 or (abs(across) <= 3 and abs(along) >= 7)


def draw_tile():
    """The tile as characters, and for each strand the pixel after each of its seams, in order
    (not wrapped to the tile: the knots reach over its edges)."""
    tile = np.full((TILE, TILE), ".")

    def put(x, y, c):
        tile[y % TILE, x % TILE] = c

    def get(x, y):
        return tile[y % TILE, x % TILE]

    knots = strands()
    assert len(knots) == 2 and all(len(k) == 2 * STAGES for k in knots)
    for color, strand in zip("os", knots):
        for p, d, _ in strand:
            for dy in range(-U, U + 1):
                for dx in range(abs(dy) - U, U - abs(dy) + 1):
                    if in_strand(p, d, dx, dy):
                        put(p[0] * U + dx, p[1] * U + dy, color)

    # Seams (input, then output) halfway between points, every second time; next to it
    # where a gate taps the wire
    taps = {((2 * i + a) % (2 * N), (2 * j - 1) % (2 * N)) for i, j in GATES for a in (-1, 1)}
    starts = []
    for strand in knots:
        middle = [((2 * p[0] + o[0]) % (2 * N), (2 * p[1] + o[1]) % (2 * N)) for p, _, o in strand]
        seams = []
        for k in range(0, len(strand), 2):
            seams.append(next(m % len(strand) for m in (k, k + 1, k - 1)
                              if middle[m % len(strand)] not in taps and m % len(strand) not in seams))
        starts.append([])
        at = [strand[0][0]]   # the points, not wrapped
        for _, _, (ox, oy) in strand:
            at.append((at[-1][0] + ox, at[-1][1] + oy))
        assert at[-1] == at[0], "not closed within the board"
        for k in sorted(seams):   # in the order signals pass them
            (i, j), (ox, oy) = at[k], strand[k][2]
            for a in range(U + 3):
                for b in range(U + 3):
                    x, y, t = i * U + ox * a, j * U + oy * b, a + b - U
                    if -2 <= t <= 1 and abs(a - b) <= 4 and get(x, y) != ".":
                        put(x, y, "+" if t < 0 else "=")
            starts[-1].append((i * U + ox * (U // 2 + 2), j * U + oy * (U // 2 + 2)))

    for n, (i, j) in enumerate(GATES):
        x, y = i * U, j * U
        for side in (-1, 1):
            wire = next(get(x + side * k, y - 8) for k in range(8, 14) if get(x + side * k, y - 8) != ".")
            for k in range(3, 13):
                for row in (-8, -7):
                    if get(x + side * k, y + row) == ".":
                        put(x + side * k, y + row, wire)
            for k in (3, 4):
                put(x + side * k, y - 6, wire)
            for k in (2, 3, 4, 5):
                put(x + side * k, y - 5, "+")
        node, rows = ("^", (5, 5, 4, 3, 1)) if n % 2 else ("&", (5, 5, 5, 4, 2))
        for row, half in enumerate(rows):
            for k in range(-half, half + 1):
                if not (node == "^" and row == 0 and abs(k) < 2):   # the XOR's notch
                    put(x + k, y - 4 + row, node)
        for k in (-1, 0, 1):
            put(x + k, y + 1, "=")
            put(x + k, y + 2, "=")
        for row, half in enumerate((1, 2, 3, 4, 3, 2, 1)):          # the lamp
            for k in range(-half, half + 1):
                put(x + k, y + 3 + row, "l")
    return tile, starts


def region(board, x, y):
    """The pixels of the wire at (x, y); wires are 8-connected and the board wraps."""
    h, w = board.shape
    x, y = x % w, y % h
    color, found, queue = board[y, x], {(y, x)}, deque([(y, x)])
    assert color in "os", f"no wire at {x}, {y}"
    while queue:
        a, b = queue.popleft()
        for i in (-1, 0, 1):
            for j in (-1, 0, 1):
                q = ((a + i) % h, (b + j) % w)
                if q not in found and board[q] == color:
                    found.add(q)
                    queue.append(q)
    return found


def to_rgb(board):
    return np.array([[PALETTE[c] for c in row] for row in board], np.uint8)


def simulate(reso, board, steps):
    """The board at steps 0 (as given) to `steps`; the CLI saves from step 1 on."""
    with tempfile.TemporaryDirectory() as tmp:
        tmp = pathlib.Path(tmp)
        Image.fromarray(to_rgb(board)).save(tmp / "in.png")
        subprocess.run([reso, "-i", tmp / "in.png", "-o", tmp / "step_", "-n", str(steps)],
                       check=True, stdout=subprocess.DEVNULL)
        return [to_rgb(board)] + [np.array(Image.open(f).convert("RGB")) for f in sorted(tmp.glob("step_*.png"))]


def make(reso):
    tile, starts = draw_tile()
    board = np.tile(tile, (ROWS, COLS))
    off = to_rgb(board)
    knots = [[region(board, x + c * TILE, y + r * TILE) for x, y in starts[k]] for c, r, k, _ in SIGNALS]
    for wires, (_, _, _, stage) in zip(knots, SIGNALS):
        for p in wires[stage]:
            board[p] = board[p].upper()

    frames = simulate(reso, board, 2 * STAGES)
    # Exactly these wires may be on: in each lit knot, the one the signal has reached
    on = [PALETTE["O"], PALETTE["S"]]
    for t, frame in enumerate(frames):
        want = np.zeros(board.shape, bool)
        for wires, (_, _, _, stage) in zip(knots, SIGNALS):
            for p in wires[(stage + t) % STAGES]:
                want[p] = True
        got = (frame == on[0]).all(2) | (frame == on[1]).all(2)
        assert (got == want).all(), f"step {t}: a signal got lost or leaked"
    # The lamps are off at first, so take the second time around
    assert (frames[STAGES] == frames[2 * STAGES]).all(), "does not repeat"
    return to_rgb(tile), off, frames[STAGES:2 * STAGES]


def see_through(rgb, hidden):
    """An image of `rgb`, see-through where `hidden`."""
    return Image.fromarray(np.dstack([np.where(hidden[..., None], 0, rgb), np.where(hidden, 0, 255)]).astype(np.uint8))


def stacked(top, off):
    """What the page shows: `top` over the repeated tile."""
    a = np.array(top.convert("RGBA"))
    return np.where(a[..., 3:] == 0, off, a[..., :3])


def up_to_date(paths, tile, off, frames):
    if not all(p.exists() for p in paths):
        return False
    tile_png, still_png, signals = map(Image.open, paths)
    if (stacked(tile_png, np.zeros_like(tile)) != tile).any() or (stacked(still_png, off) != frames[0]).any():
        return False
    if signals.n_frames != len(frames):
        return False
    for n, frame in enumerate(frames):
        signals.seek(n)
        if (stacked(signals, off) != frame).any():
            return False
    return True


def main():
    args = [a for a in sys.argv[1:] if a != "--check"]
    reso = args[0] if args else str(HERE.parent / "target" / "release" / "reso")
    tile, off, frames = make(reso)
    paths = [HERE / f"background-{name}" for name in ("tile.png", "still.png", "signals.webp")]
    if "--check" not in sys.argv[1:]:
        see_through(tile, (tile == 0).all(2)).quantize(16).save(paths[0], optimize=True)
        first, *rest = [see_through(f, (f == off).all(2)) for f in frames]
        first.quantize(16).save(paths[1], optimize=True)
        first.save(paths[2], save_all=True, append_images=rest, duration=DELAY, loop=0, lossless=True, quality=80, method=4)
        print("wrote " + ", ".join(f"{p.name} ({p.stat().st_size} bytes)" for p in paths))
    if not up_to_date(paths, tile, off, frames):
        sys.exit("the background files are out of date")
    print(f"ok: {len(SIGNALS)} signals on {COLS * TILE} x {ROWS * TILE} pixels, repeats every {STAGES} steps")


if __name__ == "__main__":
    main()
