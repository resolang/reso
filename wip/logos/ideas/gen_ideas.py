"""Six further logo ideas for Reso, each a working circuit.

    python3 gen_ideas.py [reso]    # writes <idea>.png, <idea>.gif and <idea>_icon.png next to this script

Every board is run with the reso CLI (default: ../../../target/release/reso) and the script stops
if it does not loop in the expected number of steps, or if a part that should move stands still.
Needs numpy and Pillow.
"""
import glob, math, subprocess, sys, tempfile
from pathlib import Path
import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
PAL = {'o': (128, 64, 0), 'O': (255, 128, 0), 's': (0, 64, 128), 'S': (0, 128, 255), 'l': (64, 128, 0),
       'L': (128, 255, 0), '&': (0, 128, 64), '^': (0, 255, 128), '+': (64, 0, 128), '=': (128, 0, 255), '.': (0, 0, 0)}


def board(w, h):
    y, x = np.mgrid[0:h, 0:w]
    return np.full((h, w), '.'), x + .5, y + .5


def lit(c, on):
    return c.upper() if on else c


# --- letters: strokes in a box 1 high, y down ---------------------------------------------
def arc(cx, cy, rx, ry, a, b, n=40):
    return [(cx + rx * math.cos(math.radians(t)), cy + ry * math.sin(math.radians(t))) for t in np.linspace(a, b, n)]


LET = {  # advance width, strokes
    'r': (.56, [[(0, 0), (0, 1)], arc(.42, .42, .42, .42, 180, 285)]),
    'e': (.86, [[(0, .5), (.86, .5)] + arc(.43, .5, .43, .5, 0, -315)]),
    's': (.74, [arc(.37, .25, .37, .25, -25, -270) + arc(.37, .75, .37, .25, -90, 155)]),
    'o': (.86, [arc(.43, .5, .43, .5, 0, 360)]),
}


def dist(pts, x, y):
    d = np.full(x.shape, 1e9)
    for (ax, ay), (bx, by) in zip(pts, pts[1:]):
        vx, vy = bx - ax, by - ay
        n = vx * vx + vy * vy or 1
        t = np.clip(((x - ax) * vx + (y - ay) * vy) / n, 0, 1)
        d = np.minimum(d, np.hypot(x - ax - t * vx, y - ay - t * vy))
    return d


def letter(ch, x, y, x0, y0, size, t):
    """Mask of a letter whose stroke centers fill `size`; t is the stroke width."""
    return np.min([dist([(x0 + a * size, y0 + b * size) for a, b in s], x, y) for s in LET[ch][1]], axis=0) <= t / 2


def word(g, x, y, text, x0, y0, size, t, gap, colors):
    for ch, c in zip(text, colors):
        g[letter(ch, x, y, x0, y0, size, t)] = c
        x0 += LET[ch][0] * size + t + gap
    return x0


# --- the ideas: each returns (board, steps per loop, box of the icon) -----------------------
def cube():
    """Three wires, three faces: light goes around a cube."""
    a = 60
    g, x, y = board(2 * a + 296, 2 * a + 20)
    cx, cy = a + 10, a + 10
    u, v = x - cx, y - cy
    hexa = (abs(u) <= a) & (abs(v) + abs(u) / 2 <= a)
    ul, ur = v - u / 2, v + u / 2          # 0 on the seams that go up-left and up-right
    top = hexa & (ul < 0) & (ur < 0)
    left = hexa & (u < 0) & ~top
    right = hexa & (u > 0) & ~top
    g[top], g[left], g[right] = 'S', 'O', 'l'
    t = 4.5
    far = np.hypot(u, v) > 8
    # each face hands its state on: input strip on the giving side, output strip on the taking one
    for m, c in ((top & (u < 0) & (ul > -t), '+'), (left & (ul < t), '='),
                 (left & (u > -t * .8), '+'), (right & (u < t * .8), '='),
                 (right & (ur < t), '+'), (top & (u > 0) & (ur > -t), '=')):
        g[m] = c if c else '.'
    g[hexa & ~far] = '.'
    word(g, x, y, 'reso', 2 * a + 46, cy - 27, 54, 14, 7, '====')
    return g, 3, (4, 4, 2 * a + 16, 2 * a + 16)


