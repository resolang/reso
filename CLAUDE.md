# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What this is

Reso is a Rust CLI that compiles pixel-art images into logic circuits and simulates them, writing each simulation step back out as a PNG. Single crate (`reso`), deps: `clap`, `image`. Branch `v2` adds wire crossings (`wiregroup.rs`); version stays pre-2.0.0 until v2 is final; `main` is the release branch.

## Commands

```sh
cargo build
cargo test                      # all unit tests (inline `#[cfg(test)]` modules in each src file)
cargo test <name>               # single test, e.g. `cargo test region`
cargo run --release -- --input reso_logo.png --output out_ --numiter 16 --verbose
```

CLI flags are clap `--input`/`-i`, `--output`/`-o` (filename prefix; optional), `--numiter`/`-n`, `--verbose`/`-v`, `--gif`/`-g`, `--gif-delay`, `--gif-scale`. (README's single-dash `-input` does not parse: clap reads it as `-i nput`.) Release is via `cargo-dist` on version tags (`.github/workflows/release.yml`). No lint config beyond default `cargo clippy`.

Tests load fixture PNGs from `src/testing/` (e.g. `test_half_adder*.png`, `reso_logo_N.png`) — paths are relative to the repo root, so run `cargo test` from there. Contributing rules (CONTRIBUTING.md): commit messages use `<type>: <description>` conventional-commit style; tests are expected for changes.

## Architecture

Compilation pipeline, one module per stage, each depending on the previous (`ARCHITECTURE.md` has diagrams and pseudocode):

1. `resel.rs` — `Resel` enum (a "pixel class"): 6 wire variants (orange/sapphire/lime × on/off), `And`, `Xor`, `Input`, `Output`, `Empty`. Maps RGB palette colors → Resel (any unrecognized color → `Empty`). Palette is documented in `book/src/palette.md`.
2. `reselboard.rs` — `ReselBoard`, a `Vec<Vec<Resel>>` grid built from an image.
3. `regionmap.rs` — connected-component labeling into regions (graph nodes). Quirks that matter: on/off wires of the same color are the *same* region (use `resel.same(..)`, not `==`); wire regions are 8-connected, all others 4-connected; region index 0 is reserved for `Empty`, so real regions start at 1. Keeps per-class region index lists.
4. `incidencemap.rs` — adjacency between regions (the graph edges).
4b. `wiregroup.rs` — v2 wire crossings: union-find groups of wire regions linked in a straight line through an isolated input region (no adjacent output/logic), up to `MAX_CROSSING_SPAN` (255) input pixels. Any colors link. Regions are unchanged; `ResoCircuit` ORs `wire_state` over each group (at init and end of each `iterate()`).
5. `resocircuit.rs` — `ResoCircuit` (built via `From<ReselBoard>`; owns `rb`, `rm`, `im`, `wg`), `iterate()` runs one step, `update_pixels()`/`get_image()` render state back to an image. The board is a 2D torus (edges wrap).
6. `animate.rs` — `GifRecorder` (streams frames, exact palette, `scale` nearest-neighbor upscale, infinite loop) and `simulate_to_gif()`.
7. `main.rs` — clap CLI; loops `iterate()` `numiter` times and saves each frame as `<output><zero-padded step>.png` and/or into `--gif <file>` (frame 0 = input image; `--gif-delay` ms, `--gif-scale`).

`src/testing/demo_all_features.png` is the showcase circuit (3-phase ring → half adder → wide crossing); `test_demo_all_features` pins its behavior, so update both together.

Simulation step semantics (order matters): input nodes collect states of adjacent wires → AND/XOR logic nodes compute one bool from adjacent inputs → output nodes OR together all adjacent input and logic nodes → wires take values from adjacent outputs → each wire group takes the OR over its wires. Input/logic/output state is transient within a step; only wire state persists between steps.

`TODOs.md` describes planned features; ARCHITECTURE.md "Wire crossings" documents the v2 crossing rules. Test boards can be built from ascii with `reselboard::ascii_to_reselboard` (pad with `.` — the torus wraps same-color wires at opposite edges into one region).
