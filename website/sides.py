"""Make the side backgrounds, sides-light.svg and sides-dark.svg.

Three buses of parallel traces at 45 degrees, layered back to front: each trace
has an outline in the page color, so traces in front pass over those behind.
The tile repeats every PERIOD pixels down. Run: python3 website/sides.py
"""
from pathlib import Path

WIDTH, PERIOD = 220, 480

# Back to front: start x, line spacing, stroke width, number of lines, color key,
# and the zigzag as (length, +1 down-right / -1 down-left); each sums to PERIOD.
LAYERS = [
    (34, 8, 2, 5, "back", [(120, 1), (120, -1)] * 2),
    (58, 10, 3, 4, "mid", [(40, -1)] + [(80, 1), (80, -1)] * 2 + [(80, 1), (40, -1)]),
    (104, 12, 4, 3, "front", [(60, 1), (60, -1)] * 4),
]

THEMES = {
    "light": {"page": "#ebeff3", "back": "#c3d4e6", "mid": "#efc8a2", "front": "#9cc0e8"},
    "dark": {"page": "#23272e", "back": "#2a3a4d", "mid": "#4d3b29", "front": "#1f4b78"},
}


def path(x0, moves):
    """Points of a zigzag from y = -PERIOD to 2 * PERIOD, so it runs past both edges."""
    x, y = x0, -PERIOD
    points = [(x, y)]
    for _ in range(3):
        for n, d in moves:
            x, y = x + n * d, y + n
            points.append((x, y))
    return points


def svg(colors):
    out = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{PERIOD}" viewBox="0 0 {WIDTH} {PERIOD}">',
        "  <!-- Made by website/sides.py. Traces at 45 degrees, layered; tiles vertically. -->",
        f'  <rect width="{WIDTH}" height="{PERIOD}" fill="none"/>',
    ]
    for x0, gap, width, lines, key, moves in LAYERS:
        out.append(f'  <g fill="none" stroke-linejoin="miter" stroke-miterlimit="4">')
        for i in range(lines):
            pts = " ".join(f"{x},{y}" for x, y in path(x0 + i * gap, moves))
            out.append(f'    <polyline stroke="{colors["page"]}" stroke-width="{width + 4}" points="{pts}"/>')
            out.append(f'    <polyline stroke="{colors[key]}" stroke-width="{width}" points="{pts}"/>')
        out.append("  </g>")
    # Diamond pads off the front bus's outer trace, at its right-pointing turns
    x0, gap, width, lines, key, moves = LAYERS[-1]
    outer = path(x0 + (lines - 1) * gap, moves)
    for (x, y), (nx, _) in zip(outer[1:], outer[2:]):
        if 0 < y < PERIOD and nx < x and y % 240 == 60:
            ex, ey = x + 20, y + 20
            for color, grow in ((colors["page"], 3), (colors[key], 0)):
                out.append(f'  <line stroke="{color}" stroke-width="{width + grow + grow}" x1="{x}" y1="{y}" x2="{ex}" y2="{ey}"/>')
                h = 7 + grow
                out.append(f'  <rect fill="{color}" x="{ex - h}" y="{ey - h}" width="{2 * h}" height="{2 * h}" transform="rotate(45 {ex} {ey})"/>')
    out.append("</svg>")
    return "\n".join(out) + "\n"


here = Path(__file__).parent
for name, colors in THEMES.items():
    (here / f"sides-{name}.svg").write_text(svg(colors))
