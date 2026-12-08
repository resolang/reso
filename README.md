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

**Edit and run Reso circuits in your browser at [resolang.dev](https://resolang.dev)!!**

A Reso program is an image. Each color is a circuit element: wires in three colors (each on or off), AND and XOR gates, and input and output nodes. Any other color is decoration. The board wraps around at its edges, like a torus.

## New in 0.1.0

<img align="right" width="260" alt="A seven-segment display counting in hex" src="https://raw.githubusercontent.com/resolang/reso/main/examples/seven_segment/seven_segment.gif">
<img align="right" width="160" alt="Two wires crossing through input nodes" src="https://raw.githubusercontent.com/resolang/reso/main/book/src/images/crossing_plus_16x.png">

Reso had two huge UX flaws: (1) Even with three colors, wire crossings were onerous. So the spec is updated to make it easier to make circuits. and (2) The CLI workflow was way too onerous for something which should be a fun toy.

These were long backlog TODOs which I was never going to get to. Thanks to the power of AI (booo), Reso is a fun toy you can use now (YAYYY).



- **Wire crossings.** Wires of the same or different colors can cross through an input node that touches no logic or output nodes, e.g. `OO+++OO`. See [wire crossings](./book/src/crossings.md).
- **The editor (!!)**, a pixel-art editor that runs your circuit as you draw!! Edit while it runs! Step forwards AND back. On the web at [resolang.dev/editor](https://resolang.dev/editor/) or on your desktop.
- **The player**, `reso-player`, which shows one circuit and runs it.
- **GIF output** from the command line: `reso --gif out.gif`.
- **The command line tool is now the `reso-cli` crate**. Sorry for breaking changes, but dems the brakes. Install it with `cargo install reso-cli`. The `reso` crate is the engine library, and builds for the web (wasm) too.

<br clear="right">

## What's here

This repository is a Cargo workspace with three crates:

| Crate | What it is |
|-------|------------|
| [`reso-cli`](./crates/reso-cli) | The `reso` command. It is used to run a circuit using the library, save each step as PNG, or (new!) run the whole run as a GIF. |
| [`reso`](./crates/reso) | The engine library. This compiles images into circuits and simulates them. Builds for the web (wasm) too. |
| [`reso-editor`](./crates/reso-editor) | A bespoke editor that runs your circuit as you draw, plus the watch-only `reso-player` simulator for embedding in web pages. |

Install the command line tool with `cargo install reso-cli`

Did we mention the web editor?? Check it out at [resolang.dev/editor](https://resolang.dev/editor/)!! 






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

Press **Help** in the editor for tools and shortcuts, or read the [editor guide](./book/src/editor.md). Fair warning these are AI generated prose, sorry.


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

On the desktop: `cargo run -p reso-editor --release --bin reso-player -- my_circuit.png` (also `--paused`, `--speed N`, `--no-controls`, `--theme light|dark`). 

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

**Wires** push their signals through **input nodes**. There are three different colors of wire (orange, sapphire, and lime). Input nodes pass these signals to **logic nodes** and **output nodes**. Logic nodes are used to calculate the 'AND' or 'XOR' of every input signal, and push these on to **output nodes**. The output nodes act as one big *OR* gate, pushing the new signals out to wires.

Wires can also **cross** each other through an input node that touches no logic or output nodes, e.g. `OO+++OO`. Linked wires carry one signal, even across colors. See the [wire crossings](./book/src/crossings.md) page.

The colors of different wires don't have any significance. They exist to make it easier to wire on the 2D torus, and to make it easier to keep track of the meaning of wires.

## More

- [resolang.dev](https://resolang.dev), with the editor and [the Reso book](https://resolang.dev/book/).
- [The palette](./book/src/palette.md): every color and what it does.
- [Wire crossings](./book/src/crossings.md).
- [The editor guide](./book/src/editor.md).
- [ARCHITECTURE.md](./ARCHITECTURE.md): how compilation and simulation work.
- [CONTRIBUTING.md](./CONTRIBUTING.md).
