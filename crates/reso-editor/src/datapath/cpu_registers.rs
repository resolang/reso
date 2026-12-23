//! cpu_registers.rs: Two registers with a job of their own: the instruction
//! register, and the flags for conditional jumps.

use super::*;

/// The column of the instruction register's enable pin (write is at 1, as in
/// `register`).
pub const INSTRUCTION_ENABLE_PIN: usize = 10;

/// Instruction register: `register(8)`, with its outputs in two halves. The
/// high four bits (the operation) always show; the low four (an address or a
/// small number) only while enable (top right) is on, else 0, so that they can
/// share a bus.
///
/// From the write pulse, two steps to the operation and three to the low half;
/// from enable, one.
pub fn instruction_register() -> RgbaImage {
  let mut g = Grid::default();
  draw_register(&mut g, 0, 8);
  let x = INSTRUCTION_ENABLE_PIN - 1; // the gate's first column
  g.art(x + 1, 0, &["o", "+"]);
  g.down(x + 1, 2..=4, 'l');
  for k in 0..4 {
    g.art(x, 5 + PITCH * k, &[
      ".l....",
      ".l+&=.",
      "o+o.=o",
      ".l....",
    ]);
  }
  for k in 4..8 {
    g.across(x..=x + 5, REGISTER_PIN + PITCH * k, 'o');
  }
  g.finish(x + 6, 5 + PITCH * 8 + 1, 5)
}

/// The flags' pins: the row of the byte's first bit (the zero output's row
/// too; carry's is `PITCH` lower), the row of carry in, and the column of write.
/// From the byte to the carry is as far as at the adder's right side.
pub const FLAGS_PIN: usize = REGISTER_PIN;
pub const FLAGS_CARRY_PIN: usize = FLAGS_PIN + PITCH * 8 - 1;
pub const FLAGS_WRITE_PIN: usize = 9;

/// Flags, for conditional jumps: a write pulse (top) stores whether the byte
/// on the left is zero, and the carry under it. Zero is the upper output, carry
/// the lower. Touching the adder's right side, bit 0 to bit 0, all nine connect.
///
/// The zero test takes two steps and the register reads one step after the
/// pulse, so the byte must be there one step before the pulse; keep it and the
/// carry steady for a step after. Two steps from the pulse to the outputs.
pub fn flags() -> RgbaImage {
  let mut g = Grid::default();
  for k in 0..8 {
    g.put(0, FLAGS_PIN + PITCH * k, 'o');
  }
  g.down(1, FLAGS_PIN..=FLAGS_PIN + PITCH * 7, '+');
  g.art(2, FLAGS_PIN, &["=s+^=o", ".LL...", ".+=..."]);
  // Carry goes under the zero test's inputs, and up to the second bit
  g.across(0..=7, FLAGS_CARRY_PIN, 'o');
  g.down(7, FLAGS_PIN + PITCH..=FLAGS_CARRY_PIN, 'o');
  draw_register(&mut g, FLAGS_WRITE_PIN - 1, 2);
  g.finish(FLAGS_WRITE_PIN + 8, FLAGS_CARRY_PIN + 2, 6)
}

#[cfg(test)]
mod tests {
  use super::super::tests::{hold, port, read};
  use super::*;
  use crate::components::Bench;

  #[test]
  fn settled_with_free_inputs_and_orange_pins() {
    let ir = [port(0, REGISTER_PIN, 8), vec![(1, 0), (INSTRUCTION_ENABLE_PIN, 0)]].concat();
    let fl = [port(0, FLAGS_PIN, 8), vec![(0, FLAGS_CARRY_PIN), (FLAGS_WRITE_PIN, 0)]].concat();
    for (name, img, ins, outs) in [
      ("instruction", instruction_register(), ir, port(14, REGISTER_PIN, 8)),
      ("flags", flags(), fl, port(16, FLAGS_PIN, 2)),
    ] {
      let mut b = Bench::of(&img);
      let before = b.rc.wire_state.clone();
      b.run(&[], 4);
      assert_eq!(b.rc.wire_state, before, "{name}: settled");
      for &pin in &ins {
        let group = b.rc.wg.wire_to_group[b.wire(pin)];
        for &w in &b.rc.wg.group_to_wires[group] {
          assert!(b.rc.im.wire_inc_outputs[w].is_empty(), "{name}: the input at {pin:?} is driven from inside");
        }
      }
      // The pins are these and no others, all orange
      let (w, h) = img.dimensions();
      let mut pins = vec![];
      for (x, y, px) in img.enumerate_pixels().filter(|(x, y, _)| *x == 0 || *y == 0 || *x == w - 1 || *y == h - 1) {
        match crate::doc::WireColor::of(crate::doc::resel_of(*px)) {
          None => {}
          Some(crate::doc::WireColor::Orange) => pins.push((x as usize, y as usize)),
          Some(_) => panic!("{name}: pin at ({x}, {y}) is not orange"),
        }
      }
      let mut want = [ins, outs].concat();
      want.sort_unstable();
      pins.sort_unstable();
      assert_eq!(pins, want, "{name}");
    }
  }

