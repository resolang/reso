"""Wordmark ideas for Reso: the word is the circuit.

    python3 gen_wordmarks.py [reso]    # writes <idea>.png and <idea>.gif next to this script

Every wire belongs to a numbered stage and every seam passes one stage on to the next. `clean`
blackens pixels that would join the wrong stages, and `main` runs each board with the reso CLI
(default: ../../../target/release/reso) and compares every wire pixel with its stage at every step.
Needs numpy and Pillow.
"""
import glob, heapq, math, subprocess, sys, tempfile
from pathlib import Path
import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
PAL = {'o': (128, 64, 0), 'O': (255, 128, 0), 's': (0, 64, 128), 'S': (0, 128, 255), 'l': (64, 128, 0),
       'L': (128, 255, 0), '&': (0, 128, 64), '^': (0, 255, 128), '+': (64, 0, 128), '=': (128, 0, 255), '.': (0, 0, 0)}
N4 = ((1, 0), (-1, 0), (0, 1), (0, -1))
N8 = N4 + ((1, 1), (1, -1), (-1, 1), (-1, -1))


# --- letters: square-shouldered strokes in a box 1 high, y down -----------------------------
def arc(cx, cy, rx, ry, a, b, n=60, k=.62):
    f = lambda v: math.copysign(abs(v) ** k, v)
    return [(cx + rx * f(math.cos(math.radians(t))), cy + ry * f(math.sin(math.radians(t)))) for t in np.linspace(a, b, n)]


