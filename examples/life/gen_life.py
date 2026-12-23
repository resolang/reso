"""Conway's Game of Life as one 40x40 tile, repeated: every cell holds its own logic.

    python3 gen_life.py [--check] [--gif]     # writes the PNGs; needs Pillow
    python3 gen_life.py pattern.txt out.png   # your own field: '#' alive, '.' dead

Writes life_tile.png (one dead cell) and life_glider_7x13.png (7 cells wide, 13
high, one glider) next to this script. --check simulates the glider with the
reso CLI (target/release/reso) and compares every generation with Life; --gif
also writes life_glider_7x13.gif, one frame per generation.

To make a field in the editor: open life_tile.png, Tile... it, and draw a bright
lime pixel on the lamp of each cell that should live, all before the first step.

Design
------
The board is a torus and so is the field: a tile's wires leave through its edges
into the same wires of the next tile. Each side has two wires, one each way.
A cell's lamp is its state, A. A generation takes 6 steps:

    step 1   s, c     the column A(north) + A + A(south), as two bits: s + 2c
    step 2   x, k     s(west) + s + s(east) = x + 2k
             p, h     c(west) + c + c(east) = p + 2h
             So the 3x3 block, the cell included, holds x + 2(p + k) + 4h.
    step 3   r        p AND k
             o        x OR A
    step 4   e        x XOR h XOR r
             f        p XOR k XOR h XOR r
    step 5   u        o AND e AND f AND tick: alive in the next generation
             v        A AND tick
    step 6   A        A XOR u XOR v: becomes u at a tick, else stays

Life in terms of the block's sum: 3 is alive, 4 stays as it is, the rest is dead.
With q = h XOR r (the twos of p + k + 2h), 3 is x=1 p^k=1 q=0 and 4 is x=0 p^k=0
q=1: exactly the sums where x and p^k both differ from q, which e and f test.
Then o decides: 3 has x=1, and 4 has x=0, which leaves A. No NOT is needed.

The tick is a ring of six wires with one of them on (the small rectangle). Every
tile starts with the same one on, so all cells tick together.

The three carries (c, k, h) are the small T shapes: three ANDs, one for each pair
of inputs, around one output. The wires were laid out by a program that placed the
gates and searched for paths.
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
    '.': (0, 0, 0),
}

TILE = """
...................l..l.................
.................lll.olo................
................l...o.olo...............
..............ll...o.=sl.o..............
.............l......o&sl.o..............
............l.+=o+=.o+ls.o..............
............l.o...oo.ls..o..............
............l.=...+.ls....o.............
............l.+...=.l+ll=&+++l..........
............l.o...o.l+....o.ol..........
............l.=+O=+.l^...o..o.lss.......
............l.......l=...=..=.sl.ss.....
............l........l...+s.^s.=..oss...
............l...ooooo+oool.s+s.^.o.oos..
...........l...ollllllllloos+ls+ol=.+.s.
...........l..ollllllllll..os.l+sl&.s.s.
...........l.ollllllllllll.so.l+ls+s..s.
...........lo.llllllllllll.=.o.los.os.+.
...........ol.llllllllllll.^.ooosoosool.
oo........o.l.llllllllllll.+os+&=&+.sloo
.+.ooo...o..l.llllllllllllo+s.s.&.ooosl.
.lo...o.o...l.llllllllllllo.s..s+o..sol.
ool+o..o....l.llllllllllll.o+oooo..s.loo
.....o..o...l.llllllllllll..+.ll..s..+..
......o..o.s++lllllllllll...o.+.l.=..o..
.......o..osl...llllllll...o..s+sl^..o..
........o.so.loo....l..ls+lo.s.&sl+.o...
ssss.....o.soollo=^++..sl.ols+&=os+lo.ss
....s+os..o.s...l.oolls.+.olso.&os.ol+s.
......sos..o.so..l+l.slls.o.lso+sosol...
ssssss.+.s..ooso..o+&=&+sos+l+oo..oslsss
.......+..sss.+.o..o.&.so.s..s..o+lls...
.......ss....s+s.o..o+so..s.s...........
.........s....l.s.o.+.o..s..s...........
..........ss...l.s.olo..s...s...........
............s...l.s.ol.s...s............
.............s+o.l.ss+s.o+s.............
................o+ooo+oo................
.................lll.ll.................
...................l..l.................
""".split()
SIZE = len(TILE)
LAMP = (SIZE // 2, SIZE // 2)   # a pixel of the lamp
STEPS = 6                       # per generation

GLIDER = """
.#.....
..#....
###....
.......
.......
.......
.......
.......
.......
.......
.......
.......
.......
""".split()


def alive_tile():
    """The tile with its lamp, and the wire it is part of, on."""
    rows = [list(row) for row in TILE]
    todo = [LAMP]
    while todo:
        x, y = todo.pop()
        if 0 <= x < SIZE and 0 <= y < SIZE and rows[y][x] == 'l':
            rows[y][x] = 'L'
            todo += [(x + dx, y + dy) for dx in (-1, 0, 1) for dy in (-1, 0, 1)]
    return rows


def tile_image(rows):
    img = Image.new("RGB", (SIZE, SIZE))
    img.putdata([PAL[c] for row in rows for c in row])
    return img


def field(pattern):
    """The board for a pattern: a list of strings, '#' alive."""
    dead, alive = tile_image(TILE), tile_image(alive_tile())
    img = Image.new("RGB", (SIZE * len(pattern[0]), SIZE * len(pattern)))
    for y, row in enumerate(pattern):
        assert len(row) == len(pattern[0]), "all rows of a pattern must be as long"
        for x, c in enumerate(row):
            img.paste(alive if c == '#' else dead, (x * SIZE, y * SIZE))
    return img


def life(pattern):
    """The next generation, on a torus."""
    h, w = len(pattern), len(pattern[0])
    def cell(x, y):
        n = sum(pattern[(y + dy) % h][(x + dx) % w] == '#' for dx in (-1, 0, 1) for dy in (-1, 0, 1))
        return '#' if n == 3 or (n == 4 and pattern[y][x] == '#') else '.'
    return ["".join(cell(x, y) for x in range(w)) for y in range(h)]


def read(img):
    """The pattern a board shows."""
    return ["".join('#' if img.getpixel((x + LAMP[0], y + LAMP[1])) == PAL['L'] else '.'
                    for x in range(0, img.width, SIZE)) for y in range(0, img.height, SIZE)]


def check(png, pattern, generations, gif=None):
    """Simulate with the reso CLI; the field must follow Life and end as it began."""
    reso = Path(__file__).parent.parent.parent / "target/release/reso"
    frames, now = [], pattern
    with tempfile.TemporaryDirectory() as tmp:
        subprocess.run([reso, "-i", png, "-o", f"{tmp}/f_", "-n", str(STEPS * generations)],
                       check=True, stdout=subprocess.DEVNULL)
        files = sorted(Path(tmp).glob("f_*.png"))
        assert len(files) == STEPS * generations
        for t, f in enumerate(files, 1):
            if t % STEPS == 0:
                now = life(now)
            img = Image.open(f).convert("RGB")
            if read(img) != now:
                sys.exit(f"step {t}: the field shows\n" + "\n".join(read(img)) + "\nnot\n" + "\n".join(now))
            if t % STEPS == 0:
                frames.append(img)
    if now != pattern:
        sys.exit("the field did not come back to its first generation")
    print(f"ok: {generations} generations, and back to the first")
    if gif:
        colors = Image.new("P", (1, 1))
        colors.putpalette([v for c in PAL.values() for v in c])
        frames = [f.quantize(palette=colors, dither=Image.Dither.NONE) for f in frames[-1:] + frames[:-1]]
        frames[0].save(gif, save_all=True, append_images=frames[1:], duration=100, loop=0)
        print(f"wrote {gif}")


if __name__ == "__main__":
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    if args:
        source, out = args
        field(Path(source).read_text().split()).save(out)
        sys.exit()
    here = Path(__file__).parent
    tile_image(TILE).save(here / "life_tile.png")
    png = here / "life_glider_7x13.png"
    field(GLIDER).save(png)
    print(f"wrote life_tile.png ({SIZE}x{SIZE}) and {png.name}")
    if "--check" in sys.argv or "--gif" in sys.argv:
        # A glider moves one cell down and right in 4 generations. 7 and 13 have no
        # common factor, so it is back where it began after 7 * 13 such moves.
        check(png, GLIDER, 4 * 7 * 13, here / "life_glider_7x13.gif" if "--gif" in sys.argv else None)
