//! shifter.rs: Moves a byte's bits up or down by one place.

use super::*;

/// The shifter's pins: bit 0's row (as the register's), the rows of the carry
/// in (left) and the carry out (right), and the columns of down and up (top).
pub const SHIFTER_PIN: usize = REGISTER_PIN;
pub const SHIFTER_CARRY_IN_PIN: usize = SHIFTER_PIN - PITCH;
pub const SHIFTER_CARRY_OUT_PIN: usize = SHIFTER_CARRY_IN_PIN + 1;
pub const SHIFTER_DOWN_PIN: usize = 3;
pub const SHIFTER_UP_PIN: usize = 8;

/// Shifter: while up (top right) is on, bit k of the number on the left comes
/// out as bit k + 1 (times 2); while down (top left) is on, as bit k - 1
/// (half). All off while neither is, so the output can share a bus. The carry
/// in (left, above bit 0) fills the free place, and the carry out (right,
/// above bit 0) is the bit that falls off. One step.
///
/// Each bit's row passes the down line, then the up line, with a gate at each.
/// A row's down gate sends its bit up to the row above, on the line under it;
/// its up gate sends it to the row below. The carry in has a row at each end,
/// one per direction, and so does the carry out: a column on each side joins them.
pub fn shifter(bits: usize) -> RgbaImage {
  let mut g = Grid::default();
  let (down, up) = (SHIFTER_DOWN_PIN, SHIFTER_UP_PIN);
  let (first, end) = (SHIFTER_CARRY_IN_PIN, SHIFTER_PIN + PITCH * bits); // the carry's rows
  let (column, right) = (18, 19); // the carry out's column, and the edge
  for (x, bottom) in [(down, end - 1), (up, end - 2)] {
    g.art(x, 0, &["o", "+"]);
    g.down(x, 2..=bottom, 'l');
  }
  g.down(1, first + 1..=end, 's');
  g.down(column, first + 2..=end - 2, 's');

  // The carry in: it meets its column at a corner, so that the crossing in
  // front of it, which only links straight across, does not have to turn
  g.art(0, first, &["o+s"]);
  for y in [first, end] {
    g.0.insert((down, y), '+');
    g.put(2, y, 's');
    g.put(down + 1, y, 'o');
  }
  g.across(down + 1..=up + 1, first, 'o');

  for k in 0..=bits + 1 {
    let y = first + PITCH * k; // the carry, the bits, the carry
    if (1..=bits).contains(&k) {
      g.across(0..=up + 1, y, 'o');
      g.across(15..=right, y, 'o');
    }
    if k > 0 {
      g.art(down + 1, y - 2, &[".&=", "+&."]);
      // To the row above. At the top it is the carry out
      if k > 1 {
        g.across(down + 3..=13, y - 3, 's');
        g.art(14, y - 3, &["+o"]);
      } else {
        g.across(down + 3..=column - 1, SHIFTER_CARRY_OUT_PIN, 's');
        g.art(column, SHIFTER_CARRY_OUT_PIN, &["+o"]);
      }
    }
  }
  for k in 0..=bits {
    // To the row below, across the line coming from there
    let y = first + PITCH * k;
    g.art(up + 1, y - 1, &["+&=o", "...o"]);
    g.0.insert((12, y + 1), '+');
    g.art(12, y + 2, &["llll+"]);
    if k < bits {
      g.down(17, y + 2..=y + PITCH, 'o');
    } else {
      g.put(17, y + 2, 's');
    }
  }
  g.finish(right + 1, end + 2, 3)
}

#[cfg(test)]
mod tests {
  use super::super::tests::{hold, port, read};
  use super::*;
  use crate::components::Bench;

  const RIGHT: usize = 19;

  #[test]
  fn shifter_shifts_both_ways() {
    for bits in [4, 8] {
      let mut b = Bench::of(&shifter(bits));
      let (d, q) = (port(0, SHIFTER_PIN, bits), port(RIGHT, SHIFTER_PIN, bits));
      for v in 0..1usize << bits {
        for carry in [0, 1] {
          for (up, down) in [(false, false), (true, false), (false, true), (false, false), (false, true), (true, false)] {
            let controls = vec![((0, SHIFTER_CARRY_IN_PIN), carry == 1), ((SHIFTER_UP_PIN, 0), up), ((SHIFTER_DOWN_PIN, 0), down)];
            b.run(&[hold(&d, v), controls].concat(), 1);
            let want = match (up, down) {
              (true, _) => ((v << 1 | carry) & ((1 << bits) - 1), v >> (bits - 1) == 1),
              (_, true) => (v >> 1 | carry << (bits - 1), v & 1 == 1),
              _ => (0, false),
            };
            assert_eq!((read(&b, &q), b.get((RIGHT, SHIFTER_CARRY_OUT_PIN))), want, "{v:#x}, carry {carry}, up {up}, down {down}");
          }
        }
      }
    }
  }

  #[test]
  fn shifter_starts_settled() {
    let mut b = Bench::of(&shifter(8));
    let before = b.rc.wire_state.clone();
    b.run(&[], 3);
    assert_eq!(b.rc.wire_state, before);
  }

  #[test]
  fn shifter_leaves_its_inputs_alone() {
    let img = shifter(8);
    let b = Bench::of(&img);
    for pin in [port(0, SHIFTER_PIN, 8), vec![(0, SHIFTER_CARRY_IN_PIN), (SHIFTER_UP_PIN, 0), (SHIFTER_DOWN_PIN, 0)]].concat() {
      let group = b.rc.wg.wire_to_group[b.wire(pin)];
      for &w in &b.rc.wg.group_to_wires[group] {
        assert!(b.rc.im.wire_inc_outputs[w].is_empty(), "the input at {pin:?} is driven from inside");
      }
    }
    let (w, h) = img.dimensions();
    let edge = img.enumerate_pixels().filter(|(x, y, _)| *x == 0 || *y == 0 || *x == w - 1 || *y == h - 1);
    let colors: Vec<_> = edge.filter_map(|(_, _, px)| crate::doc::WireColor::of(crate::doc::resel_of(*px))).collect();
    assert_eq!(colors.len(), 9 + 9 + 2, "pins");
    assert!(colors.iter().all(|c| matches!(c, crate::doc::WireColor::Orange)));
  }
}
