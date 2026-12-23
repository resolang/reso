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
# Freehand erasing: draws transparent pixels (right button: a background color).
tool-eraser = Eraser
# Eyedropper: picks up the color of a clicked pixel.
tool-eyedropper = Pick
# Draws a straight line.
tool-line = Line
# Flood fill (paint bucket).
tool-fill = Fill
# Draws a rectangle or an ellipse; its button is labeled with the shape
# chosen (tool-rect or tool-circle).
tool-shape = Shape
# The Shape tool's two shapes: its button label and its options. Short for "Rectangle".
tool-rect = Rect
# Draws a circle or an ellipse.
tool-circle = Circle

# Tooltip on a tool in the thin side panel: the tool's name, then its
# keyboard shortcut in parentheses, e.g. "Pencil  (B)".
tool-tooltip = { $tool }  ({ $key })

# Help text, shown under the tools and on hover. The torus: the board wraps
# around at its edges, so moving off the right edge comes back on the left.
tool-cursor-help = Cursor: Drag to pan, click to select. 
tool-select-help = Rectangle selection. Move with the Cursor.
tool-pencil-help = Pencil: Draw resels
tool-eyedropper-help = Color picker
tool-line-help = Line tool, draws straight
tool-fill-help = Bucket / flood fill contiguous areas.
tool-eraser-help = Erase to transparent. Right-click: background color.
tool-shape-help = Rectangle or ellipse draw. Shift: 1:1. Cmd/Ctrl: From center.

# Checkbox under the tools when the Shape tool is chosen.
rect-filled = Filled
# Hover text on the Shape tool's two shape buttons (under the tools).
shape-hint = Shift+click on the Shape tool, or press R again, to switch.
# Color button under the tools when the Eraser is chosen: what the right
# mouse button erases to. Black is the Empty pixel.
eraser-background = Right-click erases to this color
eraser-black = Black
eraser-transparent = Transparent
# Fill's two modes, in the tool options. Pixels: touching pixels of one color.
# Region: a whole region as the simulation sees it.
fill-pixels = Pixels
fill-pixels-hint = Fill touching pixels of the same color (Shift+click: by region)
fill-region = Region
fill-region-hint = Fill the whole region as the simulation sees it: wires join diagonally, and on and off wires of one color are one region. A wire color keeps each pixel on or off. (Shift+click: by pixels)
# The turn bar: a small bar of buttons over the board while pasting (at the
# top), or above a selected rectangle. They turn what is in hand: the paste,
# else the selection. Each tooltip ends with its keyboard shortcut.
flip-horizontal-hint = Flip left to right
flip-vertical-hint = Flip top to bottom
rotate-cw-hint = Rotate clockwise
rotate-ccw-hint = Rotate counterclockwise
turn-bar-place = Place
turn-bar-place-hint = Place the paste where it shows (Enter)
turn-bar-cancel = Cancel
turn-bar-cancel-hint = Stop pasting (Esc)
# Slider under the tools, for the Pencil, Eraser and Line. Followed by a number of pixels.
brush = Brush
# Unit after the brush size, e.g. "3 px".
unit-px = px
# Tooltip on the brush slider; [ and ] are its keyboard shortcuts.
brush-hint = Brush size ([ and ]). The slider goes to 24; type in up to 60.
# The brush shape button beside the brush size: its name, and its tooltip.
brush-square = Square brush
brush-round = Round brush
brush-shape-hint = Brush shape: square or round (click to switch)

## Menu bar

menu-file = File
menu-edit = Edit
menu-board = Board
menu-view = View
menu-help = Help

# File menu. "…" means the item opens a dialog.
file-new = New…
file-open-png = Open PNG…
file-open-url = Open URL…
file-save-png = Save PNG
file-share-link = Copy share link
file-share-link-hint = A link with the board inside it, only for small boards
file-share-link-web-only = Only in the browser version
file-export-gif = Export GIF…
# Submenu listing the bundled example circuits (their names stay as they are).
file-examples = Examples
# Submenu of File: the last few boards you moved away from (by opening or
# making another), newest first. Each entry: the board's name, then when.
file-recent = Recent
file-recent-none = No recent boards
file-recent-entry = { $name } ({ $ago })
recent-just-now = just now
recent-minutes-ago = { $n ->
        [one] 1 minute ago
       *[other] { $n } minutes ago
    }
recent-hours-ago = { $n ->
        [one] 1 hour ago
       *[other] { $n } hours ago
    }
recent-days-ago = { $n ->
        [one] 1 day ago
       *[other] { $n } days ago
    }
