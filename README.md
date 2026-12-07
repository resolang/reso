# Reso -- A visual logic circuit design language

![Reso logo](./reso_logo.gif)

Reso is a visual circuit design language, meant to let anybody who can draw pixel art create executable logic circuits, inspired by Redstone and Conway's Game of Life.


---


# Installation and usage

Reso is on [crates.io](https://crates.io/crates/reso-cli) and can be installed with `cargo`:

```sh
# Install the `reso` command from crates.io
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

Alternatively, you can clone Reso [from GitHub](https://github.com/resolang/reso) or [from GitLab](https://gitlab.com/resolang/reso/):


```sh
# Compile Reso from source
git clone git@github.com:resolang/reso.git
cd reso

# Run 16 simulation steps on `reso_logo.png`, outputting to `out_xx.png`.
cargo run --release -- --input reso_logo.png --output out_ --numiter 16 --verbose
```

## Editor

`crates/reso-editor` is a pixel-art editor for Reso circuits: draw, select regions and wire groups, and run the simulation live. It runs natively or in the browser:

```sh
# Native
cargo run -p reso-editor --release    # from crates/reso-editor: cargo run --release

# In the browser (needs `rustup target add wasm32-unknown-unknown` and `cargo install trunk`)
cd crates/reso-editor && trunk serve --release
# then open http://127.0.0.1:8080
```

Press **Help** in the editor for tools and shortcuts; [book/src/editor.md](book/src/editor.md) is a full guide. Your work autosaves locally; use Save PNG in the File menu to keep a file. Open URL, also in the File menu, opens a PNG from the web, and `?src=<url>` in the page address opens one at startup. In the browser, Copy share link copies a link with the whole board inside it (`#png=…`, for small boards); the player accepts the same `#png=…`.

### Player (embeddable simulator)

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

Natively: `cargo run -p reso-editor --release --bin reso-player -- my_circuit.png` (also `--paused`, `--speed N`, `--no-controls`, `--theme light|dark`). On the web, add `&theme=light` or `&theme=dark`; by default it follows the visitor's system.

## Circuit execution

*A brief description of how programs run:* **Wires** push their signals through **input nodes**. There are three different colors of wire (orange, sapphire, and lime). Input nodes pass these signals to **logic nodes** and **output nodes**. Logic nodes are used to calculate the 'AND' or 'XOR' of every input signal, and push these on to **output nodes**. The output nodes act as one big *OR* gate, pushing the new signals out to wires.

Wires can also **cross** each other through an input node that touches no logic or output nodes, e.g. `OO+++OO`. Linked wires carry one signal, even across colors. See the [wire crossings](./book/src/crossings.md) page.

The colors of different wires don't have any significance. They exist to make it easier to wire on the 2D torus, and to make it easier to keep track of the meaning of wires.
