ARCHITECTURE and RESO CONCEPTS
===

You don't need to know any of this unless you are working on the code! If you are, you might benefit from the below.

Each module builds on the one before it. Imports confirm this chain:

```mermaid
graph LR;
  resel.rs-->reselboard.rs-->regionmap.rs-->incidencemap.rs-->resocircuit.rs-->main.rs
```

Later modules also use earlier ones directly (e.g. `resocircuit.rs` reads `Resel`, `ReselBoard`, `RegionMap` and `IncidenceMap`; `regionmap.rs` uses `get_neighbors` from `reselboard.rs`), and almost everything uses `Resel`.


# Core ideas

| Thing | Analogous thing | Where?                 | Thing, explained |
| ----- | --------------- | ---------------------- | ---------------- |
| Resel | Pixel           | `resel.rs` | Class that a circuit region can take on. (See the palette!) |
| ReselBoard | Image      | `reselboard.rs` | Just a grid `Vec<Vec<Resel>>` + supporting code. |
| RegionMap  | Select-by-color; nodes in a graph | `regionmap.rs` | Identifies the regions (nodes) in a Resel circuit. |
| Node / Region | Node in a graph | | Contiguous regions of resels form the logic circuit elements. |
| IncidenceMap | Edges in a graph | `incidencemap.rs` | Circuits are graphs, and an incidence map is like an adjacency map, but it fits this use case better. It is stored per element class (e.g. `input_inc_wires`, `wire_inc_outputs`) using *dense indices* (see below). |
| ResoCircuit | A logic graph | `resocircuit.rs` | The executable logic graph. Owns the `ReselBoard`, `RegionMap`, `IncidenceMap`, and the per-iteration state. |
| `main.rs` | | `main.rs` | `clap` CLI. Compiles the input image, calls `iterate()` + `update_pixels()` `numiter` times, and saves each frame as a PNG. |

Reso is a toy for simulating logic circuits defined by pixel art. It does so by compiling regions of pixels into their corresponding logical elements, and compiling a logic graph from adjacent regions of pixels. The major inspiration is Minecraft's redstone and esolangs like Piet.

# Simulation algorithm summary

The logic graph is an undirected graph whose nodes are the regions found by the compiler. The board is a torus: neighbor lookups wrap around the width and height (see `delta_to_neighbor` in `reselboard.rs`).