  #[test]
  fn instruction_register_shows_its_halves() {
    let (d, q) = (port(0, REGISTER_PIN, 8), port(14, REGISTER_PIN, 8));
    let (write, enable) = ((1, 0), (INSTRUCTION_ENABLE_PIN, 0));
    let mut b = Bench::of(&instruction_register());
    let mut last = 0;
    for n in 0..256 {
      let v = (n * 37 + 0x5b) & 0xff;
      let mut go = |data: usize, w: bool, en: bool, steps: usize| {
        b.run(&[hold(&d, data), vec![(write, w), (enable, en)]].concat(), steps);
        read(&b, &q)
      };
      assert_eq!(go(v, false, true, 4), last, "data alone changes nothing");
      go(v, true, true, 1);
      assert_eq!(go(v, false, true, 1) >> 4, v >> 4, "the operation in two steps");
      assert_eq!(go(!v & 0xff, false, true, 1), v, "all in three");
      assert_eq!(go(!v & 0xff, false, false, 1), v & 0xf0, "disabled");
      assert_eq!(go(!v & 0xff, false, false, 6), v & 0xf0, "holds, disabled");
      assert_eq!(go(!v & 0xff, false, true, 1), v, "enabled");
      last = v;
    }
  }

  #[test]
  fn flags_store_zero_and_carry() {
    let (d, q) = (port(0, FLAGS_PIN, 8), port(16, FLAGS_PIN, 2));
    let (carry, write) = ((0, FLAGS_CARRY_PIN), (FLAGS_WRITE_PIN, 0));
    let mut b = Bench::of(&flags());
    let mut last = 0;
    // Zero often: between other bytes, with and without carry
    for v in (0..256).flat_map(|v| [v, 0]) {
      for c in [false, true] {
        let want = usize::from(v == 0) | usize::from(c) << 1;
        let mut go = |v: usize, c: bool, w: bool, steps: usize| {
          b.run(&[hold(&d, v), vec![(carry, c), (write, w)]].concat(), steps);
          read(&b, &q)
        };
        // What it must not take: the opposite, before and after
        let other = usize::from(v == 0);
        assert_eq!(go(other, !c, false, 5), last, "inputs alone change nothing");
        go(v, c, false, 1);
        go(v, c, true, 1);
        assert_eq!(go(v, c, false, 1), want, "{v:#x}, carry {c}");
        assert_eq!(go(other, !c, false, 6), want, "holds");
        last = want;
      }
    }
  }

  /// Placed against the adder, with no wires in between.
  #[test]
  fn flags_of_the_adder() {
    use crate::doc;
    let (add, fl) = (add_sub(8), flags());
    let (x, y) = (2, 2);
    let (fx, fy) = (x + add.width() as usize, y + ADD_SUB_PIN - FLAGS_PIN);
    let mut board = doc::blank(70, 52);
    doc::paste(&mut board, &add, x as i64, y as i64);
    doc::paste(&mut board, &fl, fx as i64, fy as i64);
    let mut b = Bench::of(&board);
    let a = port(x, y + ADD_SUB_PIN, 8);
    let top: Vec<_> = (0..8).map(|k| (x + add_sub_top_pin(8, k), y)).collect();
    let (sub_pin, write) = ((x, y + 2), (fx + FLAGS_WRITE_PIN, fy));
    let q = port(fx + 16, fy + FLAGS_PIN, 2);
    let some = [0, 1, 2, 0x0f, 0x10, 0x55, 0x7f, 0x80, 0xab, 0xf0, 0xfe, 0xff];
    for m in some {
      for n in some {
        for sub in [false, true] {
          let sum = if sub { m + (!n & 0xff) + 1 } else { m + n };
          let held = [hold(&a, m), hold(&top, n), vec![(sub_pin, sub)]].concat();
          b.run(&[held.clone(), vec![(write, false)]].concat(), add_sub_delay(8) + 1);
          b.run(&[held.clone(), vec![(write, true)]].concat(), 1);
          b.run(&[held, vec![(write, false)]].concat(), 1);
          let want = usize::from(sum & 0xff == 0) | usize::from(sum > 0xff) << 1;
          assert_eq!(read(&b, &q), want, "{m:#x} {} {n:#x}", if sub { '-' } else { '+' });
        }
      }
    }
  }
}
