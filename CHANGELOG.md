# Changelog

## Unreleased

### Added

- Loading indicators in `examples/loading/` (made by `gen_loading.py`): sixteen animations that are working circuits, among them spinners, a striped bar and hourglasses.
- Editor and player: the striped bar, a Reso circuit, runs while they load on the web. It is left out when the system asks for reduced motion.
- Editor: three looks in View > Theme, below Follow system / Light / Dark: Aqua (glossy with blue highlights, as before, and the default), Chrome (the highlights white metal; polished silver with steel lines in light mode), and OLED (black everywhere, flat, with red lines and text; the same in light and dark mode). The player takes `look=aqua|chrome|oled` (or `--look`).
- Editor: zoomed in (4× and up), see-through pixels on the board show gray checks, so they no longer look like Empty (black).
- Editor: selections show marching ants (white dashes moving along a black line). They stand still when the system asks for reduced motion.
- Editor: a paste being placed floats over the board, with a soft shadow under it.
- Editor: recent colors. Colors off the palette (decoration) that you draw with or pick up show as small swatches under the palette, newest first (up to 6, kept with the settings). Click for the primary color, right-click for the secondary.
- Editor: earlier status messages. Click the message in the status bar to see the ten before it.
- Editor: the brush outline under the pointer is drawn in the color it will draw, over a dark line (white for the Eraser and Pick, and for colors too dark to show, like Empty).
- Editor: a file dragged over the window lights up the board's frame, where it will open.
- Editor and player: Play stays pressed in while the circuit runs.
- Editor: flip and rotate a paste before placing it. Flipping and rotating are now actions on what is in hand (the paste, else the selection, else the board) instead of tools: Shift+R rotates clockwise and Shift+F flips left to right, with Alt (Option) the other way (counterclockwise, top to bottom); while pasting, R and F work without Shift. A small bar of buttons does the same: at the top of the board while pasting, with Place and Cancel, and just above a selected rectangle. Pixel selections (Invert selection) turn too. The Flip and Rotate tool buttons are gone.
- Website: an Examples page: how to use and connect the editor's components, with 14 boards that run (gates, a counter on a seven-segment display, registers, a bus, Fibonacci numbers, RAM and more). The boards are in `examples/components/`.
- Website: Ben Eater's 8-bit breadboard computer as one circuit, running a Fibonacci and a multiplication program: the last of the examples, with a page of its own.
- Conway's Game of Life in `examples/life/` (made by `gen_life.py`): one 40 × 40 tile that holds a cell and all its logic, and a field of 7 × 13 of them with a glider. The script also makes a field from any pattern in a text file. The glider runs on the website's Examples page.
- Editor: a large byte display, with digits four times as high and a dot. The website's computer uses it, and the dot lights when the program has ended.
- Website: the link to the editor is a button in the header.
- Website: a new background, a Celtic knot of wires that is a working circuit, with a few signals going around, on a dark page in both light and dark mode (made by `website/gen_background.py`). It stands still when the system asks for reduced motion.
- Website: the home page loads much faster: the logo is an animation until you press Play, like the examples, so the player loads only when wanted; the animations are lossless WebP (32 KB in all, from 1.6 MB) and the fonts WOFF2.
- Website: circuits that are not playing yet have a pencil button beside Play, which opens them in the editor.
- Player: the pencil button (Open in editor) shows in narrow players too, down to 260 pixels: Step and Reset become icons to make room.
- Player: an "Open in editor" button beside Play, Step and Reset opens the circuit in the editor, in a new tab. In a narrow player it is only a pencil. Embedded in another site, it opens resolang.dev, with the board inside the link (boards too big for a link have no button). Where the step count and the speed do not both fit, the speed stays.
- Website: clean links: resolang.dev/editor/ instead of resolang.dev/editor/index.html (and the same for the player and home page), and share links from the editor leave off index.html. Opened from the disk, the site still adds index.html, as it must there.
- Website, editor and player: a favicon, the spot where the logo's three diamonds meet: a square cut along its diagonals into sapphire, orange and lime triangles, the left one empty.
- Editor: what you paste or place stays floating, selected, with the Cursor tool: drag it to move it again (what was under it comes back), or turn it with Shift+R and Shift+F; a click anywhere else sets it down. One undo takes back the placing, moves and all.
- Editor: a paste that falls over the board's edge wraps around to the other side, as the torus does, whether or not View > Show wrap-around is on (before, the part off the board was dropped unless it was).
- Editor: dropping a component too big for the board (or as big: it would touch itself across the edges) offers to expand the board to fit, with a pixel to spare on each side, and places it there. Cancel keeps it in hand; one undo takes back both.
- Editor and player: the Play button no longer has a status light (it stays pressed in while running).
- Editor: a components panel on the right, shown and hidden by the tab on its edge (it starts hidden in narrow windows). Built-in components are tiny circuits in white boxes, their pins the wires through the box's edge (inputs left, outputs right, orange, so components placed side by side connect): NOT, AND, OR, XOR, NAND, a half adder, a full adder, a set/reset latch, oscillators (2 and 4 steps), a pulse every 4 steps, a seven-segment display, and a hex decoder for it (four bits in; its outputs meet the display's pins when placed against its left side). Click one and click the board to place it, or drag it onto the board; the clipboard is left alone. Search by name at the top; Swap… changes the wire colors of what you place, as Board > Swap wire colors does, and a component turned while placing comes out turned the next time too (until Original colors and turn). Your own components: Add selection… keeps the selected rectangle (kept with the settings; right-click to rename or delete), and Export… and Import… move them as a .zip of PNGs (Import also takes one PNG, and a .zip dropped on the window imports too).
- Editor: components for building a CPU: registers (1, 4 and 8 bits), bus gates and selectors (4 and 8 bits), an 8-bit bus crossing, an 8-bit adder/subtractor, a 16-byte RAM, program counters (4 and 8 bits) that can jump, a 4-to-16 decoder, a zero test, 32-step clocks (one with a stop input), a 4-phase sequencer, an 8-bit logic unit (AND, OR, XOR), an 8-bit shifter, an instruction register, a flags register (zero and carry), and a display that shows a byte as two hex digits, and the control unit of Ben Eater's computer with its 5-phase sequencer. Their data pins are 4 pixels apart, bit 0 on top, so they connect when placed side by side.
- Editor: the first components for a CHIP-8 machine: a ROM (with the pictures of the hex digits; `cargo run -p reso-editor --example rom` makes one from any file), a timer that counts down to 0, random numbers, and screens of 8 × 8 and 64 × 32 pixels that draw by XOR and tell when a pixel is turned off.
- Editor: copy, cut and delete work on a region selected with the Cursor. Pasting one places only its own pixels, not the box around them.
- Editor: a selection (rectangle, region or inverted) floats once it is moved, flipped or rotated, like a paste: what it passes over comes back when it moves on. A click anywhere else, or any other edit, sets it down. Undo goes back one move at a time and leaves it selected and floating. Delete removes only what floats, also for a paste just placed.
- Editor: panning stops while some of the board is still in view, so it can't get lost off the screen.
- Editor: Copy share link is grayed out for boards too big for a link.
- Editor: share links carry the board's name.
- Editor and player: a very big board at a high speed runs slower than set, instead of making the whole window slow. The speed field's tooltip gives the real rate (in the editor).
- Book: how an input counts wires linked by a crossing (each piece counts, which matters for XOR).

