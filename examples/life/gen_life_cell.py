"""Generate a tileable Reso Game-of-Life cell.

Design
------
Every signal is a horizontal wire "track". A gate reads/writes a track via a
"tap": a vertical v2 wire crossing (column of isolated input pixels) from the
track down to a one-pixel wire stub sitting on the gate. Taps cross the tracks
below them (each track is bridged horizontally by the same crossing pixel).

Per cell (generation = 4 ticks, driven by a 4-stage ring clock c0..c3 that
every tile starts in the same phase, so all cells run in lockstep):
  layer 1: l = R_w ^ R ^ R_e            h  = maj(R_w, R, R_e)
  layer 2: pL = l_N ^ l ^ l_S           mL = maj(l_N, l, l_S)   (same for h)
  layer 3: x = mL^pH, nx = !x, y = pH^mH, npL = !pL, nmH = !mH  (NOT = XOR ONE)
  layer 4: R' = c0&pL&nmH&x | c0&npL&y&nx&R | R&(c1|c2|c3)
Sum of the 3x3 block (incl. self) = L + 2H, L = l_N+l+l_S, H = h_N+h+h_S;
new = (sum==3) | (R & sum==4).
Neighbour values cross tile borders through crossings: R to the east/west
neighbours (rows Re/Rw), l and h to the north/south neighbours (link columns).
"""
import itertools, sys
from PIL import Image

PAL = {
    'o': (128, 64, 0), 'O': (255, 128, 0),
    's': (0, 64, 128), 'S': (0, 128, 255),
    'l': (64, 128, 0), 'L': (128, 255, 0),
    '&': (0, 128, 64), '^': (0, 255, 128),
    '+': (64, 0, 128), '=': (128, 0, 255),
    '.': (0, 0, 0),
}

# --- check the boolean formula -------------------------------------------
def maj(a, b, c): return (a & b) | (b & c) | (a & c)
for bits in itertools.product([0, 1], repeat=9):
    g = [bits[0:3], bits[3:6], bits[6:9]]  # rows N, C, S ; cols W, C, E
    R = g[1][1]
    l = [r[0] ^ r[1] ^ r[2] for r in g]; h = [maj(*r) for r in g]
    pL, mL, pH, mH = l[0] ^ l[1] ^ l[2], maj(*l), h[0] ^ h[1] ^ h[2], maj(*h)
    x, y = mL ^ pH, pH ^ mH
    new = (pL & (1 - mH) & x) | ((1 - pL) & y & (1 - x) & R)
    n = sum(bits) - R
    assert new == int(n == 3 or (R and n == 2)), bits

# --- signals ---------------------------------------------------------------
TRACKS = ['lN', 'hN', 'Re', 'R', 'Rw', 'c0', 'c1', 'c2', 'c3', 'ONE',
          'l', 'h', 'pL', 'mL', 'pH', 'mH', 'x', 'nx', 'y', 'npL', 'nmH',
          'hS', 'lS']
COLOR = {s: 'o' for s in TRACKS}
COLOR.update({'R': 's', 'c0': 'l', 'c1': 'l', 'c2': 'l', 'c3': 'l', 'ONE': 'l'})
ON_AT_START = {'c1', 'ONE'}  # ring clock phase; constant-true latch

def MAJ(a, b, c): return [[a, b], [b, c], [a, c]]
GATES = [  # (kind, input regions, output)
    ('buf', [['c0']], 'c1'), ('buf', [['c1']], 'c2'), ('buf', [['c2']], 'c3'),
    ('buf', [['c3']], 'c0'), ('buf', [['ONE']], 'ONE'),
    ('^', [['Rw', 'R', 'Re']], 'l'), ('&', MAJ('Rw', 'R', 'Re'), 'h'),
    ('^', [['lN', 'l', 'lS']], 'pL'), ('&', MAJ('lN', 'l', 'lS'), 'mL'),
    ('^', [['hN', 'h', 'hS']], 'pH'), ('&', MAJ('hN', 'h', 'hS'), 'mH'),
    ('^', [['mL', 'pH']], 'x'), ('^', [['mL', 'pH', 'ONE']], 'nx'),
    ('^', [['pH', 'mH']], 'y'), ('^', [['pL', 'ONE']], 'npL'),
    ('^', [['mH', 'ONE']], 'nmH'),
    ('&', [['c0', 'pL', 'nmH', 'x'], ['c0', 'npL', 'y', 'nx', 'R'],
           ['R', 'c1'], ['R', 'c2'], ['R', 'c3']], 'R'),
]

ROW = {s: 2 * i + 1 for i, s in enumerate(TRACKS)}
T = len(TRACKS)
Y0 = 2 * T + 1           # stub row
DISP_H = 7               # display block height (rows Y0 .. Y0+DISP_H-1)
H = Y0 + DISP_H + 1

