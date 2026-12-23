//! logic_unit.rs: AND, OR and XOR of two numbers.

use super::*;

/// The rows of the logic unit's control pins, on the left above a.
const AND_PIN: usize = 3;
const OR_PIN: usize = 5;
const XOR_PIN: usize = 7;

/// Logic unit: a (left) AND, OR or XOR b (top), by which of the three controls
/// (left, above a) is on; 0 while none is, so it can write to a bus as it is.
/// Its data pins are where the adder's are. Two steps.
///
/// Each bit makes a AND b, and a XOR b, each with a gate after it. OR is both
/// at once, so "or" opens both gates.
pub fn logic_unit(bits: usize) -> RgbaImage {
  let mut g = Grid::default();
  let top = ADD_SUB_PIN - 2; // row 0 of bit 0
  let m = add_sub_top_pin(bits, 0) + 2; // the column where a and b meet
  let (xor, and) = (m + 6, m + 11); // the columns of the gates' enable lines
  let end = top + PITCH * bits;
  // b, down to its bit's row, and across
  for k in 0..bits {
    let x = add_sub_top_pin(bits, k);
    g.art(x, 0, &["o", "+"]);
    g.down(x, 2..=top + PITCH * k + 3, 's');
  }
  // The controls: "and" or "or" enables AND, "or" or "xor" enables XOR
  g.across(0..=m - 1, AND_PIN, 'o');
  g.across(0..=m, OR_PIN, 'o');
  g.across(0..=m - 1, XOR_PIN, 'o');
  for (pin, y, x) in [(AND_PIN, AND_PIN, and), (XOR_PIN, XOR_PIN - 1, xor)] {
    g.down(m, y..=y + 1, '+');
    g.put(m + 1, pin, '=');
    g.across(m + 2..=x, pin, 'l');
    g.down(x, pin..=end - 1, 'l');
  }
  for k in 0..bits {
    let y = top + PITCH * k;
    g.across(0..=m - 1, y + 2, 'o');
    g.across(add_sub_top_pin(bits, k)..=m - 1, y + 3, 's');
    // a AND b goes along the top row (sapphire), a XOR b along the last (orange)
    g.art(m, y + 1, &[
      "+&=",
      "+..^=",
      "+^^^oo",
    ]);
    g.across(m + 2..=and + 1, y, 's');
    g.across(m + 5..=xor + 1, y + 3, 'o');
    g.art(xor + 1, y + 2, &["+&="]);
    g.across(xor + 3..=and + 3, y + 3, 'o');
    g.art(and + 1, y + 1, &[
      "+&=..",
      "..=oo",
    ]);
  }
  g.finish(and + 6, end + 1, 4)
}

#[cfg(test)]
mod tests {
  use super::super::tests::{hold, port, read};
  use super::*;
  use crate::components::Bench;

  const CONTROLS: [(usize, usize); 3] = [(0, AND_PIN), (0, OR_PIN), (0, XOR_PIN)];

  type Pins = Vec<(usize, usize)>;

  /// The pins of a and of b.
  fn inputs(bits: usize) -> (Pins, Pins) {
    (port(0, ADD_SUB_PIN, bits), (0..bits).map(|k| (add_sub_top_pin(bits, k), 0)).collect())
  }

  #[test]
  fn logic_unit_computes_every_function() {
    for bits in [4, 8] {
      let img = logic_unit(bits);
      let (a, b) = inputs(bits);
      let q = port(img.width() as usize - 1, ADD_SUB_PIN, bits);
      let mut bench = Bench::of(&img);
      let all = (1 << bits) - 1;
      for x in 0..=all {
        for y in [0, all, x, !x & all, (x * 37 + 11) & all, (x * 91 + 6) & all] {
          for op in 0..8 {
            bench.run(&[hold(&a, x), hold(&b, y), hold(&CONTROLS, op)].concat(), 2);
            let want = [x & y, x | y, x ^ y].iter().enumerate().filter(|(i, _)| op >> i & 1 == 1).fold(0, |v, (_, w)| v | w);
            assert_eq!(read(&bench, &q), want, "{bits} bits, {x:#x} and {y:#x}, controls {op:03b}");
          }
        }
      }
    }
  }

  #[test]
  fn logic_unit_keeps_the_rules_of_parts() {
    for bits in [4, 8] {
      let img = logic_unit(bits);
      let mut bench = Bench::of(&img);
      let before = bench.rc.wire_state.clone();
      bench.run(&[], 3);
      assert_eq!(bench.rc.wire_state, before, "starts settled");
      let (a, b) = inputs(bits);
      for pin in [a, b, CONTROLS.to_vec()].concat() {
        let group = bench.rc.wg.wire_to_group[bench.wire(pin)];
        for &w in &bench.rc.wg.group_to_wires[group] {
          assert!(bench.rc.im.wire_inc_outputs[w].is_empty(), "the input at {pin:?} is driven from inside");
        }
      }
      let (w, h) = img.dimensions();
      let mut pins = 0;
      for (x, y, px) in img.enumerate_pixels().filter(|(x, y, _)| *x == 0 || *y == 0 || *x == w - 1 || *y == h - 1) {
        let c = crate::doc::WireColor::of(crate::doc::resel_of(*px));
        assert!(matches!(c, None | Some(crate::doc::WireColor::Orange)), "pin at ({x}, {y})");
        pins += usize::from(c.is_some());
      }
      assert_eq!(pins, 3 * bits + 3);
    }
  }
}
