### Reso editor and player: English, the source language.
### Translators: Reso compiles pixel art into logic circuits. "Wire",
### "input", "output", "AND" and "XOR" name the kinds of pixel (each kind
### has its own color), and a "region" is a connected group of same-kind
### pixels. Keep labels short: buttons are narrow, and on phones the side
### panel shows icons only, with these labels as tooltips.

## Tools (side panel, a grid of buttons with icons)

# Selects regions and moves the selection (like a mouse pointer tool).
tool-cursor = Cursor
# Selects a rectangle of pixels.
tool-select = Select
# Freehand drawing.
tool-pencil = Pencil
# Eyedropper: picks up the color of a clicked pixel.
tool-eyedropper = Pick
# Draws a straight line.
tool-line = Line
# Flood fill (paint bucket).
tool-fill = Fill
# Draws a rectangle. Short for "Rectangle".
tool-rect = Rect

# Tooltip on a tool in the thin side panel: the tool's name, then its
# keyboard shortcut in parentheses, e.g. "Pencil  (B)".
tool-tooltip = { $tool }  ({ $key })

# Help text, shown under the tools and on hover. The torus: the board wraps
# around at its edges, so moving off the right edge comes back on the left.
tool-cursor-help = Click a region to select it (wires select their whole group). Drag the selection to move it, wrapping around the torus; drag anywhere else to pan.
tool-select-help = Drag to select a rectangle. Move it with the Cursor; copy, cut and paste from the Edit menu.
tool-eyedropper-help = Click to pick a color. Left: primary, right: secondary.
tool-line-help = Drag a straight line.
tool-fill-help = Flood-fill the area of one exact color (doesn't wrap).
tool-rect-help = Drag a rectangle (outline, or filled with the option below).

# Checkbox under the tools when the Rect tool is chosen.
rect-filled = Filled
# Slider under the tools, for the Pencil and Line. Followed by a number of pixels.
brush = Brush
# Unit after the brush size, e.g. "3 px".
unit-px = px
# Tooltip on the brush slider; [ and ] are its keyboard shortcuts.
brush-hint = Brush size ([ and ])
