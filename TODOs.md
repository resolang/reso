

# New TODOs - Majoe features planned

## v2

Reso v2 has one major new features, **wire crossings**. Wires of same or different colors can cross over one another.

Currently, wires can only cross if they are of different colors by taking advantage of wire diagonal continuity:

```
  O
  OS
SSSOS
  O
  O
```

Wires of the same color incur a time delay by using input-output gates.

With v2, **wires of the same color can cross gaps** using an **input** node (+) not connected to other nodes.

For example, this makes for two separate orange wires, one running vertically and another horizontally:

```
  O
  +
O+++O
  +
  O
```

(Note: `OO+OO` with `O` directly above and below the `+` does *not* work for same-color wires; the `O`s touch diagonally at the corners of the `+`, so they're already one 8-connected region.)

This new crossing feature also allows different colors to cross eachother, such as

```
  O
  O
SS+SS
  O
  O
```

Wire resels adjacent to input resels will look for orthogonal wires up to 255 resels orthogonally, provided (1) there is an uninterrupted span of input resels in that direction, and (2) no output or logic node is connected to the input region.

**Status: implemented** in `src/wiregroup.rs` (wire groups via union-find; regions are unchanged, and linked wires share state in `ResoCircuit`). Rules are documented in ARCHITECTURE.md ("Wire crossings") and `book/src/crossings.md`. Decided: straight lines only; any colors link; span limit `MAX_CROSSING_SPAN = 255`; torus wraps; mixed on/off group starts on.

Remaining before 2.0.0:
- Version bump to 2.0.0
- Example images for the book / site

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



## Reso GUI

A dedicated pixel-art editor specifically for Reso, which allows compiling and running circuits in browser. An optional live-compile mode will update the internal Reso models as it runs. For example,

- Individual colors can be recolored
- 

The Reso GUI will also feature a dedicated web app, bringing Reso to the browser.

## New website

A new website for Reso, featuring a logo which can be directly edited, and examples such as adders, calculators, and CPUs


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
- Re-arrange repo
  - `oranda` site is separate
  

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
