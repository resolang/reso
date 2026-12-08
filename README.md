<p align="center">
  <img alt="Reso logo" src="https://raw.githubusercontent.com/resolang/reso/main/reso_logo.gif" width="576">
</p>

<h1 align="center">Reso -- A visual logic circuit design language</h1>

<p align="center">
  &lt; <a href="https://resolang.dev">Website</a> / <a href="https://resolang.dev/editor/">Editor</a> / <a href="https://resolang.dev/book/">Book</a> / <a href="#the-command-line-reso">Install</a> &gt;
</p>

<p align="center">
  <a href="https://crates.io/crates/reso-cli"><img alt="reso-cli on crates.io" src="https://img.shields.io/crates/v/reso-cli?label=reso-cli"></a>
  <a href="https://docs.rs/reso"><img alt="reso on docs.rs" src="https://img.shields.io/docsrs/reso?label=docs.rs"></a>
  <a href="https://github.com/resolang/reso/actions/workflows/release.yml"><img alt="Release build" src="https://github.com/resolang/reso/actions/workflows/release.yml/badge.svg"></a>
  <a href="./LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-blue"></a>
</p>

Reso is a visual circuit design language, meant to let anybody who can draw pixel art create executable logic circuits, inspired by Redstone and Conway's Game of Life.

