ARCHITECTURE and RESO CONCEPTS
===

You don't need to know any of this unless you are working on the code! If you are, you might benefit from the below.

The repo is a Cargo workspace:

| Crate | Path | What |
| ----- | ---- | ---- |
| `reso` | `crates/reso` | The engine, as a library. No CLI deps; builds for wasm. Modules below. |
| `reso-cli` | `crates/reso-cli` | The `reso` command-line binary (`main.rs`). |
| `reso-editor` | `crates/reso-editor` | Pixel-art editor (egui/eframe), native and web. See "Editor" below. |

Within the engine, each module builds on the one before it. Imports confirm this chain:

```mermaid
graph LR;
  resel.rs-->reselboard.rs-->regionmap.rs-->incidencemap.rs-->resocircuit.rs-->main.rs
  regionmap.rs-->wiregroup.rs-->resocircuit.rs
  resocircuit.rs-->animate.rs-->main.rs
```

Later modules also use earlier ones directly (e.g. `resocircuit.rs` reads `Resel`, `ReselBoard`, `RegionMap`, `IncidenceMap` and `WireGroups`; `regionmap.rs` uses `delta_to_neighbor` from `reselboard.rs`), and almost everything uses `Resel`.


# Core ideas

| Thing | Analogous thing | Where?                 | Thing, explained |
| ----- | --------------- | ---------------------- | ---------------- |
| Resel | Pixel           | `resel.rs` | Class that a circuit region can take on. (See the palette!) |
| ReselBoard | Image      | `reselboard.rs` | Just a grid `Vec<Vec<Resel>>` + supporting code. |
| RegionMap  | Select-by-color; nodes in a graph | `regionmap.rs` | Identifies the regions (nodes) in a Resel circuit. |
| Node / Region | Node in a graph | | Contiguous regions of resels form the logic circuit elements. |
| IncidenceMap | Edges in a graph | `incidencemap.rs` | Circuits are graphs, and an incidence map is like an adjacency map, but it fits this use case better. It is stored per element class (e.g. `input_inc_wires`, `wire_inc_outputs`) using *dense indices* (see below). |
| WireGroups | Wires soldered together | `wiregroup.rs` | Groups of wire regions linked by *wire crossings* (v0.1.0). Every wire in a group shares one state. See "Wire crossings" below. |
| ResoCircuit | A logic graph | `resocircuit.rs` | The executable logic graph. Owns the `ReselBoard`, `RegionMap`, `IncidenceMap`, `WireGroups`, and the per-iteration state. |
| GifRecorder | Screen recorder | `animate.rs` | Writes a `ResoCircuit`'s image as GIF frames (exact palette, optional nearest-neighbor upscale, loops forever). `simulate_to_gif()` runs a whole simulation into a GIF. |
| `main.rs` | | `reso-cli/src/main.rs` | `clap` CLI. Compiles the input image, calls `iterate()` + `update_pixels()` `numiter` times, and saves each frame as a PNG (`--output`) and/or an animated GIF (`--gif`). |

Reso is a toy for simulating logic circuits defined by pixel art. It does so by compiling regions of pixels into their corresponding logical elements, and compiling a logic graph from adjacent regions of pixels. The major inspiration is Minecraft's redstone and esolangs like Piet.

# Simulation algorithm summary

The logic graph is an undirected graph whose nodes are the regions found by the compiler. The board is a torus: neighbor lookups wrap around the width and height (see `delta_to_neighbor` in `reselboard.rs`).

