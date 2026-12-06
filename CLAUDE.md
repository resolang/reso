# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What this is

Reso is a Rust CLI that compiles pixel-art images into logic circuits and simulates them, writing each simulation step back out as a PNG. Single crate (`reso`), deps: `clap`, `image`. Branch `v2` is in-progress work toward same-color wire crossings (see `TODOs.md`); `main` is the release branch.

## Commands

```sh
cargo build
cargo test                      # all unit tests (inline `#[cfg(test)]` modules in each src file)
cargo test <name>               # single test, e.g. `cargo test region`
cargo run --release -- -input reso_logo.png -output out_ -numiter 16 -verbose
```

CLI flags are single-dash long flags: `-input`, `-output` (filename prefix; optional), `-numiter`, `-verbose`. Release is via `cargo-dist` on version tags (`.github/workflows/release.yml`). No lint config beyond default `cargo clippy`.

Tests load fixture PNGs from `src/testing/` (e.g. `test_half_adder*.png`, `reso_logo_N.png`) — paths are relative to the repo root, so run `cargo test` from there. Contributing rules (CONTRIBUTING.md): commit messages use `<type>: <description>` conventional-commit style; tests are expected for changes.

## Architecture

Compilation pipeline, one module per stage, each depending on the previous (`ARCHITECTURE.md` has diagrams and pseudocode):

1. `resel.rs` — `Resel` enum (a "pixel class"): 6 wire variants (orange/sapphire/lime × on/off), `And`, `Xor`, `Input`, `Output`, `Empty`. Maps RGB palette colors → Resel (any unrecognized color → `Empty`). Palette is documented in `book/src/palette.md`.
2. `reselboard.rs` — `ReselBoard`, a `Vec<Vec<Resel>>` grid built from an image.
3. `regionmap.rs` — connected-component labeling into regions (graph nodes). Quirks that matter: on/off wires of the same color are the *same* region (use `resel.same(..)`, not `==`); wire regions are 8-connected, all others 4-connected; region index 0 is reserved for `Empty`, so real regions start at 1. Keeps per-class region index lists.
4. `incidencemap.rs` — adjacency between regions (the graph edges).
5. `resocircuit.rs` — `ResoCircuit` (built via `From<ReselBoard>`), `iterate()` runs one step, `update_pixels()`/`get_image()` render state back to an image. The board is a 2D torus (edges wrap).
6. `main.rs` — clap CLI; loops `iterate()` `numiter` times and saves each frame as `<output><zero-padded step>.png`.

Simulation step semantics (order matters): input nodes collect states of adjacent wires → AND/XOR logic nodes compute one bool from adjacent inputs → output nodes OR together all adjacent input and logic nodes → wires take values from adjacent outputs. Input/logic/output state is transient within a step; only wire state persists between steps.

`TODOs.md` describes planned v2 features (wire crossing via an isolated Input node); consult it before changing wire/region/adjacency logic.
