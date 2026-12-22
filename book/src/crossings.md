# Wire crossings

*New in v0.1.0.*

Wires can cross over each other using an **input** node (`+`, dark purple) that isn't connected to anything else. We call this a *crossing*.

```
  O
  +
O+++O
  +
  O
```

![Two orange wires crossing through a plus-shaped input block](./images/crossing_plus_16x.png)


These are two separate orange wires: one running left-to-right, and one running top-to-bottom. A signal on the left `O` reaches the right `O`, and a signal on the top `O` reaches the bottom `O`, but the two never mix.

## The rules

- **No outputs or logic.** An input region is only a crossing if it doesn't touch any output (`=`), AND (`&`), or XOR (`^`) node, anywhere along it. If it does, it's an ordinary input node.
- **Straight lines only.** A wire links to the wire directly across from it: left to right, or top to bottom. Signals never turn a corner inside a crossing.
- **Up to 255 pixels.** A crossing can span up to 255 input pixels; the wire on the far side is the 256th.
- **Any color.** Wires of different colors link, so a crossing can change a wire's color:

  ```
  OO+SS
  ```

![An orange wire becoming a sapphire wire through a crossing](./images/crossing_recolor_16x.png)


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

![Five orange wires crossing one wide input block](./images/crossing_wide_16x.png)


## Watch the corners

Wires connect diagonally as well as orthogonally. So with a single `+`, same-color wires touch at the corners and become one wire:

```
  O
  O
OO+OO    <- all one orange wire!
  O
  O
```

![Same-color wires touching at the corners of a one-pixel crossing](./images/crossing_corners_16x.png)

Use different colors, or a bigger crossing like the `+`-shape at the top of this page.

## Counting wires at an input
<!-- Claude-written section -->

An input counts each separate piece of wire that touches it, even when a crossing links those pieces. This only matters for XOR:

```
 OOO        O+O
 O O        O O
 O+O        O+O
  ^          ^
  =          =
  s          s
```

On the left, one wire touches the lower input twice, and counts once: when it is on, the XOR is on. On the right, two linked wires touch it, and count as two. They are always on or off together, so the XOR is always off.

## See it run

`crates/reso/src/testing/demo_all_features.png`, simulated with `reso --gif`: a 3-phase ring drives a half adder, and the results cross a wide crossing.

![Animated demo of every Reso feature](./images/demo.gif)
