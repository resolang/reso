# The editor

The Reso editor is a pixel-art editor that compiles and runs your circuit as you draw. It runs on the desktop and in the browser. Nothing is uploaded: the browser version runs entirely on your machine.

```sh
# Native
cargo run -p reso-editor --release

# In the browser (needs `rustup target add wasm32-unknown-unknown` and `cargo install trunk`)
cd crates/reso-editor && trunk serve --release
# then open http://127.0.0.1:8080
```

Press **Help** in the editor for every tool and shortcut. Your work autosaves locally. Use **Save PNG** in the File menu to keep a file.

## The image is the document

What you edit is an ordinary PNG. Pixels in the [palette](./palette.md) are circuit elements. Any other color is decoration: it takes no part in the circuit, and it is kept when you edit, run and save, much like comments in source code. Transparent pixels are empty.

Decoration colors you draw with or pick up are kept under the palette as **Recent** swatches, so you can go back to them. <!-- Claude-written -->

## Tools

| Key | Tool | |
|-----|------|-|
| V | Cursor | Click a region or wire group to select it. Drag the selection to move it; drag anywhere else to pan. |
| M | Select | Select a rectangle, for copy, cut, paste and delete. |
| B | Pencil | Draw with the primary color (left button) or the secondary color (right button). |
| E | Eraser | Erase to transparent, with the same brush as the Pencil. The right button erases to a background color: black (the Empty pixel), or any color picked with the swatch beside the brush size. <!-- Claude-written --> |
| L | Line | Draw a straight line. |
| R | Shape | Draw a rectangle, or a circle or ellipse, outlined or filled. The button is named for the shape; press R again, Shift+click the button, or use the buttons under the tools to switch. <!-- Claude-written --> |
| [ ] | Brush size | Make the Pencil, Eraser and Line thinner or thicker, from 1 to 60 pixels. The slider under the tools goes to 24; type in a bigger size. The button beside it switches between a square and a round brush. <!-- Claude-written --> |
| F | Fill | Fill the area of one color under the pointer. In **Region** mode (the switch under the tools, or Shift+click), fill the whole region the simulation sees instead: wires join diagonally, and on and off wires of one color are one region. A wire color then keeps each pixel on or off. <!-- Claude-written --> |
| I | Pick | Pick up a color from the board. |

While dragging a shape, hold **Shift** to make it square (a circle), and **Cmd** (Ctrl on Windows and Linux) to draw it out from its center, as in Affinity. <!-- Claude-written -->

## Flipping and rotating

Flip and rotate act on what is in hand: a paste being placed, else the selection, else the whole board. <!-- Claude-written -->

| Key | |
|-----|-|
| Shift+R | Rotate a quarter turn clockwise. With Alt (Option), counterclockwise. <!-- Claude-written --> |
| Shift+F | Flip left to right. With Alt (Option), top to bottom. <!-- Claude-written --> |

While a paste is being placed, R and F work without Shift. A small bar of buttons does the same with the mouse or a finger: at the top of the board while pasting (with Place and Cancel), and just above a selected rectangle. Flipping and rotating wrap around the torus. <!-- Claude-written -->

Panning also works with two fingers or the middle mouse button, with any tool. Pinch, or hold Ctrl and scroll, to zoom.

**Cmd+=**, **Cmd+-** and **Cmd+0** (Ctrl on Windows and Linux) zoom in, out and to fit, and the zoom level sits between − and + buttons in the status bar; click it to go between fit, 1× and 8×. Shift+scroll pans sideways. When the board is bigger than the window, a minimap in the corner shows all of it; click or drag on it to move there. <!-- Claude-written -->

## Colors

