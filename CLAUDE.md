# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What this is

Reso compiles pixel-art images into logic circuits and simulates them. Cargo workspace (MSRV-aware resolver, `rust-version` 1.95):

- `crates/reso` — engine library (deps: `image` with png+gif only; must keep building for `wasm32-unknown-unknown`, so no clap/fs-only deps).
- `crates/reso-cli` — the `reso` binary (package `reso-cli`; `cargo install reso-cli`).
- `crates/reso-editor` — library + two egui/eframe apps, native and web (`trunk`): `reso-editor` (index.html) and `reso-player` (player.html, embeddable simulator). Not published to crates.io (`publish = false`); the web builds are deployed with the website. Web builds work from any folder and from `file://`: `Trunk.toml` sets a relative `public_url` and runs `static_page.py` after each build, which swaps trunk's ES-module loader for plain scripts (JS built with `data-bindgen-target="no-modules"`) and adds `<name>_bg.wasm.js`, the wasm as base64, used only on `file://`. The editor is also a home-screen app: `manifest.webmanifest` and `assets/icons/` (made from `reso_logo.png` by `gen_icons.py`; `--check` verifies them); no service worker yet (offline support is planned).
- `website/` — the static website (one page, no framework); `website/build.sh` assembles it with the editor, the player and the book (`mdbook`) into `site/` (it only deletes a folder holding its `.reso-website-build` marker). `website/deploy.sh [--dry-run]` builds and rsyncs `site/` to resolang.dev (`lynn@face:caddyroot/resolang_dev/public/`, the folder Caddy serves) with `--delete`, listing the changes, without asking (`--dry-run` only shows them). `palette.html` and `palette-reserved.html` offer the RESO-12 and RESO-48 palette files from `book/src/palettes/`, made by `website/gen_palettes.py` (`--check` verifies them; the RESO-12 files match Lospec's byte for byte). The background (`background-*`: a still tile with the signals on top) is a working circuit made by `website/gen_background.py` (`--check` re-simulates it with the CLI). `website/gen_media.py` (`--check`) makes the small copies the site loads: `website/images/*.webp` from the example GIFs, and `crates/reso-editor/assets/fonts/web/*.woff2` from the fonts; run it after changing a GIF. `examples.html` shows how to connect the editor's components; its boards are drawn by `crates/reso-editor/src/boards.rs` (after changing a component or a board: `cargo run -p reso-editor --example boards`; a test fails while the files in `examples/components/` are old). `computer.html`, linked from it, shows Ben Eater's 8-bit computer (`src/computer.rs`), drawn by the same command. The plan for a CHIP-8 machine is in TODOs.md. `cargo run -p reso-editor --example rom -- <file> <out.png> [address in hex]` draws a file as a ROM. Wording on it is Lynn's: reuse text from README/book, and mark any new sentence `<!-- Claude-written -->`.

Version 0.1.0, the first release milestone (wire crossings, `wiregroup.rs`, and the editor); it follows 0.0.7, and was briefly tagged v2.0.0 by mistake (tag deleted). Version 0.1.1 (2026-12-20) followed, mostly editor improvements. Changes on `dev` since then roll into the next version: record each user-visible change in `CHANGELOG.md` under a new "(unreleased)" heading at the top. `main` is the release branch; all work happens on `dev` (which has `editor`, `i18n` and `v2` merged in; Lynn is the only one making changes).

## Commands

```sh
cargo build                     # default members: reso + reso-cli (not the editor)
cargo test --workspace          # all unit tests (inline `#[cfg(test)]` modules) incl. editor
cargo test <name>               # single test, e.g. `cargo test region`
cargo run --release -- --input reso_logo.png --output out_ --numiter 16 --verbose
cargo run -p reso-editor --release                 # editor, native
(cd crates/reso-editor && trunk serve --release)   # editor, web, http://127.0.0.1:8080
(cd crates/reso-editor && trunk serve player.html --release --port 8081)  # player, web; /embed-example.html
```

CLI flags are clap `--input`/`-i`, `--output`/`-o` (filename prefix; optional), `--numiter`/`-n`, `--verbose`/`-v`, `--gif`/`-g`, `--gif-delay`, `--gif-scale`. Long flags take two dashes: a single-dash `-input` does not parse (clap reads it as `-i nput`). Release is via `cargo-dist` on version tags (`.github/workflows/release.yml`). No lint config beyond default `cargo clippy`; `cargo doc -p reso --no-deps` is warning-free (put lists like `[1,2]` and types like `Vec<Resel>` in backticks or ```` ```text ```` blocks in doc comments).