# File type in the open-file dialog.
file-filter-png = PNG image
# File type in the components panel's Import dialog.
file-filter-components = Reso components (zip or PNG)
# Name of a board that was never saved; also the default file name.
file-untitled = untitled
# Name of a board opened from a share link.
file-shared = shared

# Edit menu, and the undo/redo buttons.
edit-undo = Undo
edit-redo = Redo
edit-copy = Copy
edit-cut = Cut
edit-paste = Paste
edit-delete = Delete
edit-select-all = Select all
# Edit menu: select every pixel not selected now (or all, with nothing selected).
edit-invert-selection = Invert selection
edit-invert-selection-hint = Select every pixel that is not selected now. Delete clears them, Shift+arrows move them; Copy and Cut need a rectangle.
# Tooltip on the undo and redo buttons, with the shortcut, e.g. "Undo (Cmd+Z)".
edit-undo-hint = Undo ({ $key })
edit-redo-hint = Redo ({ $key })

# Board menu.
board-resize = Resize…
board-tile = Tile…
board-flip-horizontal = Flip horizontally
board-flip-vertical = Flip vertically
board-rotate-cw = Rotate clockwise
board-rotate-ccw = Rotate counterclockwise
board-turn-hint = Turns the selection, or the whole board if nothing is selected (Shift+R, Shift+F; with Alt, the other way)
board-tile-hint = Repeat the board in a grid, e.g. to grow one cell into a field of them
# Board menu: a submenu that swaps two wire colors over the whole board.
board-swap-wires = Swap wire colors
# An item in it: two wire color names, e.g. "Orange and Sapphire".
board-swap-pair = { $a } and { $b }
board-swap-wires-hint = Every wire of one color takes the other, on the whole board. On wires stay on.

# View menu.
# View menu: zoom the board one level in or out (the shortcut shows beside them).
view-zoom-in = Zoom in
view-zoom-out = Zoom out
view-fit = Fit to window
view-actual-pixels = Actual pixels ×1
view-grid = Pixel grid
view-wrap = Show wrap-around (torus)
# Checkbox: draws + & ^ = on input, AND, XOR and output pixels when zoomed in.
view-glyphs = Node symbols (+ & ^ =)
view-glyphs-hint = When zoomed in, mark input, AND, XOR and output pixels with their symbols
# View menu: each palette key shows, faintly, the character for its class in
# Reso's text boards (o O s S l L & ^ + = .); this makes them easy to read.
view-bold-ascii = Bold ASCII on palette
view-bold-ascii-hint = Show each color's ASCII character (o O s S l L & ^ + = .) clearly, not faintly
view-thin-panel = Thin side panel (icons only)
# Submenu of View: which parts of the status bar (bottom of the window) show.
view-status-bar = Status bar
view-status-board = Board name and size
view-status-stats = Wire stats
view-status-watches = Watched wires
view-status-pixel = Pixel under the mouse
view-status-message = Messages
view-status-zoom = Zoom
view-status-steps = Step count
# View menu: a small copy of the board in the canvas corner, shown when the
# board is bigger than the window.
view-minimap = Minimap
view-minimap-hint = When the board is bigger than the window, show all of it in a corner
minimap-hint = The whole board; the outline is the part in view. Click or drag to move there.
# Only on touch screens.
view-finger-taps = Two-finger tap: undo, three: redo
# View menu: a submenu holding the three choices below.
view-theme = Theme
view-theme-system = Follow system
view-theme-light = Light
view-theme-dark = Dark
# The family of colors, below Follow system / Light / Dark in View > Theme.
# Aqua: glossy, with blue highlights. Chrome: the highlights are white metal.
# OLED: a black screen with red lines and text. Names; keep them short.
view-look-aqua = Aqua
view-look-aqua-hint = Glossy, with blue highlights
view-look-chrome = Chrome
view-look-chrome-hint = Glossy, with white metal highlights
view-look-oled = OLED
view-look-oled-hint = Black, with red lines and text. The same in light and dark mode.

## Run bar (top of the window; the player uses Play, Pause, Step, Reset, Speed too)