**Try it in your browser at [resolang.dev](https://resolang.dev):** draw a circuit in the editor and watch it run, no install needed.

A Reso program is an image. Each color is a circuit element: wires in three colors (each on or off), AND and XOR gates, and input and output nodes. Any other color is decoration. The board wraps around at its edges, like a torus.

## New in 2.0

<img align="right" width="260" alt="A seven-segment display counting in hex" src="https://raw.githubusercontent.com/resolang/reso/main/examples/seven_segment/seven_segment.gif">
<img align="right" width="160" alt="Two wires crossing through input nodes" src="https://raw.githubusercontent.com/resolang/reso/main/book/src/images/crossing_plus_16x.png">

- **Wire crossings.** Wires of the same or different colors can cross through an input node that touches no logic or output nodes, e.g. `OO+++OO`. See [wire crossings](./book/src/crossings.md).
- **The editor**, a pixel-art editor that runs your circuit as you draw: edit while it runs, step forwards and back, and pause when a wire changes. On the web at [resolang.dev/editor](https://resolang.dev/editor/), or on the desktop.
- **The player**, `reso-player`, which shows one circuit and runs it, made to embed in a web page.
- **GIF output** from the command line: `reso --gif out.gif`.
- **The command line tool is now the `reso-cli` crate**: install it with `cargo install reso-cli`. The `reso` crate is the engine library, and builds for the web (wasm) too.
- **Examples**: a seven-segment display counting in hex, 0 to F, in [`examples/seven_segment`](./examples/seven_segment).
- **The Reso book**, online at [resolang.dev/book](https://resolang.dev/book/).

<br clear="right">

## What's here

This repository is a Cargo workspace with three crates:

| Crate | What it is |
|-------|------------|
| [`reso-cli`](./crates/reso-cli) | The `reso` command: run a circuit, save each step as PNG or the whole run as a GIF. |
| [`reso`](./crates/reso) | The engine library: compiles images into circuits and simulates them. Builds for the web (wasm) too. |
| [`reso-editor`](./crates/reso-editor) | The editor, a pixel-art editor that runs your circuit as you draw, plus `reso-player`, a simulator for embedding in web pages. Desktop and browser. |

Install the command line tool with `cargo install reso-cli`. The editor runs in the browser at [resolang.dev/editor](https://resolang.dev/editor/); to run it yourself, clone the repository:

```sh
git clone git@github.com:resolang/reso.git
cd reso
```

## The command line: `reso`

```sh
# Install the `reso` command (or from a clone: `cargo install --path crates/reso-cli`)
cargo install reso-cli

# Run 16 simulation steps on `reso_logo.png`, outputting to `out_xx.png`.
reso --input reso_logo.png --output out_ --numiter 16 --verbose
```

Flags have short forms too: `-i`, `-o`, `-n`, `-g` and `-v`, so `reso -i reso_logo.png -o out_ -n 16 -v` does the same. Run `reso --help` for all options.

To save the simulation as a looping animated GIF instead of (or as well as) PNG frames, use `--gif`. Frame 0 is the input image, then one frame per step:

```sh
# 12 steps, each pixel scaled up 16x, 300ms per frame
reso --input crates/reso/src/testing/demo_all_features.png --numiter 12 --gif demo.gif --gif-scale 16 --gif-delay 300
```

`crates/reso/src/testing/demo_all_features.png` is a small circuit showing every feature: all three wire colors, input/output gates, AND and XOR (a half adder), and wire crossings (same-color and color-changing).

`cargo run --release --` followed by the same flags runs the CLI without installing it.

## The editor: `reso-editor`

Draw a circuit and watch it run. Edit while it runs, step forwards and back, and pause when a wire changes.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/resolang/reso/main/book/src/images/editor_dark.png">
  <img alt="The Reso editor, running the Reso logo" src="https://raw.githubusercontent.com/resolang/reso/main/book/src/images/editor_light.png">
</picture>

Open it at [resolang.dev/editor](https://resolang.dev/editor/), or run it yourself:

```sh
# On the desktop
cargo run -p reso-editor --release

# In the browser (needs `rustup target add wasm32-unknown-unknown` and `cargo install trunk`)
cd crates/reso-editor && trunk serve --release
# then open http://127.0.0.1:8080
```

`trunk build --release` (in `crates/reso-editor`) puts the editor in `dist/`. It needs no server: put it on any static host, or open `dist/index.html` from the disk.

![Selecting a wire group in the editor](https://raw.githubusercontent.com/resolang/reso/main/book/src/images/editor_select.png)

Click a region with the Cursor tool to select it: a gate, or a whole wire group, including wires joined through crossings. The Selection panel tells you what it is, lets you recolor it, and can watch it, pausing the run as soon as it turns on or off.

Press **Help** in the editor for tools and shortcuts, or read the [editor guide](./book/src/editor.md). Your work autosaves locally; use Save PNG in the File menu to keep a file. Open URL, also in the File menu, opens a PNG from the web, and `?src=<url>` in the page address opens one at startup. In the browser, Copy share link copies a link with the whole board inside it (`#png=…`, for small boards).

### The player: `reso-player`

<img align="right" width="320" alt="The Reso player" src="https://raw.githubusercontent.com/resolang/reso/main/book/src/images/editor_player.png">

`reso-player` shows one circuit and runs it, with no editing. It's made to embed in a web page:

```sh
cd crates/reso-editor
trunk build player.html --release --dist dist-player   # host dist-player/ anywhere
trunk serve player.html --release --port 8081           # try it; see /embed-example.html
```

```html
<iframe src="reso-player/?src=my_circuit.png&autoplay=1&speed=8&controls=1"
        width="480" height="360" style="border:0" title="Reso circuit"></iframe>
```

On the desktop: `cargo run -p reso-editor --release --bin reso-player -- my_circuit.png` (also `--paused`, `--speed N`, `--no-controls`, `--theme light|dark`). On the web, add `&theme=light` or `&theme=dark`; by default it follows the visitor's system. It accepts the editor's share links (`#png=…`) too.

<br clear="right">

## The library: `reso`

```rust
use reso::{ReselBoard, ResoCircuit, load_image_from_filename};

let mut rc = ResoCircuit::from(ReselBoard::from(
  load_image_from_filename("reso_logo.png").unwrap()
));
rc.iterate();
rc.update_pixels();
rc.get_image().unwrap().save("out.png").unwrap();
```

`reso::simulate_to_gif` records a run as a GIF. [ARCHITECTURE.md](./ARCHITECTURE.md) explains how an image becomes a circuit.

## Circuit execution

*A brief description of how programs run:* **Wires** push their signals through **input nodes**. There are three different colors of wire (orange, sapphire, and lime). Input nodes pass these signals to **logic nodes** and **output nodes**. Logic nodes are used to calculate the 'AND' or 'XOR' of every input signal, and push these on to **output nodes**. The output nodes act as one big *OR* gate, pushing the new signals out to wires.

Wires can also **cross** each other through an input node that touches no logic or output nodes, e.g. `OO+++OO`. Linked wires carry one signal, even across colors. See the [wire crossings](./book/src/crossings.md) page.

The colors of different wires don't have any significance. They exist to make it easier to wire on the 2D torus, and to make it easier to keep track of the meaning of wires.

## More

- [resolang.dev](https://resolang.dev), with the editor and [the Reso book](https://resolang.dev/book/).
- [The palette](./book/src/palette.md): every color and what it does.
- [Wire crossings](./book/src/crossings.md).
- [The editor guide](./book/src/editor.md).
- [ARCHITECTURE.md](./ARCHITECTURE.md): how compilation and simulation work.
- [CONTRIBUTING.md](./CONTRIBUTING.md).