# --- place gates (x positions) ----------------------------------------------
cells = {}   # (x, y) -> char  (tile-local, before tracks are known)
taps = []    # (x, signal)
x = 5
for kind, regions, out in GATES:
    start = x
    if kind == 'buf':
        (sig,), = regions
        cells[(x, Y0)] = COLOR[sig]; taps.append((x, sig))
        cells[(x, Y0 + 1)] = '+'; cells[(x + 1, Y0 + 1)] = '+'
        x += 2
    else:
        for reg in regions:
            for i, sig in enumerate(reg):
                cells[(x, Y0)] = COLOR[sig]; taps.append((x, sig))
                cells[(x, Y0 + 1)] = '+'
                if i < len(reg) - 1:
                    cells[(x + 1, Y0 + 1)] = '+'
                x += 2
        for xx in range(start, x + 1):
            cells[(xx, Y0 + 2)] = kind
    cells[(x, Y0 + 1)] = '='
    cells[(x, Y0)] = COLOR[out]; taps.append((x, out))
    x += 2

# display block for R (the cell's visible state)
DX = x + 1
DW = 10
for xx in range(DX, DX + DW):
    for yy in range(Y0, Y0 + DISP_H):
        cells[(xx, yy)] = COLOR['R']
taps.append((DX + DW // 2, 'R'))
x = DX + DW + 2

# north/south link columns: (column, signal, direction)
links = []
for sig, d in [('l', 'down'), ('h', 'down'), ('l', 'up'), ('h', 'up')]:
    links.append((x, sig, d)); x += 2

X1 = x            # right end of ordinary tracks
X2 = X1 + 2       # R's right jog
W = X2 + 3

# --- draw -------------------------------------------------------------------
g = [['.'] * W for _ in range(H)]
def put(xx, yy, c): g[yy % H][xx % W] = c

r1, r2, r3 = ROW['R'], ROW['Rw'], ROW['Re']
assert r3 == r1 - 2 and r2 == r1 + 2
for s in TRACKS:
    y = ROW[s]
    lo, hi = 2, X1
    if s == 'R': lo, hi = 1, X2
    if s == 'Re': lo = 3
    for xx in range(lo, hi + 1):
        put(xx, y, COLOR[s])
# R jogs + east/west crossings
for yy in (r3, r3 + 1, r1): put(1, yy, COLOR['R'])
for yy in (r1, r1 + 1, r2): put(X2, yy, COLOR['R'])
put(0, r3, '+')
for xx in range(X1 + 1, W): put(xx, r3, '+')     # Re right end -> east neighbour's jog
for xx in list(range(X2 + 1, W)) + [0, 1]: put(xx, r2, '+')  # jog -> east neighbour's Rw

for (xx, yy), c in cells.items(): put(xx, yy, c)
for xx, sig in taps:
    for yy in range(ROW[sig] + 1, Y0): put(xx, yy, '+')
for xx, sig, d in links:
    src = ROW[sig]
    dst = ROW[sig + ('N' if d == 'down' else 'S')]
    if d == 'down':
        rows = list(range(src + 1, H)) + list(range(0, dst))
    else:
        rows = list(range(0, src)) + list(range(dst + 1, H))
    for yy in rows: put(xx, yy, '+')

def render(alive):
    """alive: bool -> tile with state chars upper-cased where on."""
    t = [row[:] for row in g]
    on_sigs = set(ON_AT_START) | ({'R'} if alive else set())
    # mark group regions on: tracks, stubs, jogs, display (by signal)
    for s in on_sigs:
        for xx in range(W):
            if t[ROW[s]][xx] == COLOR[s]: t[ROW[s]][xx] = COLOR[s].upper()
    for xx, sig in taps:
        if sig in on_sigs and t[Y0][xx] == COLOR[sig]: t[Y0][xx] = COLOR[sig].upper()
    if alive:
        for yy in (r3, r3 + 1, r1): t[yy][1] = 'S'
        for yy in (r1, r1 + 1, r2): t[yy][X2] = 'S'
        for xx in range(DX, DX + DW):
            for yy in range(Y0, Y0 + DISP_H): t[yy][xx] = 'S'
    return t

def to_img(rows):
    im = Image.new('RGB', (len(rows[0]), len(rows)))
    im.putdata([PAL[c] for row in rows for c in row])
    return im

def board(pattern):
    """pattern: list of strings of '#'/'.'"""
    dead, live = render(False), render(True)
    out = []
    for prow in pattern:
        for yy in range(H):
            out.append(sum(((live if c == '#' else dead)[yy] for c in prow), []))
    return out

META = dict(W=W, H=H, DX=DX, Y0=Y0)
if __name__ == '__main__':
    # usage: python3 gen_life_cell.py  -> writes life_cell_{dead,alive}.png here
    to_img(render(False)).save('life_cell_dead.png')
    to_img(render(True)).save('life_cell_alive.png')
    print(META, file=sys.stderr)