In each iteration, 
1. **Wires carry bools:** Wires carry a boolean state, visually represented on the graph between iterations.
2. **Input collect wire states:** Input nodes collect the state of all adjacent wire nodes into a boolean vector, i.e. $\{0,1\}^*$.
3. **Logic nodes hold one bool:** The two logic nodes (`AND` and `XOR`) calculate a single boolean from the vector held by each adjacent input node (AND or XOR across that input's wires). If a logic node touches several input nodes, the per-input results are OR-ed together. (This is what `ResoCircuit::iterate` does; note an input with no adjacent wires is an empty AND, which is `true`.)
4. **Outputs OR over adjacent input, logic nodes:** The output nodes calculate the logical OR of all the bits stored in all adjacent input and logic nodes. An input node connected directly to an output node is equivalent to an "OR" gate.
5. **Wires updated at the end of each loop:** At the end of each simulation loop, the wires are updated with the values from adjacent output nodes (OR over all adjacent outputs; a wire with no adjacent output goes to off). Then every wire in a wire group takes the OR over its whole group (see "Wire crossings" below). The state of the input, logic, and output nodes are temporary and are only used when calculating the iteration; `ResoCircuit` pre-allocates and resets those buffers each step.

Images are only touched by `update_pixels()`, which recolors each wire region to its on/off palette color. `iterate()` does not modify the image.

In this implementation, the logic graph of a Reso circuit is compiled from 2D  bitmap images. There is no reason a Reso circuit could not be defined by, say, a 3D bitmap, or a bitmap of ASCII characters, or an SVG, etc. 

# Compilation algorithm summary

1. A bitmap image is created as input
2. The bitmap image is converted pixel-per-pixel to a `ReselBoard: Vec<Vec<Resel>>`, where a `Resel` is an enum of one of the eleven Resel classes. (Six classes for wires, AND, XOR, input, output, and "empty".)
  - Six classes for wires `WireOrangeOff`, `WireOrangeOn`, `WireSapphireOff`, `WireSapphireOn`, `WireLimeOff`, `WireLimeOn`.
  - Four classes for `AND`, `XOR`, `Input`, `Output`.
  - One class for `Empty`, to which all other colors map.
3. Contiguous regions are calculated and given a region index `i`.
  - Wires are handled in a special way: Wires can be contiguous diagonally as well as orthogonally, and adjacent wire resels of the same color but different state (say, `WireLimeOff` and `WireLimeOn`) are considered the same region. (See `Resel::same` in `resel.rs`.)
  - This data is stored in `RegionMap::xy_to_region[x][y] -> i` and `RegionMap::region_to_xys[i] -> [(x,y), ...]`, plus `region_to_resel[i]` for each region's class.
  - Each region represents a node. See `regionmap.rs` for more info.
4. Adjacency between regions is calculated to form the logic graph (`IncidenceMap`). Adjacency is always orthogonal, even for wires (`RegionMap::get_adjacent_regions`).
5. Wire regions linked by wire crossings are grouped into `WireGroups` (`wiregroup.rs`). See "Wire crossings" below.
6. `ResoCircuit::from(ReselBoard)` runs steps 3 to 5, reads the initial state of each wire region (on if any of its resels is on), ORs those states over each wire group, and allocates the iteration buffers.


## Dense indices

Region indices count every region, including empties. For speed, `RegionMap` also keeps one list per class of circuit element: `wire_regions`, `input_regions`, `logic_regions`, `output_regions`. Position in a list is that element's *dense index*; `reverse_dense[region_index]` goes the other way. `IncidenceMap` and `ResoCircuit`'s state vectors are all indexed by dense index, so e.g. `wire_state[wi]` lines up with `wire_regions[wi]`. `incidencemap.rs` has a worked example in its module docs.


## Wire crossings

New in v0.1.0. A wire can cross a gap through an *isolated* input region, which lets same-color wires cross, and lets a wire change color:

```
  O
  +
O+++O      <- two orange wires: one left-right, one up-down
  +
  O

OO+SS      <- orange and sapphire carry one signal
```

Rules, as implemented in `wiregroup.rs`:

1. An input region is a *crossing* if no output or logic (`AND`/`XOR`) region is adjacent to it. This is checked over the whole input region, not per pixel. (A crossing input still sits in the logic graph, but with nothing to feed, it does nothing.)
2. From every wire pixel orthogonally adjacent to a crossing, walk in a straight line (left, right, up, or down; never turning) through that crossing's input pixels. If the walk ends on a wire pixel after at most `MAX_CROSSING_SPAN` (255) input pixels, the two wire regions are linked. The wire is the 256th pixel. An empty or other pixel ends the walk with no link.
3. Any wire color links to any other.
4. Links are transitive (union-find), so a *wire group* may hold many regions, and they need not be contiguous. An unlinked wire is a group of one.
5. Walks wrap around the torus, like everything else.

Wire groups do not change regions: `RegionMap` and `IncidenceMap` are as before, and each region keeps its own color when drawn. Instead, `WireGroups` (`wire_to_group[wi]`, `group_to_wires[gi]`, indexed by dense wire index) is applied in `ResoCircuit` at two points: when reading initial wire states, and at the end of each `iterate()`. Each time, every wire in a group is set to the OR over the group. So a group with mixed on/off wires starts on.

Since `IncidenceMap` is per region, an input counts linked wires separately: if two regions of one group touch the same input, it collects the shared state twice, so an XOR of just those two is always off. (One region touching an input in two places counts once.) AND and OR come out the same either way. `test_xor_counts_linked_wires_separately` pins this.

One gotcha: wires are 8-connected, so same-color wires that touch diagonally around a single `+` are already one region:

```
  O
  O
OO+OO      <- all one orange region (the O's touch at the corners of the +)
  O
  O
```

Use a wider input region (like the `+`-shape above) to keep them apart.


## Connected-Component Labeling with per-class neighborhood convolutions

The RegionMapper uses an algorithm called "Connected-Component Labeling".

This algorithm is used when pre-processing an image to be compiled to a Reso Circuit. I discovered it on my own when implementing this in 2018, but found its name in 2023.

The typical preprocessing pipeline is like this:

1. Load an image and convert it to a `Vec<Vec<Resel>>` (`reselboard.rs`)
2. Identify contiguous regions of Resels. (This is the CCL step, in `regionmap.rs`.)
3. Compile the Reso circuit graph from the adjacent regions (`incidencemap.rs`).

There are a few particulars to our implementation:

1. "On" and "off" wires belong to the same region. We use `resel.same(other_resel)` instead of `resel == other_resel`.
  - E.g. `Resel::WireOrangeOff != Resel::WireOrangeOn`, but `Resel::WireOrangeOff.same(Resel::WireOrangeOn)`
2. Wire regions are 8-connected (orthogonally + diagonally), but all other regions are 4-connected (orthogonally). Neighborhoods come from `Resel::delta_neighbors`, and wrap around the board edges.
3. We also want to maintain lists of region indices per class (the dense indices above).
  - E.g. With 5 regions, we might have something like `wires = [1, 3]`, `ands = [2,]`, `inputs = [0,]`, `outputs = [4,]`.
4. The algorithm maintains a `visited: Vec<Vec<bool>>` to keep track of which pixels were and were not visited.
5. The algorithm outputs `xy_to_region: Vec<Vec<usize>>`, where `0` represents `Resel::Empty`. So, region indices start at 1.

Here is the pseudocode for the region mapping algorithm. This might not be kept up to date; refer to `regionmap.rs`.

```
width, height = board.width, board.height
visited = (width, height) * False
region_idx = 0
region_to_xy = [[]]
xy_to_region = (width, height) * 0


for (x,y) in (width, height):
  if not visited[x][y]:
  
    if board[x][y] is empty:
      visited[x][y] = True
      region_to_xy[0].push((x,y))

    else:
      color = board[x][y]
      region_idx += 1
      region_to_xy.push([])

      neighbors = new queue()
      neighbors.push((x,y))

      while neighbors is not empty:
        x, y = neighbors.pop()
        xy_to_region[x][y] = region_idx
        region_to_xys[region_idx].push((x,y))
        # (neighbors are visited-marked when pushed)

        for (nx, ny) in neighbors_of(x, y):  # wraps; 8 for wires, 4 otherwise
          if board[nx][ny].same(color) and not visited[nx][ny]:
            neighbors.push((nx, ny))
            visited[nx][ny] = True
```



# Editor

`crates/reso-editor` is a library with two egui/eframe apps, each native and web (wasm, built with `trunk`): the editor (`src/main.rs`, `index.html`) and the player (`src/bin/reso-player.rs`, `player.html`), a simulator-only view for embedding. `lib.rs` has the shared native/web launchers. Web builds need no server (they also work opened from `file://`): `Trunk.toml` makes paths relative and runs `static_page.py` after each build, which replaces trunk's ES-module loader with plain scripts and adds the wasm as a base64 script, used only on `file://`, where browsers won't fetch files. One module per concern:

| Module | What |
| ------ | ---- |
| `doc.rs` | Pure pixel operations on the document (`RgbaImage`): pencil/line/rect/fill, torus shift, resize, copy/paste, wire recolor, PNG encode/decode. |
| `history.rs` | Undo/redo as whole-image snapshots, capped by count and bytes. |
| `gesture.rs` | Multi-finger taps on touch screens (two: undo, three: redo; optional). While a touch has two or more fingers, the canvas ignores the pointer, since browsers make the first finger a mouse. |
| `sim.rs` | Compile the image with the engine, step it (within a time limit per frame, `FRAME_BUDGET`, while running), write wire state back into pixels, region/wire-group selection, stats. |
| `io.rs` | Open/save: `rfd` dialogs natively, file picker + download on the web; `fetch_url` (ehttp; local paths too, natively) and `query_param`. |
| `theme.rs` | The look: bundled Nunito (SIL OFL, `assets/fonts/`; no system or web fonts), "web 2.0" visuals in a light and a dark `Palette` (`c()` is the current one; `sync` follows the context's theme each frame, which follows the OS unless overridden), top-down gradient panels and glossy buttons (`vgradient`), engraved text (1px shadow), vector icons (run controls, tools, undo/redo), and touch sizing (`touch`: a coarse pointer or a touch seen; taller side-panel buttons). |
| `i18n.rs` | Interface text in Fluent (`fluent-templates`): `locales/<lang>/*.ftl` are compiled in (works the same on `file://`), `en-US` is the source and the fallback for missing messages. `tr("id")` and `tr!("id", name = value)` look up in the current language (`set_language`). Bidi-isolation marks are off (no glyphs for them). Tests check that every id used in code is in `en-US` and that translations add no ids of their own. |
| `player.rs` | The player: loads `src` (URL query on the web, argument natively; else the bundled demo), fits the board, play/step/reset/speed. Options: `src`, `autoplay`, `speed`, `controls`, `theme`. |
| `components.rs` | The components panel's contents: built-in circuits as ASCII art (each in a white box, its pins the wires through the box's edge, all checked by truth-table tests), `WireMap` (the panel's wire-color swaps), the user's own components (kept with the settings), and a minimal .zip writer (stored) and reader (stored or deflated) for Import and Export. |
| `datapath.rs` | Built-in components toward an 8-bit CPU, drawn by code: registers, bus gates, selectors, a bus crossing, an adder/subtractor, a 16-byte RAM, a program counter, a 4-to-16 decoder, a zero test, clocks and a sequencer; and, each in its own file under `datapath/`, a logic unit, a shifter, the instruction and flags registers, a byte display, the control unit of Ben Eater's computer, and, for CHIP-8, a ROM, a timer, random numbers and a screen. They share one plan (a bit every 4 rows, bit 0 on top, data left to right, control from the top) so they connect edge to edge, and one timing rule: a write is a one-step pulse, and the data is read a step after it. |
| `board.rs` | Builds a board out of components: places them, routes the wires between their pins (orange across, sapphire down, on every second pixel, so any two can cross), and checks with the engine that each net is one wire and no two touch. Not used by the editor. |
| `boards.rs` | The boards of the website's Examples page, made with `board.rs`. `cargo run -p reso-editor --example boards` writes them and a picture of each component to `examples/components/`; tests run each board, and check that the files are up to date. |
| `computer.rs` | Ben Eater's 8-bit computer as a board, with an assembler and two programs. A test runs random programs on it and on a software model, and compares them after every instruction. |
| `layer.rs` | A selection or paste floating over the board (`Layer`), and the selection as undo keeps it (`Held`). |
| `app.rs` | The UI: panels, canvas, tools, shortcuts, run loop, autosave. `EditorApp::show` is one frame; tests drive it headlessly with synthetic input. |

Key rules:

- **The image is the document.** The Resel grid is derived from it. Pixels outside the palette compile to `Empty` but are never changed, so decoration survives editing, running, and saving.
- **State lives in the pixels.** After simulation steps, `sim::write_state` recolors each wire region's pixels on/off, but only pixels that are still a wire of that region's color. So a stale circuit (live compile off) never overwrites an edit.
- **Two generation counters.** `img_gen` changes with any pixel change (re-upload the texture); `edit_gen` changes with user edits (the circuit may be stale). Live compile recompiles when `edit_gen` moves; shift and resize always recompile.
- **Stepping back.** Each `step()` first keeps (steps, image, edit_gen) in `run_back` (bounded to 64 MB; boards over 8 MB keep none). Wire state lives in the pixels, so going back is restoring the image and compiling it. An edit invalidates the kept states, and Back is off while the circuit is stale.
- **Watches.** `watches` holds one pixel per watched wire group; `step()` checks those groups after every iteration and pauses on the first change.
- **Cursor and moving.** One Cursor tool: a click selects a region (wires: their whole group); a drag that starts on the selection moves it with torus wrap, and a drag anywhere else pans. Shift+arrows nudge the selection, or the whole board if nothing is selected. Moves, cuts and deletes leave `doc::CLEAR` (transparent, which compiles to Empty) behind. With wrap-around shown, the copies around the board act as the board: selections may hang off the edge and wrap (at most the board's size), and clicks and drawing wrap onto it. Moves always recompile; a moved region stays selected as the pixels moved (`moved_xys`), even if it merged with a neighbor.
- **Floating layers.** `layer.rs`: moving or turning a selection (rectangle, region or inverted pixels) first lifts it into a `Layer`: its pixels, and the board without them (`base`). Each move draws `base` again and the layer on top, so what it passes over is not lost. A placed paste is the same kind of layer. `image` always shows the result, so saving, running and compiling need not know about layers. The layer stays afloat while `edit_gen` is the one it was drawn at and it is still what is selected (`layer_live`); a click off it or any other edit sets it down. If the circuit ran meanwhile, `Layer::sync` updates the states in both parts first. An undo step that moved a selection also keeps a `Held` (the selection and its layer), so undo gives it back still floating. Deleting a layer leaves `base`. Watches on a layer move with it; those under it stay (`under`).
- **Runs.** The first Play or Step snapshots the image (`run_start`); Reset restores it and recompiles. Loading another document ends the run.
- **Text.** New UI text goes in `locales/en-US/editor.ftl` with a `#` comment for translators saying where it appears, not in code. (In progress: most strings are still literals in code.)
- **Glyphs.** Only bundled fonts exist, and they have no symbol glyphs, so UI strings stay ASCII (plus × – …); a test enforces it, and icons are painted as shapes. `screenshot` (ignored test) renders the whole UI offscreen to `$RESO_SCREENSHOT` with egui_kittest.
- **Autosave.** eframe persistence: the PNG (base64) and a few settings, every 5 s, to localStorage on the web or the app's storage directory natively. Custom components are kept the same way, under their own key.
- **Placing.** A paste floats `paste_img`, not the clipboard itself: Paste copies the clipboard into it, and picking a component (click, or drag onto the board) puts the component there, so the clipboard is left alone.