def resonator():
    """The o is a resonator: a wave runs out through the rings and is fed back to the middle."""
    n, r0, w, p = 6, 9, 6, 2
    R = r0 + n * (w + 2 * p)
    size = 2 * R - 18
    x0 = 24
    g, x, y = board(515, 2 * R + 20)
    on = lambda k: (k % 4) in (0, 1)
    ox = 515 - R - 10
    u, v = x - ox, y - (R + 10)
    r = np.hypot(u, v)
    g[r <= r0] = lit('o', on(0))
    for k in range(n):
        i = r0 + k * (w + 2 * p)
        g[(r > i) & (r <= i + p)] = '+'
        g[(r > i + p) & (r <= i + 2 * p)] = '='
        g[(r > i + 2 * p) & (r <= i + 2 * p + w)] = lit('slo'[k % 3], on(k + 1))
    lane, wall = 3, 6
    back = v > 0
    g[back & (abs(u) <= wall) & (r > r0 - 1)] = '.'   # the slot for the way back
    top, end = r0 + 4, R - w
    g[back & (abs(u) <= lane) & (v > top) & (v < end)] = lit('s', on(n + 1))
    g[back & (abs(u) <= lane) & (v > r0 - 1) & (v <= top - 2)] = '='
    g[back & (abs(u) <= lane) & (v > top - 2) & (v <= top)] = '+'
    g[back & (abs(u) <= lane) & (v >= end) & (v < end + 3)] = '='
    g[back & (abs(u) <= lane) & (v >= end + 3) & (r <= R)] = '+'
    g[back & (abs(u) > lane) & (abs(u) <= wall) & (v >= end + 3) & (r <= R)] = '+'
    t = 20
    word(g, x, y, 'res', x0, 19, size, t, 8, 'OSL')
    # a wire keeps its state by feeding itself: one input and one output pixel pair, set in each letter's edge
    keep(g, 'OSL', ox - R - 4)
    return g, 4, (ox - R - 2, 8, ox + R + 2, 2 * R + 12)