### Fixed

- Editor (native): opening a file with Cmd+O could freeze the editor.
- Editor: Shift+Arrows on a moved region could crash after the board was made smaller. Undoing the move no longer leaves the wrong pixels selected.
- Editor: moving a paste that had changed nothing where it was placed can be undone.
- Editor: tool, undo, paste and other board keys wait until a stroke or a move ends. Pressed in the middle of one, they could leave a stroke that could not be undone, or erase later edits.
- Editor: moving a placed paste no longer turns the wires around it back to how they were when it was placed, or erases edits made since. The run holds still while part of the board is being dragged.
- Editor: undoing the opening of a board also ends that board's run, so Reset can't bring it back under the other board's name.
- Editor: a warning when an autosave does not fit in the browser's storage, in the status bar until one fits again.
- Editor: importing a .zip of components skips PNGs that can't be read, and names them, instead of importing none.
- Editor: Cut does nothing with a pixel selection (which can't be copied), instead of deleting it. Select all replaces a selected region. Esc during a move also puts the selection back.
- Editor: watches move with their wires when the board or a selection is moved, flipped or rotated, and undo takes them back.
- Editor: flipping and rotating from the Board menu act on what is in hand, like the keys.
- Editor: Reset no longer marks a board without edits as unsaved, and a stroke that draws nothing is not an undo step.
- Editor: deleting a component while renaming another no longer renames the wrong one. Settings load even if the saved board can't. Names of opened files lose `.PNG` as well as `.png`.
- Player: Space on the focused Play button works, and a `speed` that is not a number is ignored.
- CLI: a GIF that could not be written completely is an error.

### Changed

- Engine: compiling is faster (about a third less time on big boards).

## 0.1.1 (2026-12-20)

### Added

- Basic examples in `examples/basics/` (made by `gen_basics.py`), also on the website: an oscillator, OR, AND and XOR gates driven by two clocks, a half adder, a set/reset latch (with a constant wire and a NOT made from XOR), and a full adder.
- Editor: a Shape tool (R) in place of Rect, for rectangles or (new) circles and ellipses, outlined or filled. Its button is named for the shape it draws; the buttons under the tools, R again, or Shift+click on it switch the shape. While dragging, Shift makes it square (a circle) and Cmd/Ctrl draws it from the center, as in Affinity.
- Editor: an Eraser (E), drawn like the Pencil, with the same brush. It erases to transparent; the right button erases to a background color, black (the Empty pixel) unless changed with the swatch beside the brush size.
- Editor: Board > Swap wire colors swaps two wire colors (orange and sapphire, orange and lime, or sapphire and lime) over the whole board, keeping each wire on or off.
- Editor: Flip and Rotate tools. A click flips (left to right) or rotates (clockwise) the selection, a rectangle or a region, or the whole board when nothing is selected; Shift+click goes the other way, and so do the direction buttons under the tools. The same four turns are in the Board menu. Shift+F and Shift+R pick them (shown on hover, not on the buttons).
- Editor: a round brush for Pencil and Line (the shape button beside the brush size), and brushes up to 60 px (the slider goes to 24; type in more).
- Editor: opening a board (New, Open, Open URL, Examples, a dropped PNG) can be undone: Undo brings back the board before it, with its name. Before, opening cleared undo, so a stray click in Examples lost the board.
- Editor: with the Cursor, what a click would select (a region, or a whole wire group) is outlined under the pointer when zoomed in.
- Editor: input, AND, XOR and output pixels show their symbols (+ & ^ =) when zoomed in, so inputs and outputs, and AND and XOR, are easy to tell apart. View > Node symbols turns them off.
- Editor: a `*` after the board's name, in the status bar and the window (or tab) title, while it has changes not saved to a PNG.
- Editor: it can be added to the home screen on iOS (Share → Add to Home Screen) and installed on Android, and then opens full screen like an app, with its own icon (the logo's three diamonds). Pulling down no longer reloads the page or bounces it while drawing.
- Website: a Palette page (in the top bar) lists the twelve colors with their hex codes and offers them for download in Lospec's formats (PNG at 1x, 8x and 32x, JASC PAL, Photoshop ASE, Paint.net TXT, GIMP GPL, HEX). A second page does the same for the 48 reserved colors (RESO-48). The files are made by `website/gen_palettes.py`; the book's RESO-12 downloads gain the PAL file.

### Changed

- Editor: dropping a PNG on the window asks before it replaces the board ("Open dropped image?", with its name and size). Before, it opened right away, clearing undo. A file that isn't a PNG still just shows an error.
- Editor: the thin side panel shows tools and palette colors two per row, with the current tool's options (brush size and shape, Filled, Flip and Rotate direction) in one row under the tools, and the primary and secondary colors side by side.
- Editor: the tools are reordered (Pencil beside Line, Fill beside Pick), and their descriptions are shorter. The tool description and options keep the same space for every tool, so the side panel no longer shifts when you switch tools. They sit in a lighter, inset section that divides the tools from the colors, in place of the separator lines.
- Editor: a selected region or wire group is outlined, instead of darkening the rest of the board (which made "on" wires look off). Outlines stay fast on big boards: only the edges in view are drawn, and zoomed out they are drawn as one image.
- Editor: the "other" palette button (a color of your choice) has no button around it or text: a bar the size of a palette key with round ends (in the thin side panel, a rounded square like the other colors), split along the diagonal: the top-left half at full opacity, the bottom-right half as the color really is, over a checkerboard.
- Editor: palette buttons are keycaps in their own color (dark or white text, whichever reads better), the selected one pressed in and ringed, the "on" wire keys with a faint glow.
- Editor: the primary and secondary colors overlap as in a paint program, primary in front; a curved arrow between them swaps them (as does X, or clicking either color). The Swap button is gone.
- Editor: Play, Back, Step and Reset are one row of darker "hardware" keys, with a status light on Play that is lit while running; the speed reads out in a small LCD field, the only speed control (no slider or label), its tooltip "Steps per second; target rate for the simulator to run."
- Editor and player: the speed slider (player) goes up to 240 steps/s (was 1000); a typed speed (or a saved one, or the player's `speed` parameter) can be anything from 0.01 to 1200 steps/s. The speed field keeps one width whatever it shows.
- Editor: the side panel groups the tools, the colors and the selection in shallow trays set into it, and casts a soft shadow on the canvas.
- Editor: the status bar is a row of small sunken segments (the board, its counts as badges with a green light while any wire is on, the watches, the pixel under the mouse, the last message); a new message lights an amber light beside it that fades out. View > Status bar chooses which segments show; the wire stats are off by default.
- Editor: tool buttons show their shortcut on a tiny keycap; the current tool stays pressed in, with a blue edge and icon, instead of turning blue.
- Player: the board sits in a dark bezel like a small screen, and the controls are the editor's run keys (with the status light on Play), a ridged speed slider, and LCD readouts for the speed and step count.
- Editor and player, dark theme: cooler graphite panels, keys of darker "smoked glass" with a crisp highlight along their top edge, and a darker canvas.
- Editor: the board sits in a dark bezel like a screen set into the desk, and the canvas darkens toward its corners (with wrap-around shown, the plain outline stays); zoomed out past the pixel grid, the bezel shrinks with the board.
- Editor: the step count is an LCD readout, shown from the start; the measured rate (or "Paused") is in the speed field's tooltip.
- Editor and player: every button and key presses the same way (1px down, no gloss, a shadow inside its top edge), and keyboard focus (Tab) shows a white gap and a blue ring around it.
- Editor: menus open at once, without fading in.
- Editor: zoomed in past 2x, the round brush's outline follows the pixels it really covers instead of a circle.
- Editor: File > Recent keeps the last 5 boards you moved away from (by opening another board, an example, or a new one), with how long ago, kept between visits; opening one is undoable. Empty boards are not kept.
- Editor: smaller fixes. Esc first cancels a paste, a drag or a move in progress, and only then deselects. A paste is centered on the pointer, and the arrow keys move it (Enter places it). ` picks Empty, and Shift with a number key sets the secondary color. Alt+click (Option on a Mac) picks the color under the pointer with any tool. [ and ] say the new brush size. The Edit menu shows Ctrl+Y for Redo outside the Mac.
- Editor: the speed field offers presets on a right click (1, 8, 60, 240 steps/s), and Back's tooltip says why it is unavailable (board too large, edits waiting to compile, or no earlier step).
- Editor: zoom you can see and reach from the keyboard. The status bar shows the zoom level between - and + buttons (click the level for fit, 1×, 8×); Cmd/Ctrl with =, - and 0 zoom in, out and fit (in the browser too, instead of zooming the page), also in the View menu. Shift+wheel pans sideways. A minimap in the canvas corner shows the whole board when it is bigger than the window; click or drag on it to move there (View > Minimap; the choice is kept with the other settings).
- Editor: each palette key shows, faintly, its class's character in Reso's ASCII boards (o O s S l L for the wires, & ^ + = for the nodes, . for Empty); View > Bold ASCII on palette makes them easy to read.
- Editor: Fill can fill by region (Pixels / Region in its options; Shift+click for the other one). A region is what the simulation sees: wires join diagonally, and on and off wires of one color are one region, so a whole wire fills where pixel fill stops at a diagonal. A wire color keeps each pixel on or off; other colors paint exactly. Decoration pixels are never touched, and Empty fills by pixels. Zoomed in, the region under the pointer is outlined.
- Editor: File > Examples and File > Recent show a small picture of each board before its name.
- Editor: the desk around the board is a cutting mat: faint dots in line with the board's pixels, a small cross every fifth, moving with the board.
- Editor (web): while it loads, the page shows the editor's desk with the name on a screen set into it.
- Editor: icons share one line weight (Select's marching ants, the Fill bucket, Compile once and Flip's axis were lighter than the rest).
- Editor: the View menu is in three groups: zoom; what is shown; then Theme (Follow system, Light, Dark) and Status bar as submenus.
- Editor: Edit > Invert selection selects every pixel not selected (a rectangle, a region, or an inverted selection; with nothing selected, all). The selected pixels are outlined; Delete clears them and Shift+arrows move them. Copy and Cut still need a rectangle. Boards over 2048×2048 are too large for it.
- Editor: the step count moved from the run bar to the status bar (View > Status bar > Step count hides it).
- Editor: Fill spreads across the board's edges, like everything else on the torus.
- Editor: Live compile is a toggle button, and Compile is a small "Compile once" button beside it (a 1 in a circular arrow), enabled while edits wait to be compiled.
- Editor: the side panel drops its headings (Tools, Colors, Wires, Nodes, Selection), so the selection details fit on smaller screens, and no longer names the primary color under the color chips. The panel collapses and expands with a small tab on its edge, over the canvas's top left, instead of a button inside it.
- A wire region with any "on" resel now starts on. Before, a region like `oOOO` took the state of whichever resel was read first, so it could start off. This matches how wire groups linked by crossings already worked.
- Compiling is much faster on big boards where one wire touches many nodes (a 1024×1024 test board: 566 ms → 36 ms).

### Fixed

- The `reso` CLI prints a clear error and exits with status 1 when it can't open the input image or write a PNG frame or the GIF. Before, it panicked (a missing input file showed ``called `Option::unwrap()` on a `None` value``).

### Internal

- Removed stale comments and dead code in the engine; simplified `incidencemap.rs`.