The palette has the wires (orange, sapphire and lime, each off and on), then the nodes (AND, XOR, Input, Output) and Empty. Keys **1** to **0** pick palette colors and **`** picks Empty; with **Shift** they set the secondary color. **X** swaps the primary and secondary color, and **Alt+click** (Option on a Mac) picks up the color under the pointer with any tool. The swatch after **Empty** is a decoration color of your choice. <!-- Claude-written -->

Each palette key shows, faintly, the character its class has in Reso's text boards (o O s S l L for the wires, & ^ + = for the nodes, . for Empty); **Bold ASCII on palette** in the View menu makes them easy to read. <!-- Claude-written -->

When zoomed in, input, AND, XOR and output pixels show their symbols (+ & ^ =); turn them off with **Node symbols** in the View menu. <!-- Claude-written -->

## Selecting regions

With the Cursor, a click selects the whole region under the pointer: one node, or a whole wire group (wires joined through [crossings](./crossings.md)). When zoomed in, what a click would select is outlined faintly under the pointer, and the selection has a white outline. The side panel then shows its class, state and neighbours. <!-- Claude-written --> From there you can:

- **Recolor** a wire group to orange, sapphire or lime, keeping each wire's on or off state.
- **Copy**, **cut** or **delete** it. Pasting a region places only its own pixels, not the box around them. <!-- Claude-written -->
- **Watch** a wire group. While running, the editor pauses on the step where a watched group turns on or off, and says which. Watched groups have a yellow ring.

**Shift+Arrows** nudges the selection one pixel, or the whole board when nothing is selected.

A selection you move, flip or rotate floats over the board: what it passes over comes back when it moves on. Clicking anywhere else, or drawing, sets it down, and it then replaces what is under it. Delete removes only what floats. <!-- Claude-written -->

**Invert selection** in the Edit menu selects every pixel that is not selected; Delete clears them and Shift+Arrows moves them (copy and cut need a rectangle or a region). **Esc** first cancels a paste or a drag, and pressed again, deselects. A paste follows the pointer, centered on it; the arrow keys move it, R and F turn it, and Enter places it. Over the board's edge, it wraps around to the other side. Once placed, it floats with the Cursor tool: drag it to move it again, without disturbing what is under it, and click anywhere else to set it down. <!-- Claude-written -->

## The torus

A Reso board wraps around at its edges, so the right edge touches the left and the top touches the bottom. Moving a selection or nudging the board wraps too. **Show wrap-around** in the View menu draws the neighbouring copies of the board around it. With it on, you can draw and select past the edge, and what you do lands on the other side.

## Running

| Button | Key | |
|--------|-----|-|
| Play / Pause | Space | Run continuously. The status bar shows the step count. The speed field sets the steps per second (right-click it for presets), and its tooltip gives the measured rate, which can be lower on very big boards. <!-- Claude-written --> |
| Step | . | Run one step. |
| Back | , | Go back a step. While running fast, it goes back one frame's worth of steps. |
| Reset | | Return to the image as it was when the run started. |
| Compile once (the 1 in a circular arrow) | | Recompile the circuit from the image. <!-- Claude-written --> |

You can edit while the circuit runs. With **Live compile** on, every edit recompiles the circuit. With it off, the running circuit keeps its old shape until you press Compile once or Reset (the button is enabled only while edits are waiting). <!-- Claude-written -->

Back keeps a limited history and forgets it when you edit. Very large boards keep none. When Back is unavailable, its tooltip says why. <!-- Claude-written -->

## The board

In the Board menu:

- **Resize…** changes the size of the board.
- **Tile…** repeats the whole board in a grid. For example, draw one cell of Conway's Game of Life and tile it into a field of cells.
- **Flip horizontally**, **Flip vertically**, **Rotate clockwise** and **Rotate counterclockwise** work like Shift+F and Shift+R: on the selection, or on the whole board when nothing is selected. Rotating a board that is not square swaps its width and height. <!-- Claude-written -->
- **Swap wire colors** swaps two wire colors over the whole board, for example every orange wire becomes sapphire and every sapphire wire orange. On wires stay on. <!-- Claude-written -->

## Files and sharing

In the File menu:

- **Open PNG…**, or dropping a PNG on the window, opens a board. **Examples** has a few to start from.
- **Recent** keeps the last five boards you moved away from (by opening another, or making a new one), with a picture of each, between visits. Opening a board can be undone. <!-- Claude-written -->
- **Open URL…** opens a PNG from the web. In the browser, `?src=<url>` in the page address opens one at startup.
- **Export GIF…** records the run as an animated GIF.
- **Copy share link** (browser only) copies a link with the board itself inside it, after `#png=`. This works for small boards only; for bigger ones, share the PNG. The part after `#` stays in the browser and is never sent to a server. The link also holds the board's name. <!-- Claude-written -->

## Theme

The theme, in the View menu, follows your system's light or dark setting by default, or can be set to light or dark.

Below those, pick a look: **Aqua** (glossy, with blue highlights), **Chrome** (white metal highlights), or **OLED** (black, with red lines and text, in light and dark mode alike). <!-- Claude-written -->

The rest of the View menu turns parts of the window on and off: the minimap, the pixel grid, wrap-around, node symbols, bold ASCII on the palette, the thin side panel, and (under **Status bar**) each part of the status bar. <!-- Claude-written -->

Click the message at the right of the status bar to see the messages before it. <!-- Claude-written -->

## The player

`reso-player` is a separate build that shows one circuit and runs it, with no editing, for embedding in a web page. See the README's "Player" section for its options.