run-play = Play
run-pause = Pause
run-back = Back
run-back-hint = Step back (,)
# Second line of Back's tooltip, when Back is unavailable: why.
run-back-too-big = The board is too large to keep earlier steps.
run-back-stale = Edits are waiting to be compiled.
run-back-none = No earlier step since the last edit or reset.
# A field (a number of steps) and a button beside Step: run that many steps, then pause.
run-n = Run
run-n-hint = Run this many steps at once, then pause
run-step = Step
run-reset = Reset
run-reset-hint = Back to the image as it was when the run started
run-speed = Speed
# Tooltip on the speed field (and the player's speed slider).
run-speed-hint = Steps per second; target rate for the simulator to run.
# In the speed field's right-click menu, e.g. "60 steps/s".
run-rate-preset = { $rate } steps/s
# Unit in the speed field, and after the measured speed, e.g. "12 steps/s".
unit-steps-per-s = steps/s
# Shorter unit, after the player's speed slider, e.g. "16/s".
unit-per-s = /s
unit-steps = steps
# A toggle button: on (highlighted) or off.
run-live = Live compile
run-live-hint = Recompile after every edit. When off, edits wait for Compile once or Reset.
# An icon button (a "1" in a circular arrow) beside Live compile; this is its tooltip.
run-compile = Compile once
run-compile-hint = Recompile the circuit from the image
# Last line of the speed field's tooltip: the rate the simulation really
# runs at (it can fall short of the set speed on big boards), e.g. "Running at 12 steps/s".
run-measured = Running at { $rate } steps/s
run-measured-paused = Paused
# The number of simulation steps run so far, e.g. "step 12".
run-step-count = step { $steps }

## Side panel

# Headings in the help window's list of shortcuts.
heading-tools = Tools
heading-colors = Colors
panel-collapse = Thin side panel
panel-collapse-hint = Collapse to icons only
panel-expand = Full side panel
panel-expand-hint = Expand the side panel

## Components panel (right side of the window): ready-made circuits to place
## on the board. "Component" is a circuit part, like a gate or an adder.

# The tab on the panel's edge that hides or shows it, and its tooltip.
comp-show = Show components
comp-show-hint = Show the components panel
comp-hide = Hide components
comp-hide-hint = Hide the components panel
# Placeholder text in the search box at the top.
comp-search = Search components
# Before three color chips: what orange, sapphire and lime wires in a component
# become when it is placed. Then a menu button to swap them.
comp-wires = Wires
comp-wire-becomes = { $from } wires are placed as { $to }
comp-swap = Swap…
comp-swap-hint = Swap the wire colors of components you place, as Board > Swap wire colors does for the board
# Under the wire colors, once they are swapped or a placed component was
# turned: back to the components as they come.
comp-reset = Original colors and turn
comp-reset-hint = Place components as they come: not turned, wire colors not swapped
# Headings: the components that come with the editor, and the user's own.
comp-builtin = Built in
comp-custom = Yours
comp-custom-none = Select part of the board, then click Add selection to keep it here.
comp-no-match = No match
# Under a component's name: its size in pixels.
comp-size = { $w }×{ $h }
# Last line of the tooltip on every component.
comp-place-hint = Click, then click the board to place it; or drag it onto the board.
# Right-click menu on one of the user's components.
comp-rename = Rename…
comp-delete = Delete
# Buttons at the bottom of the panel.
comp-add = Add selection…
comp-add-hint = Keep the selected rectangle as a component (select one with the Select tool first)
# The name a new component starts with; $n counts the user's components.
comp-default-name = Component { $n }
comp-import = Import…
comp-import-hint = Add components from a .zip of PNGs, or from one PNG. Dropping a .zip on the window works too.
comp-export = Export…
comp-export-hint = Save your components as a .zip of PNGs, one per component