In each iteration, 
1. **Wires carry bools:** Wires carry a boolean state, visually represented on the graph between iterations.
2. **Input collect wire states:** Input nodes collect the state of all adjacent wire nodes into a boolean vector, i.e. $\{0,1\}^*$.
3. **Logic nodes hold one bool:** The two logic nodes (`AND` and `XOR`) calculate a single boolean from the vector held by each adjacent input node (AND or XOR across that input's wires). If a logic node touches several input nodes, the per-input results are OR-ed together. (This is what `ResoCircuit::iterate` does; note an input with no adjacent wires is an empty AND, which is `true`.)
4. **Outputs OR over adjacent input, logic nodes:** The output nodes calculate the logical OR of all the bits stored in all adjacent input and logic nodes. An input node connected directly to an output node is equivalent to an "OR" gate.
5. **Wires updated at the end of each loop:** At the end of each simulation loop, the wires are updated with the values from adjacent output nodes (OR over all adjacent outputs; a wire with no adjacent output goes to off). The state of the input, logic, and output nodes are temporary and are only used when calculating the iteration; `ResoCircuit` pre-allocates and resets those buffers each step.

Images are only touched by `update_pixels()`, which recolors each wire region to its on/off palette color. `iterate()` does not modify the image.

In this implementation, the logic graph of a Reso circuit is compiled from 2D  bitmap images. There is no reason a Reso circuit could not be defined by, say, a 3D bitmap, or a bitmap of ASCII characters, or an SVG, etc. 

# Compilation algorithm summary

1. A bitmap image is created as input
2. The bitmap image is converted pixel-per-pixel to a `ReselBoard: Vec<Vec<Resel>>`, where a `Resel` is an enum of one of the eleven Resel classes. (Six classes for wires, AND, XOR, input, output, and "empty".)
  - Six classes for wires `WireOrangeOff`, `WireOrangeOn`, `WireSapphireOff`, `WireSapphireOn`, `WireLimeOff`, `WireLimeOn`.
  - Four classes for `AND`, `XOR`, `Input`, `Output`.
  - One class for `Empty`, to which all other colors map.
3. Contiguous regions are calculated and given a region index `i`.
  - Wires are handled in a special way: Wires can be contiguous diagonally as well as orthogonally, and adjacent wire resels of the same color but different state (say, `WireLimeOff` and `WireLimeOn`) are considered the same region. (See `Resel::same` in `resel.rs`.)
  - This data is stored in `RegionMap::xy_to_region[x][y] -> i` and `RegionMap::region_to_xys[i] -> [(x,y), ...]`, plus `region_to_resel[i]` for each region's class.
  - Each region represents a node. See `regionmap.rs` for more info.
4. Adjacency between regions is calculated to form the logic graph (`IncidenceMap`). Adjacency is always orthogonal, even for wires (`RegionMap::get_adjacent_regions`).
5. `ResoCircuit::from(ReselBoard)` runs steps 3 and 4, reads the initial state of each wire region from the first resel the region mapper encountered, and allocates the iteration buffers.


## Dense indices

Region indices count every region, including empties. For speed, `RegionMap` also keeps one list per class of circuit element: `wire_regions`, `input_regions`, `logic_regions`, `output_regions`. Position in a list is that element's *dense index*; `reverse_dense[region_index]` goes the other way. `IncidenceMap` and `ResoCircuit`'s state vectors are all indexed by dense index, so e.g. `wire_state[wi]` lines up with `wire_regions[wi]`. `incidencemap.rs` has a worked example in its module docs.


## Connected-Component Labeling with per-class neighborhood convolutions

The RegionMapper uses an algorithm called "Connected-Component Labeling".

This algorithm is used when pre-processing an image to be compiled to a Reso Circuit. I discovered it on my own when implementing this in 2018, but found its name in 2023.

The typical preprocessing pipeline is like this:

1. Load an image and convert it to a `Vec<Vec<Resel>>` (`reselboard.rs`)
2. Identify contiguous regions of Resels. (This is the CCL step, in `regionmap.rs`.)
3. Compile the Reso circuit graph from the adjacent regions (`incidencemap.rs`).

There are a few particulars to our implementation:

1. "On" and "off" wires belong to the same region. We use `resel.same(other_resel)` instead of `resel == other_resel`.
  - E.g. `Resel::WireOrangeOff != Resel::WireOrangeOn`, but `Resel::WireOrangeOff.same(Resel::WireOrangeOn)`
2. Wire regions are 8-connected (orthogonally + diagonally), but all other regions are 4-connected (orthogonally). Neighborhoods come from `Resel::delta_neighbors`, and wrap around the board edges.
3. We also want to maintain lists of region indices per class (the dense indices above).
  - E.g. With 5 regions, we might have something like `wires = [1, 3]`, `ands = [2,]`, `inputs = [0,]`, `outputs = [4,]`.
4. The algorithm maintains a `visited: Vec<Vec<bool>>` to keep track of which pixels were and were not visited.
5. The algorithm outputs `xy_to_region: Vec<Vec<usize>>`, where `0` represents `Resel::Empty`. So, region indices start at 1.

Here is the pseudocode for the region mapping algorithm. This might not be kept up to date; refer to `regionmap.rs`.

```
width, height = board.width, board.height
visited = (width, height) * False
region_idx = 0
region_to_xy = [[]]
xy_to_region = (width, height) * 0


for (x,y) in (width, height):
  if not visited[x][y]:
  
    if board[x][y] is empty:
      visited[x][y] = True
      region_to_xy[0].push((x,y))

    else:
      color = board[x][y]
      region_idx += 1
      region_to_xy.push([])

      neighbors = new queue()
      neighbors.push((x,y))

      while neighbors is not empty:
        x, y = neighbors.pop()
        xy_to_region[x][y] = region_idx
        region_to_xys[region_idx].push((x,y))
        # (neighbors are visited-marked when pushed)

        for (nx, ny) in neighbors_of(x, y):  # wraps; 8 for wires, 4 otherwise
          if board[nx][ny].same(color) and not visited[nx][ny]:
            neighbors.push((nx, ny))
            visited[nx][ny] = True
```