Engine tests load fixture PNGs from `crates/reso/src/testing/` via paths relative to the crate root (`./src/testing/...`; cargo runs tests from the crate dir). The editor embeds some of them, and `reso_logo.png` from the repo root, with `include_bytes!`. Editor UI tests drive `EditorApp::show` headlessly (`app.rs` `tests` module). Contributing rules (CONTRIBUTING.md): commit messages use `<type>: <description>` conventional-commit style; tests are expected for changes.

## Architecture

Engine (`crates/reso/src`). Compilation pipeline, one module per stage, each depending on the previous (`ARCHITECTURE.md` has diagrams and pseudocode):

1. `resel.rs` — `Resel` enum (a "pixel class"): 6 wire variants (orange/sapphire/lime × on/off), `And`, `Xor`, `Input`, `Output`, `Empty`. Maps RGB palette colors → Resel (any unrecognized color → `Empty`). Palette is documented in `book/src/palette.md`.
2. `reselboard.rs` — `ReselBoard`, a `Vec<Vec<Resel>>` grid built from an image.
3. `regionmap.rs` — connected-component labeling into regions (graph nodes). Quirks that matter: on/off wires of the same color are the *same* region (use `resel.same(..)`, not `==`), and a wire region with any on resel is on; wire regions are 8-connected, all others 4-connected; region index 0 is reserved for `Empty`, so real regions start at 1. Keeps per-class region index lists.
4. `incidencemap.rs` — adjacency between regions (the graph edges).
4b. `wiregroup.rs` — wire crossings (new in 0.1.0): union-find groups of wire regions linked in a straight line through an isolated input region (no adjacent output/logic), up to `MAX_CROSSING_SPAN` (255) input pixels. Any colors link. Regions are unchanged; `ResoCircuit` ORs `wire_state` over each group (at init and end of each `iterate()`).
5. `resocircuit.rs` — `ResoCircuit` (built via `From<ReselBoard>`; owns `rb`, `rm`, `im`, `wg`), `iterate()` runs one step, `update_pixels()`/`get_image()` render state back to an image. The board is a 2D torus (edges wrap).
6. `animate.rs` — `GifRecorder` (streams frames, exact palette, `scale` nearest-neighbor upscale, infinite loop) and `simulate_to_gif()`.
7. `reso-cli/src/main.rs` — clap CLI; loops `iterate()` `numiter` times and saves each frame as `<output><zero-padded step>.png` and/or into `--gif <file>` (frame 0 = input image; `--gif-delay` ms, `--gif-scale`).

`crates/reso/src/testing/demo_all_features.png` is the showcase circuit (3-phase ring → half adder → wide crossing); `test_demo_all_features` pins its behavior, so update both together. Likewise `test_seven_segment_counts_in_hex` pins `examples/seven_segment/seven_segment.png`, which `gen_seven_segment.py` generates (`--check` re-simulates it with the CLI); regenerate the PNG and GIF and update the test's probe pixels together. `test_basic_examples` pins `examples/basics/*.png` the same way (`gen_basics.py --check`; GIFs: `reso -i <name>.png --gif <name>.gif --gif-scale 16 --gif-delay 400 -n <period - 1>`, which loops seamlessly; the period is 2 for the oscillator, 4 for the gates and half adder, 8 for `latch` and `full_adder`). `test_life_tile_all_neighborhoods` and `test_life_glider` pin `examples/life/life_tile.png` and `life_glider_7x13.png` (`gen_life.py --check --gif`; the tile is ASCII art in the script, 6 steps per generation). `examples/loading/` has loading indicators (`gen_loading.py` makes the PNGs and GIFs, and stops if a circuit does not repeat); the editor's and player's loading pages show its `barber.gif`.

Simulation step semantics (order matters): input nodes collect states of adjacent wires → AND/XOR logic nodes compute one bool from adjacent inputs → output nodes OR together all adjacent input and logic nodes → wires take values from adjacent outputs → each wire group takes the OR over its wires. Input/logic/output state is transient within a step; only wire state persists between steps.

`TODOs.md` describes planned features; ARCHITECTURE.md "Wire crossings" documents the crossing rules. Test boards can be built from ascii with `reselboard::ascii_to_reselboard` (pad with `.` — the torus wraps same-color wires at opposite edges into one region).

Editor (`crates/reso-editor/src`): see ARCHITECTURE.md "Editor". The RGBA image is the document (off-palette pixels are decoration and must survive everything); wire state is written back into pixels with `sim::write_state`. Interface text is being moved into Fluent (`src/i18n.rs`, `locales/en-US/editor.ftl`; plan in TODOs.md "Translations"): new UI text goes in the `.ftl` file, with a `#` comment for translators saying where it appears, and is looked up with `tr("id")` / `tr!("id", name = value)`. UI text must stay ASCII plus × – … (bundled fonts only; a test checks the code and `editor.ftl`).