def keep(g, colors, xmax):
    """Give each letter a small + = notch, in its lowest row, so that it stays on."""
    for c in colors:
        ys, xs = np.nonzero(g[:, :int(xmax)] == c)
        yb = ys.max()
        row = np.sort(xs[ys == yb])
        m = int(row[len(row) // 2])
        g[yb - 1:yb + 1, m - 2:m] = '+'
        g[yb - 1:yb + 1, m:m + 2] = '='


def segments():
    """A seven-segment display can spell reso; a pulse along the bottom writes it again and again."""
    T, L, V, S = 10, 16, 26, 6                   # segment width and lengths; strip stage
    pitch, dw, H = 8 * S, 2 * T + L, 3 * T + 2 * V
    N = 4 * pitch // S
    g, x, y = board(4 * pitch, H + 32)
    hold = N - 2
    on = lambda k: (-k) % N < hold
    y0, base = 10, 10 + H
    shape = {'r': 'eg', 'e': 'adefg', 's': 'acdfg', 'o': 'cdeg'}
    hops = {'r': ['eg'], 'e': ['de', 'ef', 'eg', 'fa'], 's': ['dc', 'cg', 'gf', 'fa'], 'o': ['dc', 'de', 'cg']}
    for i, ch in enumerate('reso'):
        X = i * pitch + (pitch - dw) // 2
        box = {'a': (X + T, y0, L, T), 'g': (X + T, y0 + T + V, L, T), 'd': (X + T, y0 + 2 * (T + V), L, T),
               'f': (X, y0 + T, T, V), 'b': (X + T + L, y0 + T, T, V),
               'e': (X, y0 + 2 * T + V, T, V), 'c': (X + T + L, y0 + 2 * T + V, T, V)}
        first = 'e' if ch == 'r' else 'd'
        fx = X if ch == 'r' else X + T + 2
        k0 = fx // S
        when = {first: k0 + 1}
        for a, b in hops[ch]:
            when[b] = when[a] + 1
        for s, (bx, by, bw, bh) in box.items():
            g[by:by + bh, bx:bx + bw] = lit('o', s in shape[ch] and on(when[s]))
            if s in 'bcef':                      # diagonal neighbors would join: open the inner corners
                g[[by, by + bh - 1], bx + (T - 1 if s in 'ef' else 0)] = '.'
        for a, b in hops[ch]:                    # the corner between two segments, split on its diagonal
            jx = X if not ({'c'} & {a, b}) else X + T + L
            jy = y0 + (0 if 'a' in (a, b) else 2 * (T + V) if 'd' in (a, b) else T + V)
            for py in range(T):
                for px in range(T):
                    near = {}
                    for s in (a, b):
                        near[s] = {'a': (T - 1 - px), 'd': (px if jx > X else T - 1 - px), 'g': (px if jx > X else T - 1 - px),
                                   'f': (T - 1 - py if jy < y0 + T else py), 'e': (py if jy > y0 + 2 * T + V else T - 1 - py), 'c': (py if jy > y0 + 2 * T + V else T - 1 - py)}[s]
                    d = near[a] - near[b]
                    if {a, b} == {'e', 'f'}:
                        continue
                    qx = px if jx == X else T - 1 - px     # round the outer corners
                    qy = py if jy == y0 else T - 1 - py if jy > y0 + 2 * T + V else 99
                    if qx < 6 and qy < 6 and math.hypot(6 - qx - .5, 6 - qy - .5) > 6:
                        continue
                    if d < 0 or (d == 0 and near[a] > 0): g[jy + py, jx + px] = '+'
                    elif d > 0: g[jy + py, jx + px] = '='
            if jy == y0 + T + V:                 # keep off the unlit segment above or below
                up, down = 'fe' if jx == X else 'bc'
                if up not in (a, b): g[jy, jx:jx + T] = '.'
                if down not in (a, b): g[jy + T - 1, jx:jx + T] = '.'
        if ch == 'e':                            # e gives to both f (above) and g (beside)
            j = y0 + T + V
            g[j:j + T, X:X + T] = '='
            g[j + T - 4:j + T, X:X + T] = '+'
            g[j + T - 4:j + T, X + T - 1] = '.'
        # the feed from the strip below; r's leg reaches down to the base line
        if ch == 'r':
            ex, ey, ew, eh = box['e']
            g[ey + eh:ey + eh + T, ex:ex + ew] = lit('o', on(when['e']))
            g[ey + eh:ey + eh + T, ex + ew] = '.'
        strip = base + 8
        g[base:base + 4, fx:fx + 4] = '='
        g[base + 4:strip, fx:fx + 4] = '+'
    for k in range(N):
        g[base + 8:base + 13, k * S:k * S + 4] = lit('s', on(k))
        g[base + 8:base + 13, k * S + 4] = '+'
        g[base + 8:base + 13, k * S + 5] = '='
    return g, N, (2, 2, pitch - 2, H + 32)


FONT = {'r': '##.##. ###### ###... ##.... ##.... ##.... ##....',
        'e': '.####. ##..## ##..## ###### ##.... ##..## .####.',
        's': '.##### ##.... ##.... .####. ....## ....## #####.',
        'o': '.####. ##..## ##..## ##..## ##..## ##..## .####.'}


def ticker():
    """A dot-matrix sign. Each row is a shift register, and the board wraps, so the word runs for ever."""
    rows = [''.join(FONT[c].split()[r] + '..' for c in 'reso') for r in range(7)]
    n, q = len(rows[0]), 8
    rows = ['.' * n] + rows + ['.' * n]
    g, x, y = board(n * q, len(rows) * q)
    for j, row in enumerate(rows):
        c = 'ooossslll'[j]
        for i, ch in enumerate(row):
            X, Y = i * q, j * q
            g[Y + 1:Y + 7, X:X + 6] = lit(c, ch == '#')
            for a, b in ((0, 1), (0, 6), (5, 1), (5, 6)):
                g[Y + b, X + a] = '.'
            g[Y + 3:Y + 5, X + 6] = '='         # moves left: takes from the cell on the right
            g[Y + 3:Y + 5, X + 7] = '+'
    return g, n, (0, 0, 7 * q - 8, 9 * q)


def firefly():
    """A bug that glows: the wings beat and the light runs down its tail."""
    g, x, y = board(132, 128)
    cx = 66
    u, v = abs(x - cx), y
    signed = x - cx
    def oval(px, py, a, b, deg):
        t = math.radians(deg)
        p, q = u - px, v - py
        return ((p * math.cos(t) + q * math.sin(t)) / a) ** 2 + ((-p * math.sin(t) + q * math.cos(t)) / b) ** 2 <= 1
    fore = oval(33, 38, 28, 14, -24) & (u > 11)
    hind = oval(27, 64, 21, 11, 24) & (u > 11)
    halo = oval(33, 38, 31, 17, -24)
    g[hind & ~halo] = 's'
    g[fore] = 'S'
    thorax = (u / 10) ** 2 + ((v - 47) / 19) ** 2 <= 1
    tail = (u / 13) ** 2 + ((v - 86) / 34) ** 2 <= 1
    clear = (u / 12) ** 2 + ((v - 47) / 21) ** 2 <= 1
    g[clear | ((u / 15) ** 2 + ((v - 86) / 36) ** 2 <= 1)] = '.'
    g[tail & (v > 66)] = 'l'
    g[thorax & (v <= 62)] = 'O'
    # tail bands: thorax -> 1 -> 2 -> 3
    for k, yy in enumerate((62, 78, 94)):
        g[tail & (v > yy) & (v <= yy + 2)] = '+'
        g[tail & (v > yy + 2) & (v <= yy + 4)] = '='
        g[tail & (v > yy + 4) & (v <= yy + 16)] = lit('l', k == 2)
    g[tail & (v > 110)] = 'L'
    # thorax -> forewings -> hindwings -> thorax
    a = (v > 38) & (v < 44)
    g[a & (u > 7) & (u <= 10)] = '+'
    g[a & (u > 10) & (u <= 15)] = '='
    b = (v > 57) & (v < 61)
    g[b & (u > 6) & (u <= 9)] = '='
    g[b & (u > 9) & (u <= 16)] = '+'
    c = (u > 28) & (u <= 32)
    col = c & (v > 40) & (v < 70)
    ys = np.nonzero(col.any(axis=1))[0]
    for px in sorted({int(i) for i in np.nonzero(c.any(axis=0))[0]}):
        f = np.nonzero(g[:, px] == 'S')[0].max()
        h = np.nonzero(g[:, px] == 's')[0].min()
        mid = (f + 1 + h) // 2
        g[f + 1:mid, px] = '+'
        g[mid:h, px] = '='
    # head, eyes and feelers: the connectors' purple, wired to nothing
    head = (u / 8) ** 2 + ((v - 22) / 7) ** 2 <= 1
    g[head] = '+'
    g[((u - 6) / 3.2) ** 2 + ((v - 20) / 3.2) ** 2 <= 1] = '='
    g[(dist(arc(16, 17, 12, 12, 180, 262), u, v) <= 1.1) & ~head & (v < 14)] = '='
    return g, 3, (0, 0, 132, 128)


def stack():
    """Four tiles, one for each part of the language: three wires and a gate."""
    a, gap, m = 60, 4, 6
    g, x, y = board(2 * a + gap + 2 * m, 2 * a + gap + 2 * m)
    at = {'r': (m, m, 'O'), 'e': (m + a + gap, m, 'S'), 's': (m, m + a + gap, 'l'), 'o': (m + a + gap, m + a + gap, '^')}
    for ch, (X, Y, c) in at.items():
        p, q = x - X, y - Y
        ox = X > m; oy = Y > m                   # round the badge's outer corner
        e = np.maximum(12 - (a - p if ox else p), 0); f = np.maximum(12 - (a - q if oy else q), 0)
        tile = (p > 0) & (p < a) & (q > 0) & (q < a) & (np.hypot(e, f) <= 12)
        g[tile] = c
        size, t = 29, 9.5
        w = LET[ch][0] * size
        ink = letter(ch, x, y, X + (a - w) / 2, Y + (a - size) / 2, size, t)
        if ch == 'e':                            # a stencil bridge keeps the inside of the e joined to its tile
            ink &= ~((abs(p - a / 2) < 2.5) & (q < a / 2 - 3))
        g[ink & tile] = '.'
    c = m + a
    k = slice(m + a // 2 - 8, m + a // 2 + 8); k2 = slice(c + gap + a // 2 - 8, c + gap + a // 2 + 8)
    g[k, c:c + 2] = '+'; g[k, c + 2:c + 4] = '='           # r -> e
    g[c:c + 4, k2] = '+'                                   # e -> the gate, o
    g[k2, c:c + 4] = '='                                   # o -> s
    g[c + 2:c + 4, k] = '+'; g[c:c + 2, k] = '='           # s -> r
    return g, 3, (0, 0, g.shape[1], g.shape[0])


IDEAS = {'cube': (cube, 4, 260), 'resonator': (resonator, 2, 160), 'segments': (segments, 4, 90),
         'ticker': (ticker, 4, 110), 'firefly': (firefly, 4, 170), 'stack': (stack, 4, 320)}


def rgb(g):
    return np.array([[PAL[c] for c in r] for r in g], np.uint8)


def sim(reso, im, n):
    with tempfile.TemporaryDirectory() as d:
        im.save(d + '/i.png')
        subprocess.run([reso, '-i', d + '/i.png', '-o', d + '/o_', '-n', str(n)], check=True, capture_output=True)
        return [np.array(Image.open(f).convert('RGB')) for f in sorted(glob.glob(d + '/o_*.png'))]


def main():
    reso = sys.argv[1] if len(sys.argv) > 1 else str(HERE.parents[2] / 'target/release/reso')
    for name, (make, scale, delay) in IDEAS.items():
        g, n, box = make()
        fr = [rgb(g)] + sim(reso, Image.fromarray(rgb(g)), 4 * n)
        a = fr[2 * n:3 * n]
        assert all((x == y).all() for x, y in zip(a, fr[3 * n:4 * n])), f'{name} does not loop in {n} steps'
        same = [int((x != y).any()) for x, y in zip(a, a[1:])]
        start = [k for k in range(2 * n) if (fr[k] == fr[k + n]).all()]
        print(name, g.shape[::-1], 'loop', n, 'settled at', start[0] if start else None, 'moving steps', sum(same), '/', n - 1)
        assert sum(same) == n - 1, f'{name} stands still'
        k = max(range(n), key=lambda i: int((a[i].max(axis=2) == 255).sum()))
        best = a[k]
        if name == 'segments':                   # the brightest frame spells the word, and nothing else
            for i, want in enumerate(('eg', 'adefg', 'acdfg', 'cdeg')):
                X = i * 48 + 6
                at = dict(a=(18, 5), g=(18, 41), d=(18, 77), f=(5, 23), b=(31, 23), e=(5, 59), c=(31, 59))
                got = ''.join(sorted(q for q, (px, py) in at.items() if tuple(best[10 + py, X + px]) == PAL['O']))
                assert got == want, (i, got, want)
        im = Image.fromarray(np.dstack([best, np.where(best.max(axis=2) > 0, 255, 0).astype(np.uint8)]))
        im.save(HERE / f'{name}.png')
        ic = im.crop(box); s = max(ic.size); sq = Image.new('RGBA', (s, s)); sq.paste(ic, ((s - ic.width) // 2, (s - ic.height) // 2))
        sq.resize((s * 4, s * 4), Image.NEAREST).resize((128, 128), Image.LANCZOS).save(HERE / f'{name}_icon.png')
        subprocess.run([reso, '-i', HERE / f'{name}.png', '--gif', HERE / f'{name}.gif', '--gif-scale', str(scale),
                        '--gif-delay', str(delay), '-n', str(n - 1)], check=True)


if __name__ == '__main__':
    main()
