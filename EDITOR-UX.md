# Editor UX proposals

<!-- Claude-written: this whole file. Proposals, not decisions. -->

Proposals for `crates/reso-editor`, from reading `app.rs`, `editor.ftl` and `book/src/editor.md`, and from the offscreen screenshots (`RESO_SCREENSHOT=… cargo test -p reso-editor screenshot -- --ignored`: 1280×800 desktop, and 1024×768 at 2x with touch sizing). Grouped by priority; each has the problem, the proposal, and notes on cost or risk. Nothing here changes the decisions in TODOs.md ("It stays a pixel-art editor", "The document is the RGBA image").

## P1: losing work

### 1. New, Open, Examples and Open URL throw away the board without asking

**Done (2026-12-18):** opening is one undoable step (`History::push_doc` keeps the old image and name). The drop dialog stays; its note now says Undo brings the board back.

`set_image` clears undo (`history.clear()`), and autosave keeps a single slot, so one misclick in File > Examples loses the current circuit for good. Only a dropped PNG asks first (`dialog-drop`, added in f56d3ee).

- Track "changed since last save/open" (an `edit_gen` at save time is enough).
- When it has changed, ask before New/Open/Examples/Open URL, reusing the drop dialog ("Replace the current board? It has unsaved changes." Save / Replace / Cancel).
- Better still, make opening undoable: push the old image as one history step instead of clearing history. Then no dialog is needed at all for the common case, and the drop dialog could go too. Needs a size check against `history::MAX_BYTES`, and the name and watches restored with it.

### 2. No sign of unsaved changes

**Done (2026-12-18):** `*` after the name in the status bar and the window/tab title (`file_gen`; the flag survives autosave as `reso-editor/unsaved`). No `beforeunload` prompt.

There is no dirty marker anywhere. Proposal: a dot or `*` after the name in the status bar (`untitled* 24x19`), and in the window/tab title (`eframe` `ViewportCommand::Title`; on the web, `document.title`). On the web, also a `beforeunload` prompt only when changed and not yet autosaved (autosave already covers most of this, so maybe only the title).

### 3. Autosave is one slot

A crash-proof autosave that then gets overwritten by an example is worse than it looks. Keep the last few boards (e.g. 5, by name and time) in storage and offer them under File > Recent. Small boards are a few KB as PNG; cap by total bytes.

## P2: the side panel hides what matters

### 4. Selection and Nodes fall below the fold

**Partly done (2026-12-18):** the side panel headings and the primary color's description are gone, and the collapse/expand button is a tab on the panel's edge over the canvas. At 1280×800 the selection details now show; on an iPad the bottom palette rows are still cut off.

At 1280×800 the Selection section (class, group, watch, recolor) is scrolled out of view, so clicking a region with the Cursor seems to do nothing except dim the board. On an iPad (1024×768, touch sizing) even the Nodes palette (AND, XOR, Input, Output) is out of view: half of the palette needs a scroll to reach.

Options, cheapest first:
- Shrink the tool help box. It is fixed to the height of the longest help text (for no layout shift), which costs ~80 px on desktop and ~180 px on touch for one or two lines. Put the help in the tooltip and the status bar instead, or let it be one line with an ellipsis.
- Show the selection info on the canvas: a small floating card next to the selected region (class, group, on/off, Watch, Recolor). It appears where the user is looking, and frees the side panel. This is the bigger win.
- Or move Selection to the top of the panel's scroll area while something is selected.

### 5. The thin (icon) panel

- The empty white box under the tools (the tool-option inset with nothing in it) wastes a row; hide it when the tool has no options.
- The palette swatches come in pairs with no labels, so AND/XOR and Input/Output read like off/on pairs of two more wire colors. Small glyphs on the node swatches (`&`, `^`, `+`, `=`, the symbols the help already uses) would tell them apart.
- At 1024×768 the last row (Empty, other) is cut off above Undo/Redo.

## P2: reading the circuit

### 6. Glyphs on node pixels

