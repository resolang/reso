

# New TODOs - Major features planned

## v0.1.0

Reso v0.1.0 has one major new features, **wire crossings**. Wires of same or different colors can cross over one another.

Currently, wires can only cross if they are of different colors by taking advantage of wire diagonal continuity:

```
  O
  OS
SSSOS
  O
  O
```

Wires of the same color incur a time delay by using input-output gates.

With v0.1.0, **wires of the same color can cross gaps** using an **input** node (+) not connected to other nodes.

For example, this makes for two separate orange wires, one running vertically and another horizontally:

```
  O
  +
O+++O
  +
  O
```

(Note: `OO+OO` with `O` directly above and below the `+` does *not* work for same-color wires; the `O`s touch diagonally at the corners of the `+`, so they're already one 8-connected region.)

This new crossing feature also allows different colors to cross each other, such as

```
  O
  O
SS+SS
  O
  O
```

Wire resels adjacent to input resels will look for orthogonal wires up to 255 resels orthogonally, provided (1) there is an uninterrupted span of input resels in that direction, and (2) no output or logic node is connected to the input region.

**Status: implemented** in `src/wiregroup.rs` (wire groups via union-find; regions are unchanged, and linked wires share state in `ResoCircuit`). Rules are documented in ARCHITECTURE.md ("Wire crossings") and `book/src/crossings.md`. Decided: straight lines only; any colors link; span limit `MAX_CROSSING_SPAN = 255`; torus wraps; mixed on/off group starts on.

Done for 0.1.0: version set to 0.1.0; example images in `book/src/images/` (used by `book/src/crossings.md`). Released 2026-12-08: `v0.1.0` tagged on `main` (cargo-dist builds the GitHub Release), and `reso` and `reso-cli` 0.1.0 published to crates.io. The site (resolang.dev) is deployed by hand with `website/deploy.sh`. README.md is already written for the release: it says `cargo install reso-cli`, and its images are absolute URLs on `main` (for crates.io, where `crates/reso` uses it as its readme), so they show only once `main` has them. Images are regenerated with `cargo test -p reso-editor --release --lib readme_images -- --ignored`.

For example, these five orange wires cross over these input resels.

```
  O O O
  O O O
  +++++++
OO+++++++OO
  +++++++
OO+++++++OO
  +++++++
  O O O
  O O O
```



## Reso GUI (editor)

A dedicated pixel-art editor for Reso, for editing, compiling, and running circuits. Written in Rust with egui/eframe. It runs on desktop (native) and in the browser (wasm); it is deployed with the website, at resolang.dev, and runs client-side (locally with `trunk serve`).

Decisions:

- **Repo layout.** Cargo workspace: `crates/reso` (engine library, wasm-compatible, no clap), `crates/reso-cli` (the `reso` binary), `crates/reso-editor` (the editor).
- **It stays a pixel-art editor.** Moving a selection moves pixels (the Cursor tool drags a selected region or rectangle, wrapping on the torus); nothing is rerouted. No auto-routing that generates wire/input resels, and no moves that keep connections. (Shelved; see "Later" below.)
- **The document is the RGBA image.** Pixels outside the palette are decoration and survive load, edit, simulate, and save (like comments in a text editor). The Resel grid is derived from the image.
- **Region selection.** Click to select a region (node), or a whole wire group (wires linked through crossings). Selection is highlighted and described (class, region, group, state). A selected wire group can be recolored (orange/sapphire/lime, keeping on/off).
- **Torus shift.** The image can be shifted left/right/up/down, wrapping around.
- **Running.** Play, pause, single step, speed. Edits while running: write state back into the pixels, apply the edit, recompile. With live-compile off, edits wait until Compile or Reset. **Reset** returns to the image as it was when the run started.
- **First version:** pencil, line, rectangle, fill, eyedropper, rectangle select (copy/cut/paste/delete), region/group select; undo/redo; torus shift; board resize; play/pause/step/speed; PNG load/save (file dialog, drag-and-drop); GIF export (via the engine's `animate`); autosave (localStorage on web, app storage on desktop).

**Status: first version implemented**, plus: open from URL (`?src=`), a Cursor tool (click selects a region, drag moves the selection with torus wrap or pans), grouped palette, dark theme (follows the OS), Board > Tile, measured steps/s, step back (`,`), watched wires that pause the run, share links, and `reso-player`, a simulator-only build for embedding.

Code is in `crates/reso-editor` (branch `editor`). See ARCHITECTURE.md "Editor"; the user guide is `book/src/editor.md`.

Later (planned, not in the first version):

- **Incremental recompile.** Today every edit recompiles the whole board, O(pixels). Plan: recompile only regions touched by an edit, plus their neighbors and any wire groups that pass through changed input regions; fall back to full recompile when a region merge/split is ambiguous. Needs a benchmark board (CPU-scale) first, to know whether this is worth it.
- **Touch and mobile.** Pinch-zoom and two-finger pan; long-press for the eyedropper; a bigger toolbar. egui handles touch input, so this is mostly layout and gestures.
- **Multi-touch: pick a tool or color with one hand while drawing with the other** (e.g. left thumb on the tools, right hand drawing with the Pencil). Doesn't work today: egui follows one pointer, and eframe's web runner makes the first finger the mouse (`primary_touch_pos` in eframe 0.38). Each later finger sends only a raw `Event::Touch`, plus a mouse press at the *first* finger's position, so a thumb tap on a tool button lands under the pencil. Also, `gesture.rs` treats any two fingers down as a possible undo/redo tap and makes the canvas ignore the pointer, so the stroke stops. Plan, in the editor (no egui fork): record the side panel's tool and palette button rects each frame; a quick second-finger tap (short, not moved) inside one picks that tool or color, while the first finger keeps drawing; only fingers that land on the canvas count toward two/three-finger taps; briefly highlight the tapped button, since egui won't show it pressed. Sliders, menus and text fields stay single-pointer. Works natively too (egui-winit reports touches the same way). Test with `finger_tap`-style events in `app.rs`, then on an iPad.
- **Custom palettes.** Engine: make the palette a value (`Palette` struct) instead of `const` tables, passed into `ReselBoard::from`. Editor: palette picker, and save the palette alongside the image (PNG text chunk). Old TODO.
- ~~**Share by URL.**~~ Done for small boards: File > Copy share link puts the PNG as base64url in the fragment (`#png=`, at most `io::SHARE_MAX` chars); bigger boards are told to share the file. The player reads it too.
- **Faster drawing of big boards.** Each frame of a run writes every wire's state back into the image (`sim::write_state`) and re-uploads the whole texture, so large boards are slow in the browser. Plan: track which wire groups changed in `iterate()`, write only their pixels, and upload only the dirty rows or tiles of the texture. Measure first with a large board, in the browser, to see whether rendering or `iterate()` dominates.
- **Reloading a `?src=` link reopens the original over your edits.** The edited board goes to File > Recent, if it fits. Share links (`#png=`) don't, as they are dropped from the address once read (`io::clear_fragment`). `src` could be dropped the same way once the board loads, but then the address no longer points to the circuit.
- **Select-and-move with auto-generated crossings.** Shelved, see above.

## New website

A new website for Reso, featuring a logo which can be directly edited, and examples such as adders, calculators, and CPUs

**Status: first version** in `website/` (one page; `website/build.sh` builds it into `site/` with the editor at `editor/` and the player at `player/`; try it with `python3 -m http.server -d site`). The logo runs live in the player, with "Edit the logo" opening it in the editor; without scripts the GIFs show. "How does it work?" is a popover (HTML only) with circuit execution, the palette and crossings. Not deployed.

- **For Lynn: replace the Claude-written text.** Every sentence on the site that isn't from the README or the book is marked `<!-- Claude-written -->` in `website/index.html` (`grep -n Claude-written website/index.html`): the "Edit the logo" button, the seven-segment caption and the seven basic-example captions. The README's second paragraph ("A Reso program is an image...") and the editor sections of README.md and `book/src/editor.md` are Claude-written too.
  > I am 'AI upskilling' but I'll take a bullet before I server slop prose to people. -- Lynn
- Examples to add: adders, calculators, CPUs. (Done: a hex counter on a seven-segment display, `examples/seven_segment/`; an oscillator, OR/AND/XOR gates, a half adder, a latch and a full adder, `examples/basics/`.) Each is a `<figure>` in `.examples` (a grid) in `website/index.html`, with its circuit and GIF added to `website/build.sh`.


## New logo

**Status: proposal** in `logo/`, not used anywhere yet. One closed three-wire track writes "reso" and crosses itself in the e and the o; taps drive the three diamonds through XOR, OR and AND. `logo/gen_logo.py` draws it, simulates it and writes the PNGs and GIFs, with and without "v0.1.1" (`--check` only checks). Remaining: Lynn's go-ahead or changes (weak spots: the r runs into the e; busy below about 200 px wide); then replace `reso_logo.png` and its GIFs, with a layout check of the README and website (about 3:1, the current logo is 2:1), the editor's embedded copy, and an engine test that pins it.

## Toward an 8-bit CPU

The goal: new circuits, with elements, building up to a full 8-bit CPU with RAM. "Elements" are reusable components in the editor's panel. Done (`datapath.rs`): register (1, 4 and 8 bits), bus gate and selector (4 and 8 bits), bus crossing, adder/subtractor, 16-byte RAM, program counter with jump (4 and 8 bits), 4-to-16 decoder, zero test, 32-step clock, the same with a stop and a second pulse to move on, 4-phase sequencer, logic unit, shifter, instruction register, flags register (zero and carry), byte display (two hex digits); a test joins two registers and the adder into an accumulator. **The computer is done (2026-12-22)**: Ben Eater's, with his instruction codes, his microcode in the control unit, and 16 bytes of RAM (`computer.rs`; on the website as `computer.html`). Codes 9 to 13 are free: AND, OR, XOR and the two shifts could go there. Input from the user is not needed yet; see "Ports" below. Existing pieces: `examples/basics/` (gates, half and full adder, latch), `examples/seven_segment/` (a counter and hex decoder), and the editor's components panel.

## CHIP-8

Lynn's next goal after Ben Eater's computer (asked for 2026-12-22): a machine that runs CHIP-8 programs. Written by Claude, not yet reviewed.

**What each part of CHIP-8 needs**

| CHIP-8 | In Reso | State |
| --- | --- | --- |
| Screen, 64 × 32, drawn by XOR, VF = a pixel was turned off | `screen(64, 32)`: one row per pulse, with a hit output | **done** |
| Delay and sound timers, 60 per second | `timer(8)`, twice; its "not zero" output is the sound | **done**; the tick comes from a slow clock |
| Random byte (`CXNN`) | `random()`, then AND in the logic unit | **done** |
| V0 to VF, 16 × 8 bits | `ram()`, as it is: Vx goes to register A in one phase, Vy to B in the next, and VF is written in a phase of its own | have it |
| ALU: add, subtract both ways, AND, OR, XOR, shifts | `add_sub`, `logic_unit`, `shifter`; for `8XY7`, load A and B the other way around | have it |
| Program counter, 12 bits | `counter(12)`; a skip is two more pulses | to test at 12 bits |
| I, 12 bits, and I + Vx | `register(12)`, `add_sub(12)`; or `counter(12)`, to step through sprites | to test at 12 bits |
| Stack, 16 × 12 bits | the RAM, 12 bits wide, and a 4-bit counter that also counts down | to build |
| Moving a sprite's byte to column Vx | 8 bits in, 64 out: a barrel shifter with six stages | to build, the largest part left in the datapath |
| Memory, 4096 bytes | `rom` for the program and the digits, and a small RAM | ROM **done**; RAM of more than 16 bytes to build |
| `FX33`, a byte to three decimal digits | a circuit of its own, or subtracting 100 and 10 in the microcode | to build |
| Instructions: 35, two bytes each | a control unit as Ben Eater's (a table of terms), with more phases and a loop for `DXYN` | to build, last |
| Keypad, 16 keys | 16 wires, and an encoder for `FX0A` | needs input: see "Ports" |

**Memory: a ROM for the program, and little RAM** (Lynn's choice, 2026-12-23). Speed decides it. Measured on Lynn's Mac (release build, one circuit alone, 2026-12-23):

| Board | Steps per second |
| --- | --- |
| The 8-bit computer (with its small display) | 39,000 |
| `screen(64, 32)` | 11,000 |
| 256 bytes of RAM | 6,700 |
| 2 KB of RAM | 680 |
| `rom`, 256 bytes | 46,000 |
| `rom`, 1 KB | 15,000 |
| `rom`, 4 KB | 4,200 |

`rom(bytes)` is **done** (32 to 4096 bytes; `--example rom` draws a program from a file, at address 200). Programs that change their own code will not run. RAM is needed for what programs write (`FX33`, `FX55`): 256 bytes or less, at the addresses above the program; how to split the addresses is to be decided with the control unit. With 1 KB of ROM, the screen and little RAM, at about 256 steps per instruction (a guess: 8 phases of 32), expect some 10 to 20 instructions per second; CHIP-8 programs expect some 500. See "A faster engine".

**Ports** (on hold) would come in at two places: the keypad, and the sound. Loading programs could use one too, but they can also be drawn into the picture, as in the 8-bit computer.

**Next:** the 12-bit stack and its counter; the sprite shifter; then a board that draws a sprite anywhere on the 64 × 32 screen (`boards.rs` "sprite" draws one from ROM on 8 × 8, at a fixed place).

## A faster engine

For later (Lynn, 2026-12-23: after the ROM). `iterate()` computes every region at every step, but in a large board nearly all of them do not change: a memory is idle but for one word. An engine that only recomputes what a change can reach (a list of the wires that changed, then the inputs beside them, and so on) would help every large board, most of all memories. The result must stay exactly the same: test it against the present engine, step by step, on all example boards and on random ones. Boards where most wires change at every step must not become slower. Speeds to compare with are in "CHIP-8".

## Ports: a byte in one pixel, for talking to other programs

For later. Lynn's idea (2026-12-22): a new palette color that spans the values 0 to 255, can be split into bits and joined from them (demux, mux), and works like GPIO pins, both input and output. Outside programs connect to it, or plugins in the editor. Open question: how to index the ports and their bits, maybe by an orientation mark as in a QR code.

A proposal from Claude, not decided:

- **The value is the color.** A port is a region whose pixels are `(32, v, v)`: v is its byte, so it glows brighter as the number grows, as a wire does when on. No color of the RESO-48 palette has 32 in it, so nothing drawn from it changes meaning; decoration in other colors might (the gray `(32, 32, 32)` would be a port holding 32). (Plain cyan would not do: `(0, v, v)` is black at 0, and the hues beside it run into XOR and sapphire.)
- **The index is a color too.** One pixel `(i, 16, i)` in the port's corner names it port i, 0 to 255. It is a number that can be read from the picture, survives moving, copying and turning, and needs no pattern to decode. Two ports with one index: an error shown in the editor, or the same port twice (to decide).
- **That pixel is also the orientation mark.** The bits are the input and output pixels along the port's edge, counted away from the index pixel, bit 0 nearest. Counting by distance from a corner gives the same order after any turn or flip, which clockwise order would not.
- **Direction needs nothing new.** An output region (`=`) touching the port reads a bit out of it; an input region (`+`) touching it writes a bit in. The byte is what the circuit writes OR what the outside writes, like any wire with two outputs.
- **Outside.** The engine offers only `ports()`, `read_port(i)` and `write_port(i, byte)`, applied between steps, so it stays free of I/O and works on the web. The CLI could then map ports to stdin and stdout, and the editor to plugins (keyboard, screen, a file).
- **To settle:** how a bit wider than a pixel is counted (by region, not by pixel), regions of the port's color that differ in value (the region rule for wires takes any that is on; here perhaps the highest), and how a program knows a byte is new (a strobe bit, or a second port).

## Translations (editor and player)

The editor and player interface in other languages, especially Chinese. Interface text goes in Fluent files (`crates/reso-editor/locales/<lang>/*.ftl`; `en-US` is the source), looked up with `tr`/`tr!` (`src/i18n.rs`). The book is not part of this yet.

1. **Set up Fluent.** Status: started on branch `i18n`. Done: `fluent-templates` loader (compiled in, works on web and `file://`), `en-US/editor.ftl` with translator comments, `tr`/`tr!`, tests (ids used in code exist in English; translations add no ids). All interface text of the editor and player is in `editor.ftl` (one file by choice), including status messages, errors, pixel names and the help window; in tests, a missing message or argument fails at once. Remaining: pick the language at startup (browser `navigator.languages` on the web, OS locale natively) with a language menu that is saved in settings.
2. **A warning that translations are 100% LLM-translated**, shown in the interface whenever a language other than English is chosen.
3. **Translations for major languages, especially Chinese.** Needs a bundled font with CJK glyphs (egui's fonts and Nunito have none; several MB, so maybe loaded only when the language is chosen) and a change to the ASCII-only glyph test in `app.rs`, which today also checks `en-US/editor.ftl`.

## Offline editor (home-screen app)

The editor installs as a home-screen app (`manifest.webmanifest`), but still needs the network to start. Next: a service worker that caches the page, JS, wasm and fonts (not the base64 `_bg.wasm.js`, which only `file://` uses), with a cache versioned per build (e.g. stamped by `website/build.sh`) so a deploy reaches installed apps on their next start instead of serving the old version forever.

## v3

v3 will extend Reso to 3D, with a voxel editor, with intricate 'Minecraft' scale editing as well as largescale voxel editing. Still to be planned.



## Apps for macOS, iOS, and Linux



# Old TODOs - Ignore for now

Publishing:
- resolang.dev
  - custom theme
  - logo in title
  - custom favicon
  - new logo
- Documentation
  - markdownbook
  - Getting started
  - Example circuits
  - Component library spritesheet
  

Features and implementation:
- Run code through a linter
- Direct-to-gif output
- Custom palettes
- Better ascii support
- Move to `Grid<>` from `Vec<Vec<>>`
- New logo
- Consistency with concepts. (Region/node/element. Element 'class/order', wire 'color'.)
- ResoCircuit serialize/deserialize

Tooling:
- Circuit viewer, simulation controller
- WASM drag-and-drop simulator
- IPC
- ResoCircuit debugger / analyzer / anatomizer tool
- Circuit live editor

New element types:
- GPIO wire,
- Bus (Cyan range, 256 values)