# The built-in components: names, and tooltips. Pins are the wires through
# the white box's edge; steps are simulation steps.
comp-not = NOT
comp-not-hint = Output on while the input is off. One step.
comp-and = AND
comp-and-hint = Output on while both inputs are. One step.
comp-or = OR
comp-or-hint = Output on while either input is. One step.
comp-xor = XOR
comp-xor-hint = Output on while exactly one input is. One step.
comp-nand = NAND
comp-nand-hint = Output off only while both inputs are on. One step.
comp-half-adder = Half adder
comp-half-adder-hint = Adds two bits (left): sum top right, carry bottom right. One step.
comp-full-adder = Full adder
comp-full-adder-hint = Adds a, b and carry in (left, top to bottom): carry out middle right, sum bottom right. Two steps.
comp-latch = Latch
comp-latch-hint = Set (top left) turns the output on; reset (bottom left) turns it off; set wins. Set takes one step, reset two.
comp-oscillator-2 = Oscillator, 2 steps
comp-oscillator-2-hint = On one step, off the next.
comp-oscillator-4 = Oscillator, 4 steps
comp-oscillator-4-hint = On for two steps, off for two.
comp-pulse-4 = Pulse every 4 steps
comp-pulse-4-hint = On for one step in four.
comp-seven-segment = Seven-segment display
comp-seven-segment-hint = Each pin lights one segment. Pins top to bottom: b a f g e d c (a is the top segment, then clockwise; g is the middle).
comp-hex-decoder = Hex decoder
comp-hex-decoder-hint = Four bits in (pins on top, the lowest bit on the left) light the segments of their hex digit, 0-9 and A b C d E F. Its pins on the right meet the display's: place it touching the display's left side, tops level. Three steps.
# Parts for a CPU. "Pulse" is a signal that is on for one step. Bits are counted
# from 0, the lowest.
comp-register-1 = Register, 1 bit
comp-register-1-hint = Remembers a bit: a one-step pulse on write (top) stores the input (left), and the output (right) shows it. Keep the input steady for a step after the pulse. Two steps.
comp-register-4 = Register, 4 bits
comp-register-4-hint = Remembers a 4-bit number, such as an address: a one-step pulse on write (top) stores the inputs (left), and the outputs (right) show it. Bit 0 at the top. Keep the inputs steady for a step after the pulse. Two steps.
comp-register-8 = Register, 8 bits
comp-register-8-hint = Remembers a byte: a one-step pulse on write (top) stores the inputs (left), and the outputs (right) show it. Bit 0 at the top. Keep the inputs steady for a step after the pulse. Two steps.
comp-gate-4 = Bus gate, 4 bits
comp-gate-4-hint = Lets a 4-bit number through (left to right) while enable (top) is on; all off otherwise. Several can share one set of wires, one enabled at a time. One step.
comp-gate-8 = Bus gate, 8 bits
comp-gate-8-hint = Lets a byte through (left to right) while enable (top) is on; all off otherwise. Several can share one set of wires, one enabled at a time. One step.
comp-selector-4 = Selector, 4 bits
comp-selector-4-hint = Output (right) shows a (left, bit 0 at the top), or b (top, bit 0 at the right) while select (left, above a) is on. A register turned clockwise fits on top for b. Two steps.
comp-selector-8 = Selector, 8 bits
comp-selector-8-hint = Output (right) shows a (left, bit 0 at the top), or b (top, bit 0 at the right) while select (left, above a) is on. A register turned clockwise fits on top for b. Two steps.
comp-bus-crossing-8 = Bus crossing, 8 bits
comp-bus-crossing-8-hint = Two bytes cross without mixing: one left to right, one top to bottom (bit 0 at the right). Only wires, so no delay.
comp-add-sub-8 = Add / subtract, 8 bits
comp-add-sub-8-hint = a (left, bit 0 at the top) plus b (top, bit 0 at the right), or minus b while subtract (left, above a) is on. Result on the right, carry out below it (when subtracting, on if there was no borrow). A register turned clockwise fits on top for b. Up to 11 steps.
comp-ram-16 = RAM, 16 bytes
comp-ram-16-hint = Left, top to bottom: 4 address bits (bit 0 first), write, 8 data bits. Right: the byte at the address, always. Set the address, wait 3 steps, then pulse write for one step to store the data. Keep address and data steady for 3 steps after.
comp-counter-4 = Program counter, 4 bits
comp-counter-4-hint = Counts 0 to 15: each one-step pulse on write (top right) adds 1. While jump (top left) is on, the pulse takes the number on the left instead. Count on the right, bit 0 at the top. Leave at least 10 steps between pulses.
comp-counter-8 = Program counter, 8 bits
comp-counter-8-hint = Counts 0 to 255: each one-step pulse on write (top right) adds 1. While jump (top left) is on, the pulse takes the number on the left instead. Count on the right, bit 0 at the top. Leave at least 14 steps between pulses.
comp-decoder-16 = Decoder, 4 to 16
comp-decoder-16-hint = Four bits in (left, bit 0 at the top) turn on one of 16 outputs (bottom, 0 at the left). For telling instructions apart. Two steps.
comp-zero-8 = Zero test, 8 bits
comp-zero-8-hint = Output (right) on while all eight inputs (left) are off. For jumps that depend on a result. Two steps.
comp-clock-32 = Clock, 32 steps
comp-clock-32-hint = A one-step pulse every 32 steps: slow enough for the adder, RAM and program counter to settle in between.
comp-stop-clock-32 = Clock with stop, 32 steps
comp-stop-clock-32-hint = Every 32 steps, a one-step pulse on write (upper right), and 8 steps later one on next (lower right). Neither comes while stop (left) is on. Use write to store results, and next to move on, so that addresses and data stay steady after each write.
comp-sequencer-4 = Sequencer, 4 phases
comp-sequencer-4-hint = One output (right) is on at a time, the top one first. Each one-step pulse (top) moves on to the one below, and from the last back to the first. For doing an instruction's steps in order. Two steps.
comp-sequencer-5 = Sequencer, 5 phases
comp-sequencer-5-hint = As the one with 4 phases, with one more: the five phases of an instruction in Ben Eater's computer. Two steps.
comp-logic-8 = Logic unit, 8 bits
comp-logic-8-hint = a (left, bit 0 at the top) AND, OR or XOR b (top, bit 0 at the right), bit by bit. Three controls (left, above a), top to bottom: and, or, xor; turn on one. All off gives 0, so the output can share a bus without a gate. A register turned clockwise fits on top for b. Two steps.
comp-shifter-8 = Shifter, 8 bits
comp-shifter-8-hint = Moves each bit of a byte (left, bit 0 at the top) to the next place: up (top right) doubles the number, down (top left) halves it. All off while neither is on, so it can share a bus without a gate. Carry in (left, above bit 0) fills the free place; carry out (right, above bit 0) is the bit that falls off. One step.
comp-instruction-register = Instruction register
comp-instruction-register-hint = Remembers an instruction: a one-step pulse on write (top left) stores the byte on the left, bit 0 at the top. On the right, the high 4 bits (the operation, lower pins) always show; the low 4 (an address or a small number, upper pins) only while enable (top right) is on. Keep the inputs steady for a step after the pulse. Three steps.
comp-flags = Flags: zero and carry
comp-flags-hint = For conditional jumps: a one-step pulse on write (top) remembers whether the byte on the left is zero (upper output) and the carry under it (lower output). Fits against the right side of Add / subtract, bit 0 to bit 0. Keep the inputs steady from a step before the pulse to a step after. Two steps.
# Ben Eater's 8-bit breadboard computer is a well-known series of videos. The two-
# and three-letter words are its instructions and control lines: leave them as they are.
comp-control-unit = Control unit (Ben Eater's computer)
comp-control-unit-hint = Turns on the control lines of each phase of each instruction. Top, left to right: phases 0 to 4; LDA, ADD, SUB, STA, LDI, JMP, JC, JZ, OUT, HLT; carry, zero. Left: the clock's write. Bottom, left to right: CO, RO, IO, AO, EO, SU, J, HLT, which stay on for the phase; then MI, II, AI, BI, OI, RI, FI and the counter's write, which are pulses. Two steps.
comp-byte-display-large = Byte display, large
comp-byte-display-large-hint = As the byte display, with digits four times as high, and a dot after them. A one-step pulse on write (top) takes the byte on the left, bit 0 at the top. The dot is on while its pin (left, at the bottom) is. Five steps.
comp-rom-digits = ROM: pictures of digits
comp-rom-digits-hint = Memory that is only read: here the pictures of the hex digits 0 to F from CHIP-8, five rows each, in the high 4 bits. Left: 7 address bits, bit 0 at the top. Right: the byte at the address, always. 16 bytes in a row, as in a hex dump. Each 1 is a small L of input pixels and an output pixel beside a bit's line: draw or erase those to change it. Five steps.
comp-timer-8 = Timer, 8 bits
comp-timer-8-hint = Counts down to 0 and stays there. A one-step pulse on load (top right) takes the number on the left, bit 0 at the top; each one on tick (top left) takes 1 off. Right: the count, and under it an output that is on until the count is 0. Set the number a step before the load pulse. Up to 11 steps after a tick, 3 after a load.
comp-random-8 = Random numbers, 8 bits
comp-random-8-hint = A new byte (right, bit 0 at the top) at every step, with no inputs. Take one with a register, at least 17 steps after the last. The numbers repeat after 131071 steps.
comp-screen-8 = Screen, 8 × 8
comp-screen-8-hint = Draws one row at a time, by flipping pixels. Left: the row's number, bit 0 at the top. Top, left to right: draw, 8 data pins (column 0 first), clear. A one-step pulse on draw flips each pixel of the row whose data is on. Hit (right) pulses 3 steps later if that turned one off. A pulse on clear turns all off. Set the row 2 steps before draw, and keep it and the data for a step after.
comp-screen-64 = Screen, 64 × 32
comp-screen-64-hint = As the screen of 8 × 8, with the size of CHIP-8's: 5 bits for the row's number, and 64 data pins.
comp-byte-display = Byte display
comp-byte-display-hint = Shows a byte as two hex digits, 00 to FF: a one-step pulse on write (top) stores the inputs (left, bit 0 at the top), and the digits show it until the next pulse. Keep the inputs steady for a step after the pulse. Five steps.

# Tooltip on the curved arrow between the two current colors (primary and secondary).
color-swap-hint = Swap (X)
# Tooltips on the two current colors (primary: left mouse button, secondary: right); $color is a color name.
color-primary-swap =
    Primary: { $color }
    Click to swap (X)
color-secondary-swap =
    Secondary: { $color }
    Click to swap (X)
# Tooltip on a palette button: the color's name and its number key, then this line.
palette-hint = Left click: primary, right click: secondary
# Palette buttons for the wire colors, off (dark) and on (bright).
palette-off = off
palette-on = on
palette-and = AND
palette-xor = XOR
palette-input = Input
palette-output = Output
palette-empty = Empty
# Any color that is not on the palette (decoration, ignored by the circuit).
# Shown in the tooltip of the palette's circle, before the color's name.
palette-other = other
# Label before a row of small swatches under the palette: colors off the
# palette (decoration) drawn with or picked up lately. Short.
palette-recent = Recent

# The wire colors. In the side panel they are shown capitalized.
color-orange = orange
color-sapphire = sapphire
color-lime = lime

# Names of pixel kinds, in tooltips and the status bar. $color is a wire color.
pixel-wire-off = { $color } wire (off)
pixel-wire-on = { $color } wire (on)
pixel-and = AND
pixel-xor = XOR
pixel-input = input
pixel-output = output
pixel-empty = empty
# A fully transparent pixel, which counts as empty.
pixel-transparent = transparent (empty)
# A pixel of a color off the palette, e.g. "#a0b0c0 decoration".
pixel-decoration = { $hex } decoration
# A palette pixel: its color code and its kind, e.g. "#ff8000 orange wire (on)".
pixel-named = { $hex } { $kind }

# The clicked region, under Selection. $class is one of the sel-* names below.
sel-and = AND node
sel-xor = XOR node
sel-input = input node
# An input pixel group that touches no logic or output: wires cross through it.
sel-crossing = input (wire crossing)
sel-output = output node
sel-wire = { $color } wire
sel-region = { $class }, region { $region }, { $pixels } px
# For wires, which are selected with the whole group they belong to.
sel-wire-region = { $class }, region { $region }, { $pixels } px, group { $group } ({ $regions ->
        [one] 1 wire region
       *[other] { $regions } wire regions
    }), { $on ->
        [on] on
       *[off] off
    }
sel-adjacent = { $count ->
        [one] 1 adjacent region
       *[other] { $count } adjacent regions
    }
sel-watch = Watch: Pauses on changes
sel-watch-hint = While running: Pause as soon as this wire group turns on or off
sel-recolor = Recolor group:
sel-stale = Circuit is stale: compile to update.
# A rectangle selected with the Select tool.
sel-rect = Rectangle { $w }x{ $h } at ({ $x }, { $y })
sel-none = Nothing selected: Click a region with the Cursor (V) to inspect it.

## Status bar (bottom of the window)

# The board's name and size.
status-file = { $name } { $w }x{ $h }
# Counts of the board's parts, each in its own small badge.
status-wires = wires { $count }
# Wires that are on; the badge has a green light, lit when any are.
status-on = { $count } on
status-groups = { $count } groups
status-inputs = inputs { $count }
status-logic = logic { $count }
status-outputs = outputs { $count }
status-not-compiled = (not compiled)
# After the board's name, while the last autosave did not fit in the browser's storage.
status-not-autosaved = (not autosaved)
status-not-autosaved-hint = Browser storage is full, so changes will be lost when this page closes. Save a PNG to keep them.
# Number of wire groups being watched (see sel-watch).
status-watching = watching { $count }
status-clear = Clear
status-clear-hint = Stop watching all wires
# The pixel under the mouse, e.g. "(3, 4) #ff8000 orange wire (on)".
status-hover = ({ $x }, { $y }) { $pixel }
# Status bar: the zoom level, as screen pixels per board pixel ("8×"), with
# buttons either side. The hint is the level's tooltip.
status-zoom = { $zoom }×
status-zoom-hint = Zoom: click for fit, 1×, 8×
status-zoom-in = Zoom in ({ $key })
status-zoom-out = Zoom out ({ $key })

## Messages in the status bar. $error is an error message, often in English.

msg-share-web-only = Share links work in the browser version
msg-share-copied = Copied a link to this board
msg-share-too-big = This board is too big for a link. Save and share a PNG instead
msg-share-failed = Could not make a link: { $error }
msg-opening = Opening { $name }…
msg-restored = Restored autosaved { $name }
msg-opened-example = Opened example { $name }
msg-example-failed = Could not open example { $name }: { $error }
msg-opened = Opened { $name }
# After Edit > Invert selection.
msg-inverted = Selected { $pixels ->
        [one] 1 pixel
       *[other] { $pixels } pixels
    }
msg-invert-too-big = This board is too large to invert the selection.
# Hover text on the status bar's message, and the heading of the list a
# click on it opens: the messages shown before it, newest first.
status-history-hint = Click for earlier messages
status-history = Earlier messages
# Status bar after Board > Swap wire colors; $a and $b are wire colors.
msg-swapped-wires = Swapped { $a } and { $b } wires
msg-no-wires-to-swap = No { $a } or { $b } wires to swap
# After Fill in Region mode.
msg-filled-region = Filled a region of { $pixels ->
        [one] 1 pixel
       *[other] { $pixels } pixels
    }
# After [ or ] changes the brush size.
msg-brush-size = Brush: { $size } px
# After Alt+click picks a color; $color is its name.
msg-picked = Picked { $color }
msg-open-failed = Could not open { $name }: { $error }
msg-read-failed = Could not read { $name }: { $error }
msg-watch-tripped = Paused at step { $steps }: a watched wire turned { $on ->
        [on] on
       *[off] off
    }
msg-back-to = Back to step { $steps }
msg-reset = Reset to the start of the run
# Shown once, when an autosave stops fitting in the browser's storage.
msg-autosave-failed = Autosave failed: browser storage is full. Save a PNG to keep your changes
msg-copied = Copied { $w }x{ $h }
msg-paste = Click to place. Esc or right-click to cancel.
# Status bar, just after a paste or component is placed: it still floats, selected.
msg-placed = Placed. Drag it to move it; click anywhere else to set it down
# A paste placed over the board's edge: the board wraps around (a torus).
msg-paste-wrapped = Placed across the edge: it wraps around to the other side (View > Show wrap-around shows it)
msg-component-place = Click to place { $name }. Esc or right-click to cancel.
msg-component-added = Added { $name } to your components
msg-component-deleted = Deleted { $name }
msg-components-full = No room for more components (browser storage is small): delete some first
msg-components-none = No components (PNGs) in { $name }
msg-components-imported = { $count ->
        [one] Imported 1 component
       *[other] Imported { $count } components
    } from { $name }
# Follows msg-components-imported and a period, when some PNGs in the .zip could
# not be read. $files lists their names, separated by commas.
msg-components-skipped = Skipped (not readable): { $files }
# When none of the PNGs in the .zip could be read
msg-components-all-unreadable = Nothing imported from { $name }. Not readable: { $files }
# Status bar: the browser's storage is full, so the user's components will be gone after a reload.
msg-components-not-stored = Your components were not stored: browser storage is full. Export them to keep them
msg-components-not-imported = Could not import { $name }: { $error }
msg-components-exported = { $count ->
        [one] Exported 1 component
       *[other] Exported { $count } components
    } to { $place }
msg-components-not-exported = Components not exported: { $error }
# $place is a file path, or msg-downloaded on the web.
msg-saved = Saved: { $place }
msg-not-saved = Not saved: { $error }
msg-gif-saved = Exported { $frames } frames: { $place }
msg-gif-not-saved = GIF not saved: { $error }
msg-gif-failed = GIF export failed: { $error }
msg-new-board = New { $w }x{ $h } board
msg-tiled = Tiled { $nx }x{ $ny }
msg-moved = Moved by ({ $x }, { $y })
msg-turn-too-big = The selection does not fit on the board once rotated.
msg-downloaded = downloaded { $name }

# Errors, shown inside the messages above.
err-cancelled = cancelled
err-image-empty = image is empty
err-image-too-big = image is larger than { $max }x{ $max }
err-http = HTTP { $status } { $text } for { $what }
err-download = could not download { $what }: { $error } (on the web, the server must allow CORS)
err-share-link = bad share link: { $error }

## Dialogs

dialog-new = New board
dialog-create = Create
# Dropping a component bigger than the board (or as big: it would touch
# itself across the edges, where the board wraps around). Cancel keeps it in hand.
dialog-expand = Expand the board?
dialog-expand-note = { $name } is { $cw }×{ $ch }, too big for this { $w }×{ $h } board.
dialog-expand-ok = Expand to { $w }×{ $h }
dialog-expand-cancel = Cancel
# Status bar, after the board grew to fit a dropped component.
msg-board-expanded = Board expanded to { $w }×{ $h }; undo puts it back
# Naming a component in the components panel.
dialog-component-new = New component
dialog-component-rename = Rename component
dialog-component-name = Name
dialog-component-ok = OK
dialog-resize = Resize board
dialog-resize-note = Anchored at the top-left, with new areas empty. (Remember the board wraps around its edges!)
dialog-resize-apply = Resize
dialog-tile = Tile board
dialog-tile-columns = Columns
dialog-tile-rows = Rows
dialog-tile-note = The board becomes { $w }x{ $h }: { $nx }x{ $ny } copies of it.
dialog-tile-apply = Tile
dialog-gif = Export GIF
# Slider labels in the Export GIF dialog.
dialog-gif-steps = steps
dialog-gif-delay = ms per frame
dialog-gif-scale = scale
dialog-gif-note = Simulates from the current image, starting with frame 0.
dialog-gif-export = Export
dialog-url = Open from URL
dialog-url-note = In the browser, the server must allow cross-origin requests (CORS). (Relative URLs work too.)
dialog-url-open = Open
# Asks before a PNG dropped on the window replaces the board.
dialog-drop = Open dropped image?
# Body of that dialog: file name and its size in pixels.
dialog-drop-note = Open { $name } ({ $w }x{ $h })? It replaces the current board (Undo brings it back).
# Buttons of that dialog.
dialog-drop-open = Open
dialog-drop-cancel = Cancel
dialog-width = Width
dialog-height = Height
# Tooltips on the - and + buttons beside a number.
dialog-decrease = Decrease
dialog-increase = Increase

## Help window (Help menu)

help-title = Reso editor help
help-intro = Reso circuits are pixel art. Wires (orange, sapphire, lime; dark = off, bright = on) carry signals into input nodes (+), through AND (&) and XOR (^) nodes, to output nodes (=), which drive wires. An input that touches no logic or output node is a wire crossing.
help-notes = Reset returns to the image as it was when the run started. Live compile recompiles after every edit (recommended; otherwise you might see unexpected behavior until manual Compile.) Moving and resizing always recompile. Work is autosaved locally.

# Section headings in the list of shortcuts (others reuse the menu names).
help-run = Run
# Left column: keys or gestures. Plain key names (Cmd+Z, Esc, Space) are not translated.
help-key-right-click = Right click
# Alt+click; on a Mac the key is called Option.
help-key-alt-click = Alt+click
help-key-finger-tap = Two-, three-finger tap
help-key-drop = Drop a PNG
help-key-scroll = Scroll, two fingers
help-key-pinch = Pinch, Ctrl+Scroll
help-key-middle-drag = Middle drag
# Holding a modifier key while dragging; $cmd is Cmd on a Mac, Ctrl elsewhere.
help-key-shift-drag = Shift+drag
help-key-cmd-drag = { $cmd }+drag
help-key-shift-click = Shift+click
# Right column: what they do.
help-cursor = Cursor: click a region or wire group to select it, drag the selection to move it, drag elsewhere to pan
help-select = Select a rectangle
help-pencil = Pencil
help-eraser = Eraser
help-pick = Pick a color
help-line = Line
help-fill = Fill
help-shape = Shape: rectangle, or again for an ellipse
help-rotate = Rotate the paste, the selection, or the board clockwise (while pasting, R works too)
help-rotate-back = Rotate counterclockwise
help-flip = Flip left to right (while pasting, F works too)
help-flip-vertical = Flip top to bottom
help-shift-drag = Rect, Circle: square, circle
help-cmd-drag = Rect, Circle: draw from the center
help-shift-click-fill = Fill: by region instead of by pixels, or back
help-palette = Palette colors
help-empty = Empty
help-palette-secondary = Palette colors, as the secondary color
help-alt-click = Pick the color under the pointer, with any tool
help-swap = Swap primary and secondary
help-secondary = Draw with the secondary color
help-brush = Smaller, bigger brush (Pencil, Eraser and Line, 1 to 60 px)
help-play = Play or pause
help-step = Step once
help-step-back = Step back
help-undo = Undo
help-redo = Redo
help-finger-tap = Undo, redo (touch screens; View menu)
help-copy = Copy, cut, paste
help-delete = Clear the selection
help-select-all = Select all
help-esc = Cancel a paste or a drag; again: deselect
help-paste-nudge = While pasting: move the paste, place it
help-nudge = Nudge the selection (or the whole board) one pixel, wrapping
help-open = Open a PNG
help-save = Save as PNG
help-drop = Open it (asks first)
help-pan = Pan
help-zoom-keys = Zoom in, zoom out, fit
help-pan-sideways = Pan sideways
help-zoom = Zoom
help-middle-drag = Pan (any tool)

## Player (the embeddable simulator; also uses run-* above)

# While a circuit downloads; $name is its file name.
player-loading = Loading { $name }…
# A failed load: the file name, then the error.
player-error = { $name }: { $error }
# A button beside Play, Step and Reset. In a narrow player it is only a pencil, with this as its tooltip.
player-open-editor = Open in editor