LET = {
    'r': (.62, [[(0, 0), (0, 1)], arc(.46, .46, .46, .46, 180, 300)]),
    'e': (.84, [[(0, .5), (.84, .5)] + arc(.42, .5, .42, .5, 0, -318)]),
    's': (.78, [arc(.39, .25, .39, .25, -30, -270) + arc(.39, .75, .39, .25, -90, 150)]),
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


def letters(w, h, x0, y0, size, t, gap, slant=0):
    """Masks of r, e, s, o; (x0, y0) is the outer top left corner, `size` the outer height."""
    y, x = np.mgrid[0:h, 0:w] + .5
    x = x - slant * (y0 + size - y)
    core, out = size - t, []
    for ch in 'reso':
        s = [[(x0 + t / 2 + a * core, y0 + t / 2 + b * core) for a, b in p] for p in LET[ch][1]]
        out.append(np.min([dist(p, x, y) for p in s], axis=0) <= t / 2)
        x0 += LET[ch][0] * core + t + gap
    return out, x0 - gap


class Board:
    def __init__(self, w, h):
        self.g = np.full((h, w), '.')          # pixel kinds, wires as 'w'
        self.id = np.full((h, w), -1)          # stage of a wire; stage a seam takes from
        self.col = np.full((h, w), 'o')
        self.w, self.h = w, h

    def put(self, m, kind, i, col='o'):
        self.g[m], self.id[m], self.col[m] = kind, i, col

    def clean(self, follows):
        """follows(a, b): does stage b take from stage a? Blacken pixels that link anything else."""
        g, d, c = self.g, self.id, self.col
        for _ in range(3):
            n = 0
            for y in range(self.h):
                for x in range(self.w):
                    k = g[y, x]
                    if k == '.' or d[y, x] < 0: continue
                    for dx, dy in N8 if k == 'w' else N4:
                        a, b = y + dy, x + dx
                        if not (0 <= a < self.h and 0 <= b < self.w): continue
                        q = g[a, b]
                        if q == '.' or d[a, b] < 0: continue
                        i, j = d[y, x], d[a, b]
                        if k == 'w': bad = q == 'w' and i != j and (c[y, x] == c[a, b])
                        elif q == 'w': bad = (i != j) if k == '+' else not follows(i, j)
                        else: bad = i != j
                        if bad: g[y, x] = '.'; n += 1; break
            for y in range(1, self.h - 1):       # crumbs
                for x in range(1, self.w - 1):
                    if g[y, x] == 'w' and sum(g[y + b, x + a] == 'w' and d[y + b, x + a] == d[y, x] for a, b in N8) < 2:
                        g[y, x] = '.'; n += 1
            if not n: return

    def draw(self, on, t=0):
        g = self.g.copy()
        for y, x in zip(*np.nonzero(self.g == 'w')):
            c = self.col[y, x]
            g[y, x] = c.upper() if on(self.id[y, x], t) else c
        return g


# --- the ideas: each returns (board, on(stage, step), steps per loop) -----------------------
def surge():
    """A current runs along the base line and floods up through the letters."""
    w, h, p, per = 300, 100, 10, 10
    ls, end = letters(w, h, 6, 9, 72, 17, 5, .2)
    m = np.any(ls, axis=0)
    m[80:90, :] = True
    d = np.full((h, w), 10 ** 9)                # distance along the shape, 5-7 chamfer
    q = [(0, y, 0) for y in range(80, 90)]
    for _, y, x in q: d[y, x] = 0
    while q:
        v, y, x = heapq.heappop(q)
        if v > d[y, x]: continue
        for dx, dy in N8:
            a, b = y + dy, x + dx
            if 0 <= a < h and 0 <= b < w and m[a, b]:
                n = v + (5 if 0 in (dx, dy) else 7)
                if n < d[a, b]: d[a, b] = n; heapq.heappush(q, (n, a, b))
    B = Board(w, h)
    k, r = d // (5 * p), (d % (5 * p)) / 5
    for i in range(int(k[m].max()) + 1):
        z = m & (k == i)
        B.put(z & (r < 7), 'w', i, 's'); B.put(z & (r >= 7) & (r < 8.5), '+', i); B.put(z & (r >= 8.5), '=', i)
    for l, c in zip(ls, 'olso'): B.col[l] = c
    seen = np.zeros((h, w), bool)               # one color for each connected piece of a stage
    for y, x in zip(*np.nonzero(B.g == 'w')):
        if seen[y, x]: continue
        seen[y, x] = True; st = [(y, x)]
        for yy, xx in st:
            for dx, dy in N8:
                a, b = yy + dy, xx + dx
                if 0 <= a < h and 0 <= b < w and not seen[a, b] and B.g[a, b] == 'w' and B.id[a, b] == B.id[y, x]:
                    seen[a, b] = True; st.append((a, b))
        cs = [B.col[p] for p in st]; c = max('osl', key=cs.count)
        for p in st: B.col[p] = c
    B.clean(lambda a, b: b == a + 1)
    return B, lambda i, t: (i - t) % per < 6, per


def echo():
    """The word sends out waves; a wire brings the last one back, crossing all the others."""
    n, p0, p, rw = 6, 4, 2, 5
    R = 2 * p0 + n * rw + (n - 1) * 2 * p
    H, t = 62, 16
    ls, end = letters(400, 10, 0, 0, H, t, -3)
    w, h = int(end) + 2 * R + 12, H + 2 * R + 16
    ls, end = letters(w, h, R + 6, R + 4, H, t, -3)
    m = np.any(ls, axis=0)
    y, x = np.mgrid[0:h, 0:w]
    edge = m & ~(np.roll(m, 1, 0) & np.roll(m, -1, 0) & np.roll(m, 1, 1) & np.roll(m, -1, 1))
    ey, ex = np.nonzero(edge)
    d = np.stack([np.sqrt(((row[None, :] - ex[:, None]) ** 2 + (yy - ey[:, None]) ** 2).min(axis=0)) for yy, row in enumerate(x)])
    d[m] = 0
    B = Board(w, h)
    B.put(m, 'w', 0, 'o')
    a = 0
    for i in range(1, n + 1):
        q = p0 if i == 1 else p
        B.put((d > a) & (d <= a + q), '+', i - 1); B.put((d > a + q) & (d <= a + 2 * q), '=', i - 1)
        B.put((d > a + 2 * q) & (d <= a + 2 * q + rw), 'w', i, 'slo'[(i - 1) % 3])
        a += 2 * q + rw
    B.clean(lambda a, b: b == a + 1)
    u = int(np.nonzero(ls[1].any(axis=0))[0].mean()); yb = int(np.nonzero(ls[1][:, u])[0].max())
    lane = abs(x - u) <= 1; bead = abs(x - u) <= 2; back = n + 1
    for yy in range(yb + 1, h):                 # the way back: beads where it crosses a ring
        row = (y == yy) & (abs(x - u) <= 4)
        ring = d[yy, u] > 0 and B.g[yy, u] == 'w'
        side = B.id[yy, u]
        if ring:
            B.put(row, 'w', side, B.col[yy, u]); B.put(row & bead, '+', -1)
        else:
            B.put(row, '.', -1)
            k = yy - yb
            if k <= 2: B.put(row & lane, '=', back)
            elif k <= 4: B.put(row & lane, '+', back)
            elif k <= R + 5: B.put(row & lane, 'w', back, 'l')
    y1 = yb + R
    f = (y > y1) & (y <= y1 + 5)
    B.put(f & (x - u >= 6) & (x - u <= 10), '+', n)
    B.put(f & (y > y1 + 2) & (x - u >= 2) & (x - u <= 5), '=', n)
    return B, lambda i, t: (i - t) % 4 < 3, 4


def overprint():
    """Four big letters printed over each other; each overlap hands the light to the next letter."""
    H, t = 104, 25
    ls, end = letters(500, 10, 2, 0, H, t, -17)
    w, h = int(end) + 2, H + 8
    ls, end = letters(w, h, 2, 4, H, t, -17)
    B = Board(w, h)
    y, x = np.mgrid[0:h, 0:w]
    for i, m in enumerate(ls): B.put(m, 'w', i, 'oslo'[i])
    for i in range(3):
        A, C = ls[i], ls[i + 1]
        both = A & C
        near = []
        for only in (A & ~C, C & ~A):
            oy, ox = np.nonzero(only)
            q = np.full((h, w), 1e9)
            for yy, xx in zip(*np.nonzero(both)): q[yy, xx] = ((oy - yy) ** 2 + (ox - xx) ** 2).min()
            near.append(q)
        B.put(both & (near[0] <= near[1]), '+', i); B.put(both & (near[0] > near[1]), '=', i)
    mid = abs(y - h // 2) < 9                   # o gives to r across the edge of the board
    B.put(mid & (x < 2), '=', 3)
    right = np.nonzero(ls[3][h // 2])[0].max()
    B.put(mid & (x > right - 1), '+', 3)
    B.clean(lambda a, b: b == (a + 1) % 4)
    return B, lambda i, t: (i - t) % 4 < 3, 4


def depth():
    """Letters with depth: a power line above feeds them, and each beat flies off into the back."""
    p, per, D = 10, 8, 27
    w, h = 320, 122
    ls, end = letters(w, h, 14, 16, 72, 18, 10)
    B = Board(w, h)
    y, x = np.mgrid[0:h, 0:w]
    base = [0] * 4
    tops = []
    for i, m in enumerate(ls):                  # where each letter is fed
        ys = np.nonzero(m.any(axis=1))[0].min()
        xs = np.nonzero(m[ys + 1])[0]
        c = int(xs.mean()) // p * p + 1
        if i == 0: c = 21
        tops.append((c, ys)); base[i] = c // p + 1
    who = np.full((h, w), -1); s = np.full((h, w), 99)
    for k in range(1, D + 1):
        for i, m in enumerate(ls):
            sh = np.zeros_like(m); sh[k:, k:] = m[:-k, :-k]
            z = sh & (s == 99); s[z] = k; who[z] = i
    for i in range(4):
        for k in range(3):
            q = s - 1 - 9 * k; z = (who == i) & (q >= 0)
            I = 1000 * (i + 1) + base[i] + k
            B.put(z & (q < 2), '+', I); B.put(z & (q >= 2) & (q < 4), '=', I)
            B.put(z & (q >= 4) & (q < 9), 'w', I + 1, ('slo', 'los', 'osl', 'slo')[i][k])
    for i, m in enumerate(ls):
        B.put(m, 'w', 1000 * (i + 1) + base[i], 'oslo'[i])
    B.clean(lambda a, b: b == a + 1)
    for k in range(w // p):
        r = (y >= 2) & (y < 9)
        B.put(r & (x >= k * p) & (x < k * p + 6), 'w', k, 's')
        B.put(r & (x >= k * p + 6) & (x < k * p + 8), '+', k); B.put(r & (x >= k * p + 8) & (x < k * p + 10), '=', k)
    for i, (c, ys) in enumerate(tops):
        for xx in range(c, c + 4):
            yy = 9
            while B.g[yy, xx] == '.': B.g[yy, xx] = '+' if yy < 12 else '='; yy += 1
    return B, lambda i, t: (i % 1000 - t) % per < 5, per


def counter():
    """The four letters are the four bits of a binary counter, with its gates in plain sight."""
    H, t = 72, 18
    w = 300; top = 6; yb = top + H; b = yb + 7; h = b + 26
    ls, end = letters(w, h, 6, top, H, t, 9)
    w = int(end) + 18
    ls = [m[:, :w] for m in ls]
    g = np.full((h, w), '.')
    for m, c in zip(ls, 'oslo'): g[m] = c
    c4 = [int(np.nonzero(m.any(axis=0))[0].mean()) for m in ls]
    c4[0] = 6 + t // 2 - 8                      # r stands on one leg
    def rise(x0, x1, y0, c):
        for xx in range(x0, x1 + 1):
            yy = y0
            while g[yy, xx] == '.': g[yy, xx] = c; yy -= 1
    lane = slice(b + 11, b + 19)
    right = c4[3] + 27                          # carry wire of the lowest bit, part of the clock
    for i in (3, 2, 1, 0):
        u = c4[i]
        # a gate works on the wires that touch one input, so each input spans letter and carry wire
        g[b:b + 8, u + 2:u + 9] = '^'           # letter = letter XOR carry
        rise(u + 2, u + 5, b - 1, '='); rise(u + 9, u + 12, b + 10, '+')
        left = u + 2 if i == 0 else u
        g[lane, left:right + 1] = 's'
        if i:
            rise(u - 4, u - 1, b + 18, '+')     # next carry = letter AND carry
            g[b + 9:b + 21, u - 13:u - 4] = '&'; g[lane, u - 16:u - 13] = '='
            right = u - 17
    x0 = c4[3] + 20                             # the clock: one pulse going around four wires
    y0, y1 = b - 1, b + 11
    g[y1:y1 + 8, x0:x0 + 8] = 'S'; g[lane, c4[3]:x0] = 'S'
    g[y1:y1 + 8, x0 + 12:x0 + 20] = 's'; g[y0:y0 + 8, x0 + 12:x0 + 20] = 's'; g[y0:y0 + 8, x0:x0 + 8] = 's'
    g[y1 + 2:y1 + 6, x0 + 8:x0 + 10] = '+'; g[y1 + 2:y1 + 6, x0 + 10:x0 + 12] = '='
    g[y1 - 2:y1, x0 + 14:x0 + 18] = '+'; g[y1 - 4:y1 - 2, x0 + 14:x0 + 18] = '='
    g[y0 + 2:y0 + 6, x0 + 10:x0 + 12] = '+'; g[y0 + 2:y0 + 6, x0 + 8:x0 + 10] = '='
    g[y1 - 4:y1 - 2, x0 + 2:x0 + 6] = '+'; g[y1 - 2:y1, x0 + 2:x0 + 6] = '='
    probe = [tuple(v[len(v) // 2] for v in np.nonzero(m)) for m in ls]
    return g, probe, 64


IDEAS = {'counter': (counter, 4, 90), 'surge': (surge, 4, 80), 'echo': (echo, 4, 150),
         'overprint': (overprint, 4, 200), 'depth': (depth, 4, 100)}


def rgb(g):
    return np.array([[PAL[c] for c in r] for r in g], np.uint8)


def sim(reso, a, n):
    with tempfile.TemporaryDirectory() as d:
        Image.fromarray(a).save(d + '/i.png')
        subprocess.run([reso, '-i', d + '/i.png', '-o', d + '/o_', '-n', str(n)], check=True, capture_output=True)
        fr = [np.array(Image.open(f).convert('RGB')) for f in sorted(glob.glob(d + '/o_*.png'))]
    return fr if (fr[0] == a).all() else [a] + fr


def main():
    reso = sys.argv[1] if len(sys.argv) > 1 else str(HERE.parents[2] / 'target/release/reso')
    for name, (make, scale, delay) in IDEAS.items():
        out = make()
        n = out[2]
        if name == 'counter':
            g, probe, _ = out
            fr = sim(reso, rgb(g), 3 * n)
            val = [sum((f[p].max() == 255) << (3 - i) for i, p in enumerate(probe)) for f in fr]
            seq = [v for v, q in zip(val[n:2 * n], val[n + 1:])]
            rest = [k for k in range(4) if all((seq[j + 4] - seq[j]) % 16 == 1 for j in range(k, n - 4, 4))]
            print(name, g.shape[::-1], 'counts at steps', rest, seq[:20])
            if not rest: print('DOES NOT COUNT')
            a = fr[n:2 * n]
        else:
            B, on, _ = out
            g = B.draw(on); fr = sim(reso, rgb(g), 3 * n)
            for t in range(3 * n):
                bad = (rgb(B.draw(on, t)) != fr[t]).any(axis=2)
                if bad.any():
                    ys, xs = np.nonzero(bad); print('WRONG', name, 'step', t, len(ys), 'pixels', [(int(x), int(y), int(B.id[y, x])) for y, x in list(zip(ys, xs))[::max(1, len(ys) // 6)]]); break
            else: print(name, g.shape[::-1], 'every wire right for', 3 * n, 'steps')
            a = fr[n:2 * n]
        assert (fr[2 * n] == fr[n]).all() or name != 'counter', 'does not loop'
        k = max(range(n), key=lambda i: int((a[i].max(axis=2) == 255).sum()))
        best = a[k]
        Image.fromarray(np.dstack([best, np.where(best.max(axis=2) > 0, 255, 0).astype(np.uint8)])).save(HERE / f'{name}.png')
        subprocess.run([reso, '-i', HERE / f'{name}.png', '--gif', HERE / f'{name}.gif', '--gif-scale', str(scale),
                        '--gif-delay', str(delay), '-n', str(n - 1)], check=True)


if __name__ == '__main__':
    main()