**Done (2026-12-19):** per pixel in view, at zoom ≥ 14, as cached text galleys (`paint_glyphs`); View > Node symbols.

Performance: draw glyphs only at zoom ≥ ~12 and only for visible pixels, so the count is bounded by the screen, not the board: 1920×1080 / 12² ≈ 14k glyphs at most, even for a board that is all one-pixel node regions (a checkerboard). As vector shapes that is ~40k segments to tessellate per frame (several ms); instead, draw each class's glyph from a small pre-rendered atlas texture as one textured quad per pixel (one mesh, ~56k vertices, well under 1 ms). Node classes don't change while running, so the mesh can be kept until the view, the zoom or the compile changes.

Input (dark purple) and Output (bright purple) differ only in brightness, exactly as off/on wires do, and AND/XOR are two greens. At zoom ≥ ~12 px, draw the help's symbols (`+ & ^ =`) faintly over node pixels (one per region at its center, or per pixel on a sparse pattern). It also helps color-blind users, for whom orange/lime and the purples are the hardest pairs. View menu toggle, on by default. Drawn only in the editor, never written to the image.

### 7. Selection dimming looks like "off"

**Done (2026-12-19):** `outline.rs`, as planned below (edges capped at 400k kept, 20k drawn; texture fallback).

Performance: the worst case is a wire checkerboard. Wires are 8-connected, so it is a single region with half the board's pixels, each with 4 exposed edges: 2·W·H edges, 2M at 1024². Drawing those as egui line segments every frame is too slow. Plan:
- Compute the boundary once per selection change, O(region size), as the dimming mask is built today (also O(board) once).
- At low zoom (< ~6 px per pixel), bake it into the selection texture instead: tint the region's border pixels, leave everything else clear. One textured quad per frame, the same cost as today's mask.
- At high zoom, draw crisp edges as segments, but only those in view, and fall back to the texture past a cap (e.g. 20k visible edges).

A selected region is shown by darkening everything else (`Rgba(0,0,0,150)` mask). In Reso, darker means off, so while a region is selected every on wire elsewhere looks off, and a running circuit looks frozen. Proposal: an outline around the selected region (marching ants or a 1–2 px contrasting stroke along its boundary) and keep the rest at full color, or dim with a gray wash that desaturates rather than darkens.

### 8. Hover shows the region, not just the pixel

**Done (2026-12-19):** Cursor only, zoom ≥ 6, cached by (compile, region or group); no texture fallback.

Performance: the lookup is O(1) (the region map is compiled). The outline costs the same as in 7, but it changes as the pointer moves. Cache it by region id, so it is rebuilt only when the pointer crosses into another region, and draw it only at zoom ≥ ~6 with view culling. At low zoom, a full-board mask texture re-uploaded on every region change is too costly for big boards (16 MB at 2048²), so skip the hover outline there: the status bar already names the pixel.

The status bar names the pixel under the pointer. With the Cursor (and maybe all tools, with a modifier) also outline the region or wire group under the pointer, so it is clear what a click would select, and what is connected to what: the main question when debugging a circuit (8-connected wires vs 4-connected nodes is the classic surprise). Cheap: the region map is already compiled.

### 9. Show signal flow when stepping

When paused, an optional overlay of the last step: which wires changed this step (a brief pulse or outline). Makes Step and Back much more informative for learning how a circuit works. Needs `iterate()` to report changed groups, which the "Faster drawing of big boards" TODO wants anyway.

## P3: editing

### 10. Fill does not wrap

**Done (2026-12-18):** `flood_fill` wraps; "(Does not wrap!)" is gone from the help text.

The help says "(Does not wrap!)": everything else respects the torus (move, nudge, flip, rotate, draw past the edge with wrap shown). Make `flood_fill` wrap, like region labeling does. Then the warning can go from the help text.

### 11. Fill by region

Since regions are the unit of meaning, a modifier on Fill (or Cmd+click with the Cursor + palette color) to recolor a whole *region*, including the 8-connected diagonal neighbors that pixel fill misses. Recolor already exists for wire groups; this generalizes it to nodes and single wire regions.

