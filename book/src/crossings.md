# Wire crossings

*New in v2.*

Wires can cross over each other using an **input** node (`+`, dark purple) that isn't connected to anything else. We call this a *crossing*.

```
  O
  +
O+++O
  +
  O
```

These are two separate orange wires: one running left-to-right, and one running top-to-bottom. A signal on the left `O` reaches the right `O`, and a signal on the top `O` reaches the bottom `O`, but the two never mix.

## The rules

- **No outputs or logic.** An input region is only a crossing if it doesn't touch any output (`=`), AND (`&`), or XOR (`^`) node, anywhere along it. If it does, it's an ordinary input node.
- **Straight lines only.** A wire links to the wire directly across from it: left to right, or top to bottom. Signals never turn a corner inside a crossing.
- **Up to 255 pixels.** A crossing can span up to 255 input pixels; the wire on the far side is the 256th.
- **Any color.** Wires of different colors link, so a crossing can change a wire's color:

  ```
  OO+SS
  ```

  Here the orange and sapphire wires carry the same signal.
- **The board wraps.** Like everything else in Reso, crossings wrap around the edges of the image.

Linked wires act as one wire: if any part is on, all of it is on. Each part keeps its own color.

## Wide crossings

One input block can carry many wires at once. These five orange wires all cross the same block:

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

## Watch the corners

Wires connect diagonally as well as orthogonally. So with a single `+`, same-color wires touch at the corners and become one wire:

```
  O
  O
OO+OO    <- all one orange wire!
  O
  O
```

Use different colors, or a bigger crossing like the `+`-shape at the top of this page.
