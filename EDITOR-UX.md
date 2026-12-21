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

**Done (2026-12-19):** File > Recent, 5 boards (`recent.rs`), capped at 1.5 MB of base64 in all; a board joins when you move away from it (open, example, new), not when it is autosaved.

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

**Partly done (2026-12-19):** the palette keys show their ASCII characters (& ^ + = for the nodes), so AND/XOR and Input/Output no longer read as wire pairs. Still open: the empty options box, and the cut-off last row at 1024×768.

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

**Done (2026-12-19):** Fill's Pixels / Region switch (Shift flips it per click), `doc::recolor_region` (a wire color keeps each pixel's on/off; anything else paints exactly), `sim::region_at`; compiles first if edits wait; Empty and decoration fall back to pixel fill; hover outline when zoomed in. Group recolor stays in the Selection panel.

Since regions are the unit of meaning, a modifier on Fill (or Cmd+click with the Cursor + palette color) to recolor a whole *region*, including the 8-connected diagonal neighbors that pixel fill misses. Recolor already exists for wire groups; this generalizes it to nodes and single wire regions.

### 12. Smaller things

**Done (2026-12-19):** all six (Esc in two steps, paste centered and nudged with arrows + Enter, ` for Empty and Shift+number for the secondary, Alt+click picks, [ ] say the size in the status bar, Ctrl+Y shown off the Mac). Long-press to pick on touch is still in TODOs.md.

- **Redo shortcut hint.** Tooltips say Shift+Z only; Cmd+Y also works (`handle_shortcuts`). Fine as is, but Windows users expect Ctrl+Y in the Edit menu.
- **Escape** clears every selection at once. Consider: first Esc cancels a paste or a drag in progress, second clears the selection.
- **Paste** follows the pointer but snaps to the pointer's top-left; place it centered on the pointer, and allow arrows to nudge it before placing.
- **Number keys 1…0** cover 10 of the 11 palette colors; Empty has none. Maybe `` ` `` or `0` for Empty and move Output, or Shift+number for the secondary color.
- **Eyedropper modifier.** Alt+click (and long-press on touch, already in the TODO) picks a color without switching tools. Most pixel editors do this; it saves a lot of B/I switching.
- **Brush size feedback.** `[`/`]` change the size with no visible change until the pointer moves; flash the footprint or the size in the status bar.

## P3: running

### 13. Run bar

**Done (2026-12-19):** Run N steps (field + Run beside Reset, 1 to 100000), speed presets on right-click of the speed field, and Back's tooltip gives the reason it is unavailable. (Typed speed and the measured rate were done earlier.)

- **Done (2026-12-18):** Live compile is a toggle button, and Compile is an icon button beside it (a 1 in a circular arrow, tooltip "Compile once"), enabled only while edits wait.
- ~~**Compile** is shown even with Live compile on, where it is always disabled. Hide it (and the checkbox's neighbor space) when Live is on; with Live off, its `Compile*` state is the useful signal.~~
- **Speed** is a log slider from 0.5 to 1000. Add preset clicks (1, 8, 60, max) or let the number box take typed input with steps/s, and show when the measured rate falls short of the set speed (the measured rate exists, but sits away from the slider).
- **Run to step N** / **run N steps**: a small field next to Step. Useful with the GIF export and for the "period" checks in `gen_basics.py`.
- **Back** is disabled with no explanation on big boards; a tooltip saying why ("Board too large to keep history") avoids it looking broken.

### 14. Watches

Watched groups have a ring on one pixel, which is easy to miss on big boards. List watches in the status bar on hover (or a small Watches popover) with "go to" for each, and allow watching "turns on" vs "turns off" separately. The message on trip could also select and center the group that tripped.

## P3: navigation

**Done (2026-12-19):** all four: status-bar zoom (- level +, the level cycles fit/1×/8×; View > Status bar > Zoom), Cmd+= / - / 0 (egui's own UI zoom turned off; `index.html` keeps the browser from zooming the page), Shift+wheel (egui already turns it sideways; now tested), and a minimap (View > Minimap, on by default).

- **Zoom controls you can see**: +/- buttons and the zoom level in the status bar (clicking it cycles fit / 1× / 8×). Today zoom is pinch or Ctrl+scroll only, and Fit/Actual pixels are in the View menu.
- **Keyboard zoom**: Cmd+= / Cmd+- / Cmd+0 (fit), as everywhere else. Check that the browser's own page zoom doesn't take them first.
- **Scroll to pan** on a mouse wheel pans vertically, which is right, but Shift+wheel should pan horizontally.
- **Minimap** for boards larger than the window, optional.

## P3: tools

**Done (2026-12-20):** Eraser (E; right button erases to a background color), Rect and Circle as one Shape tool (R; R again switches), the grid in pairs (Cursor-Select, Pencil-Eraser, Line-Shape, Fill-Pick, Flip-Rotate), Shift+F / Shift+R for Flip and Rotate (on hover only), and Board > Swap wire colors (instead of a "replace color" Fill mode).

Not done yet, in order of value:

- **Switch tool.** Click a wire group to turn it on or off, also while running: any wire becomes a button, for trying a latch or an adder without repainting. An ordinary edit (undoable, saved in the PNG). Worth having in the player too, where an embed you can poke is far more fun than one you only watch. Alt+click could watch the group, giving watches an obvious home (today they are a checkbox in the selection info).
- **Probe.** Hover outlines the whole region or wire group under the pointer, with its state and what it touches, in the status bar. Could be a hover mode of the Cursor instead (see 8). Also for the player.
- **Parts (stamps).** A few ready-made pieces to place like a paste (arrows, Enter): AND, XOR, NOT, a latch, and above all a wire crossing, whose rules (inputs in a straight line, isolated) are easy to get wrong. `examples/basics` has most of them. **Done** as the components panel (46dfc12), except the wire crossing.
- **Mirror drawing.** Drawing tools repeat each stroke across a vertical or horizontal axis. Low priority: less useful for circuits than for pixel art.
- Flip and Rotate are actions on the selection more than tools; if the grid needs room for Switch or Parts, they could move to a small row of buttons under the grid (they are already in the Board menu). **Done** differently: they act on what is in hand (paste, selection, board) with Shift+R / Shift+F (Alt: the other way) and a turn bar over the board; the tools are gone.

## P3: first run and discoverability

- The help window is a long two-column key list; the first lines a newcomer needs are the 4-step simulation story. Consider a one-time, dismissable "first run" card over the canvas: "This is a running circuit. Press Space. Click a wire with the Cursor to see what it connects to." (Wording for Lynn to write.)
- The Examples submenu could show thumbnails. **Done (2026-12-20)**, and in File > Recent too (`doc::thumbnail`, `doc::square`; one texture per board, made when the menu first opens).
- Tooltips on the palette could include the class's meaning in one line ("Input: collects adjacent wires"), not just its name and color code.

## Copy (Lynn's wording; noted, not changed)

Tool help texts mix styles: "Pencil: Draw resels", "Color picker", "Line tool, draws straight", "Rectangle draw. Shift: 1:1. Cmd/Ctrl: From center." Also "resels" appears in UI text only here, while everywhere else the UI says "pixels". A pass to make them one style would help translators too (`tool-*-help` in `editor.ftl`).

## Suggested order

(Written 2026-12-18; as of 2026-12-19 all of it is done but the rest of 4 and 5. Still open overall: 4, 5, 9, 14, first run, the copy pass.)

1. Confirm/undoable open (1), dirty marker (2): small, prevent real loss.
2. Shrink the help box and fix the thin panel (4, 5): small, fixes "Cursor does nothing" on common screens.
3. Outline instead of dim (7), hover region outline (8), node glyphs (6): medium, the biggest readability gain.
4. Wrapping fill (10), run bar cleanup (13), zoom controls: small each.
5. On-canvas selection card (4), step overlay (9), recent boards (3): larger.

## Aesthetics: tactile, 00s skeuomorphism with 20s manners

Requested 2026-12-19. The base is already there (`theme.rs`: gradients, gloss, engraved headings, insets, Nunito). What follows makes it feel like an *object*: a lit, physical instrument (a logic trainer, a breadboard kit) with depth and material, while keeping 20s rules: flat hit targets, contrast that passes WCAG AA, no texture under text, motion that is short and skippable, and the canvas left pure (pixels are the document; nothing decorative paints over them).

Guiding idea: **one light source** (top-left, warm), **three materials** (brushed panel, glossy keys, matte black glass for the canvas), **one accent** (the blue), and **the circuit's own colors as the only saturated light** in the window.

### A1. The canvas as a recessed glass screen (high impact, small; done 2026-12-19, its own commit)

Now: the board is a flat rectangle on a gray gradient with a 1px white border.
Proposal: sink it into the panel like an LCD in a bezel: a dark inset (2–3px inner shadow on top/left, a 1px highlight on bottom/right, like `theme::inset` but deeper), rounded 6px corners on the bezel, and a very faint diagonal sheen (white α 6–10, top-left to center) drawn *only in the bezel margin*, never over pixels. The gray canvas background becomes a darker "desk" with a subtle radial vignette so the board is the brightest thing.
Risk: none to the document; the sheen must stay off the board rect.

### A2. "On" wires glow (high impact, medium)

The simulation is the product, and on/off is the one state that matters. Paint a soft bloom (2–4 px, the wire's on color at α 40–60, blurred by stacking 3 expanding rounded rects) *under* the on-wire pixels in the zoomed view, clipped to the canvas. Off wires stay matte. At low zoom (cell < 6px) skip it. This reads as "lit filament" and makes stepping legible at a glance, which also helps proposal 9 (signal flow).
Toggle in View ("Glow"), default on; off in the player if it costs frames on large boards. Cost: one pass over on-wire cells; cache per step.

### A3. Transport bar as hardware keys (medium; done 2026-12-19, with the speed LCD from A4)

Play / Back / Step / Reset are the most-pressed controls and currently look like every other button. Give them their own material: a slightly taller, darker "piano key" row grouped in one segmented pill (shared border, inner dividers), Play becoming a lit key when running (green-ish LED dot in its top-left, or the accent with an inner glow). Pressing shifts the key 1px down and swaps gloss for an inner shadow (already half there via `BUTTON_DOWN`).
Speed: replace the bare slider + "8.0 steps/s" box with a small **knurled slider thumb** (vertical grip lines) on an inset track, and the readout in an inset "LCD" chip (A4).

### A4. LCD readouts for numbers that change (medium; done 2026-12-19)

"paused / step 6", the speed, and the status counters are live values. Put the step counter and speed in small inset chips with a dark (or pale green-gray, light theme) background and tabular digits; the label ("step") engraved above or beside. Keep Nunito (or add a bundled monospace for digits only); avoid a fake 7-segment font: it hurts readability and translation. Paused/running becomes a small LED (gray / green, with a 1px highlight) next to the counter, plus the word, so it does not rely on color.

### A5. Palette keys: colored caps, not chips on buttons (medium; done 2026-12-19)

Now: each palette button is a gray button with a small square chip and a text label. The colors are the most important thing in that panel and they are the smallest thing in it.
Proposal: make each class a **colored keycap**: the cap's gradient is the color itself (lightened top, darkened bottom, gloss on top), label text engraved in black or white by contrast, key hint in the corner. "off" and "on" of a wire sit as a pair, the on key with a faint glow (ties to A2). Selected = pressed in (inner shadow, 1px down) plus the accent ring, not just a blue fill, so the cap keeps its color. The custom-color circle (now a bare circle) fits right in as the round key at the end.
Check: text contrast on every cap (dark text on lime and orange, light on the dark purples and blues); a test can assert AA on each pair.

### A6. Primary / secondary as overlapping swatches (small; done 2026-12-19)

The two squares + "Swap" button read as two loose boxes. Use the paint-program convention: primary in front, secondary behind and offset down-right, both with a bevel and drop shadow, and a small curved double arrow at the corner as the swap control (keep X). Feels familiar and saves a row.

### A7. Panel material and grouping (small; done 2026-12-19, without the labels, since the side panel's headings were removed on purpose, and without the texture)

The side panel is one gradient with a few rules. Give it **grouped wells**: tools, colors, and the inspector each in a soft inset well (`theme::inset`, 6px radius) with an engraved small-caps label on the well's top edge (like the help window's "TOOLS" / "COLORS"). Optional very subtle brushed texture on the panel background (generated noise, α ≤ 4, never under text wells). Panel edge gets a 1px highlight + 1px shadow so it reads as a separate slab over the desk.

### A8. Tool buttons as a tool palette (small; done 2026-12-19)

The 2×5 tool grid is fine but text-heavy, and the key hints (V, M, B…) read as stray letters. Keep them, but make them engraved keycap glyphs (the `keycap` style from help, at small size) so they read as keys, not stray letters. Selected tool = pressed-in key with an inner shadow, the icon turning accent; consistent with A5.

### A9. Status bar as a meter strip (small; done 2026-12-19: the light shows on every new message, not only ones that matter)

The bottom bar mixes file name, counts and messages in one gray line. Split it into inset segments (file; wires/groups/nodes; watching; message), each a shallow well, with counts as tiny pill badges (wires 8 · on 4 with a lit dot). Messages that matter ("a watched wire turned on") get a brief amber LED blink in their segment, once.

### A10. Windows: sheets and HUDs (medium)

The help window is a light floating card; the 00s idiom is the **sheet** (slides from under the toolbar, attached to the window) for modal things (open, confirm discard, board size) and the dark translucent **HUD panel** for transient info (zoom level, on-canvas selection card from proposal 4, step overlay from 9). HUDs: dark glass α 85%, 1px light inner border, rounded 8, text white. Respect reduced motion: the sheet slide (≤ 150 ms) becomes a fade.

### A11. Title bar and identity (small)

"Reso" at top-left is plain bold text. Make it a tiny embossed nameplate: the logo (from `reso_logo.png`, pixel-scaled 2x) plus the wordmark in the heavy weight, engraved. The menu bar gets the same gradient as the toolbar so they read as one machined top plate, divided by a 1px highlight line.

### A12. Micro-interactions (small, everywhere; press and focus done 2026-12-19; hover tried and reverted: the blue tint and edge are easier to see)

- Press: 1px translate + gloss off + inner shadow (one shared helper for every button and key).
- Hover: gloss up a notch, not a color change.
- Focus (keyboard): a 2px accent ring with 1px white gap, always visible on keyboard focus (20s rule; the 00s did not do this).
- Toggle switches ("Live compile", "Watch") as a real **slide switch** with a recessed track and a glossy knob, or keep the lit toggle button: but one idiom, used for every on/off.
- Animations: 80–150 ms ease-out, none on canvas pixels.

### A13. Dark theme as "studio" not "inverted" (done 2026-12-19)

The dark theme is now the light one with values flipped. Make it its own material: graphite panels with a cooler top light, keys in smoked glass (darker gradient, stronger gloss line, crisper 1px top highlight), the canvas bezel nearly black. The glow (A2) does the most work here.

### A14. Player embed (done 2026-12-19)

The player bar is the same toolbar, smaller. Give the embed its own frame: the board in the glass bezel (A1) and the bar as a slim hardware strip (A3 keys, A4 counter) so an embedded circuit looks like a little device on someone's page.

### What to avoid

- Texture or noise under any text, and anything painted over board pixels (document fidelity).
- Fake materials that cost legibility: leather, felt, linen. Keep to glass, brushed metal, plastic keys.
- Color as the only signal (on/off, running/paused): pair with shape, glyph or word.
- Heavy shadows that blur at 1x; keep shadows 1–3px and test at 1x and 2x (`-touch` screenshots).
- New non-ASCII UI text (the font rule) for LED or arrow glyphs: paint them as shapes in `theme.rs` (like the icons).

### Suggested order (aesthetics)

1. A1 canvas bezel, A2 glow: the circuit itself looks alive; biggest change per line of code.
2. A5 palette keycaps, A6 swatches, A12 press/focus helper: the panel becomes tactile.
3. A3 transport keys, A4 LCD readouts, A9 status strip: the "instrument" feel.
4. A7 wells, A8, A11 nameplate, A13 dark theme pass, A14 player.
5. A10 sheets and HUDs, together with proposals 4 and 9.