### 12. Smaller things

- **Redo shortcut hint.** Tooltips say Shift+Z only; Cmd+Y also works (`handle_shortcuts`). Fine as is, but Windows users expect Ctrl+Y in the Edit menu.
- **Escape** clears every selection at once. Consider: first Esc cancels a paste or a drag in progress, second clears the selection.
- **Paste** follows the pointer but snaps to the pointer's top-left; place it centered on the pointer, and allow arrows to nudge it before placing.
- **Number keys 1…0** cover 10 of the 11 palette colors; Empty has none. Maybe `` ` `` or `0` for Empty and move Output, or Shift+number for the secondary color.
- **Eyedropper modifier.** Alt+click (and long-press on touch, already in the TODO) picks a color without switching tools. Most pixel editors do this; it saves a lot of B/I switching.
- **Brush size feedback.** `[`/`]` change the size with no visible change until the pointer moves; flash the footprint or the size in the status bar.

## P3: running

### 13. Run bar

- **Done (2026-12-18):** Live compile is a toggle button, and Compile is an icon button beside it (a 1 in a circular arrow, tooltip "Compile once"), enabled only while edits wait.
- ~~**Compile** is shown even with Live compile on, where it is always disabled. Hide it (and the checkbox's neighbor space) when Live is on; with Live off, its `Compile*` state is the useful signal.~~
- **Speed** is a log slider from 0.5 to 1000. Add preset clicks (1, 8, 60, max) or let the number box take typed input with steps/s, and show when the measured rate falls short of the set speed (the measured rate exists, but sits away from the slider).
- **Run to step N** / **run N steps**: a small field next to Step. Useful with the GIF export and for the "period" checks in `gen_basics.py`.
- **Back** is disabled with no explanation on big boards; a tooltip saying why ("Board too large to keep history") avoids it looking broken.

### 14. Watches

Watched groups have a ring on one pixel, which is easy to miss on big boards. List watches in the status bar on hover (or a small Watches popover) with "go to" for each, and allow watching "turns on" vs "turns off" separately. The message on trip could also select and center the group that tripped.

## P3: navigation

- **Zoom controls you can see**: +/- buttons and the zoom level in the status bar (clicking it cycles fit / 1× / 8×). Today zoom is pinch or Ctrl+scroll only, and Fit/Actual pixels are in the View menu.
- **Keyboard zoom**: Cmd+= / Cmd+- / Cmd+0 (fit), as everywhere else. Check that the browser's own page zoom doesn't take them first.
- **Scroll to pan** on a mouse wheel pans vertically, which is right, but Shift+wheel should pan horizontally.
- **Minimap** for boards larger than the window, optional.

## P3: first run and discoverability

- The help window is a long two-column key list; the first lines a newcomer needs are the 4-step simulation story. Consider a one-time, dismissable "first run" card over the canvas: "This is a running circuit. Press Space. Click a wire with the Cursor to see what it connects to." (Wording for Lynn to write.)
- The Examples submenu could show thumbnails.
- Tooltips on the palette could include the class's meaning in one line ("Input: collects adjacent wires"), not just its name and color code.

## Copy (Lynn's wording; noted, not changed)

Tool help texts mix styles: "Pencil: Draw resels", "Color picker", "Line tool, draws straight", "Rectangle draw. Shift: 1:1. Cmd/Ctrl: From center." Also "resels" appears in UI text only here, while everywhere else the UI says "pixels". A pass to make them one style would help translators too (`tool-*-help` in `editor.ftl`).

## Suggested order

1. Confirm/undoable open (1), dirty marker (2): small, prevent real loss.
2. Shrink the help box and fix the thin panel (4, 5): small, fixes "Cursor does nothing" on common screens.
3. Outline instead of dim (7), hover region outline (8), node glyphs (6): medium, the biggest readability gain.
4. Wrapping fill (10), run bar cleanup (13), zoom controls: small each.
5. On-canvas selection card (4), step overlay (9), recent boards (3): larger.
