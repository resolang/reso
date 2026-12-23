//! timer.rs: A number that counts down to zero and stops there.

use super::*;

/// The timer's pins: the row of bit 0 (both sides), and the columns of tick
/// and load (top).
pub const TIMER_PIN: usize = REGISTER_PIN;
pub const TIMER_TICK_PIN: usize = 2;
pub const TIMER_LOAD_PIN: usize = 5;
/// The row of its second output, on while the count is not zero.
pub const fn timer_on_pin(bits: usize) -> usize {
  TIMER_PIN + PITCH * bits + 1
}

/// Timer: a pulse on load (top right) takes the number on the left; each pulse
/// on tick (top left) counts down by 1, and at zero it stays. The count is on
/// the right, and under it an output that is on until the count is zero.
///
/// Each bit is a block of columns, bit 0 at the left. It keeps the complement
/// of its bit, in a wire that turns over when its "toggle" is on. A tick goes
/// along the blocks as a borrow: each block passes it on if its bit is 0.
/// Load sets the toggles of the bits that differ from the number.
///
/// Three steps from load to the count, and up to bits + 3 from tick.
pub fn timer(bits: usize) -> RgbaImage {
  const BLOCK: usize = 12;
  let mut g = Grid::default();
  let on = timer_on_pin(bits); // the row of "not zero"
  let r = on + 4;
  let (one, load, borrow) = (on - 2, r + 5, r + 9); // rows across all blocks
  let first = 10;
  let x_of = |k: usize| first + BLOCK * k;
  let width = x_of(bits) + 2;
  let row = |k: usize| TIMER_PIN + PITCH * k;

  g.art(TIMER_TICK_PIN, 0, &["o", "+"]);
  g.down(TIMER_TICK_PIN, 2..=on, 's');
  g.art(TIMER_LOAD_PIN, 0, &["o", "+"]);
  g.down(TIMER_LOAD_PIN, 2..=load, 's');
  // A tick counts only while the count is not zero
  g.art(TIMER_TICK_PIN + 1, on, &["+", "&", "="]);
  g.down(TIMER_TICK_PIN + 1, on + 3..=borrow, 'o');
  g.across(TIMER_TICK_PIN + 2..=x_of(0) - 1, borrow, 'o');
  g.put(TIMER_LOAD_PIN + 1, load, '+');
  g.art(TIMER_LOAD_PIN + 2, one - 1, &["+=", "LL"]);
  for k in 0..bits {
    let x = x_of(k);
    // The number's bit comes down at the left, the count's goes up beside it
    g.down(x, row(k)..=r, 's');
    g.down(x + 2, row(k)..=r, 's');
    g.put(x - 1, row(k), '+');
    g.put(x + 3, row(k), '+');
    g.across(x + 3..=x + 8, r - 1, 's');
    g.art(x + 4, r - 3, &["=", "+"]); // the count's bit, to "not zero"
    g.down(x + 10, one + 1..=r + 1, 'L');
    g.art(x, r, &[
      ".+......=...",
      ".^....=S^...",
      ".=....^S+L..",
      ".l.=ss+S....",
      ".+&&.s.S....",
      ".....s.S....", // load crosses here
      ".....s.S....",
      "....=s.S....",
      "....+..S+&=.",
    ]);
    if k > 0 {
      g.across(x - 2..=x - 1, borrow, 'o');
    }
    g.across(x..=x + 8, borrow, 'o');
  }
  for k in 0..bits {
    g.across(0..=x_of(k) - 2, row(k), 'o');
    g.across(x_of(k) + 4..=width - 1, row(k), 'o');
  }
  g.across(TIMER_LOAD_PIN + 4..=x_of(bits - 1) + 10, one, 'L');
  g.across(TIMER_TICK_PIN + 2..=width - 1, on, 'o');
  g.across(TIMER_LOAD_PIN + 2..=x_of(bits - 1) + 8, load, 'o');
  g.finish(width, borrow + 2, 3 * bits)
}

#[cfg(test)]
mod tests {
  use super::super::tests::{hold, port, read};
  use super::*;
  use crate::components::Bench;

  #[test]
  fn timer_counts_down_to_zero_and_stops() {
    for bits in [4, 8] {
      let img = timer(bits);
      let right = img.width() as usize - 1;
      let (d, q) = (port(0, TIMER_PIN, bits), port(right, TIMER_PIN, bits));
      let (tick, load) = ((TIMER_TICK_PIN, 0), (TIMER_LOAD_PIN, 0));
      let mut b = Bench::of(&img);
      let all = (1 << bits) - 1;
      let mut go = |v: usize, pin: Option<(usize, usize)>, wait: usize| {
        let with = |on: bool| [hold(&d, v), vec![(tick, on && pin == Some(tick)), (load, on && pin == Some(load))]].concat();
        b.run(&with(false), 1);
        b.run(&with(true), 1);
        b.run(&with(false), wait);
        let n = read(&b, &q);
        b.run(&with(false), 1);
        assert_eq!(b.get((right, timer_on_pin(bits))), n > 0, "on at {n}");
        n
      };
      assert_eq!(go(all, None, 9), 0, "starts at zero");
      assert_eq!(go(all, Some(tick), bits + 3), 0, "and stays");
      // From the top all the way down, and past zero
      for start in [all, 5, 1, 0, 0x5a & all] {
        assert_eq!(go(start, Some(load), 2), start, "load");
        for n in 1..=start + 2 {
          assert_eq!(go(!start & all, Some(tick), bits + 3), start.saturating_sub(n), "{bits} bits, {n} ticks from {start}");
        }
      }
      // Loading over any count
      for n in 0..=all {
        let v = (n * 37 + 11) & all;
        assert_eq!(go(v, Some(load), 2), v);
      }
    }
  }
}
