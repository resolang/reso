//! screen.rs: A screen whose pixels are drawn by XOR, as CHIP-8's.

use super::*;

/// Pixels of the board from one pixel of the screen to the next, both ways.
pub const SCREEN_PITCH: usize = 11;
/// The row of the pin for bit 0 of the row's number (as the RAM's address).
pub const SCREEN_ROW_PIN: usize = 3;

/// One pixel. Across: hit (top) and draw (bottom). Down: the column's data
/// (left) and clear (right). The lime block is the pixel, a wire that keeps
/// itself; the sapphire wire around it is its "toggle".
///
/// toggle' = (data and draw) or (pixel and clear); pixel' = pixel XOR toggle;
/// hit' = toggle and pixel, that is, a pixel that was on is being turned off.
const PIXEL: &[&str] = &[
  "+oooooooo+o",
  "s...=.ll.l.",
  "s...&lll.l.",
  "s..s+lll.l.",
  "s.s.^lll.l.",
  "s.s.=lll+l.",
  "s.s..ll.&l.",
  "s&=ssss=&l.",
  "s+.......l.",
  "+oooooooo+o",
  "s........l.",
];

/// The columns of the draw pin, of the data pin for screen column c, and of
/// the clear pin, all at the top.
pub const fn screen_draw_pin(rows: usize) -> usize {
  4 * rows.ilog2() as usize + 4
}
pub const fn screen_data_pin(rows: usize, c: usize) -> usize {
  screen_draw_pin(rows) + 6 + SCREEN_PITCH * c
}
pub const fn screen_clear_pin(cols: usize, rows: usize) -> usize {
  screen_data_pin(rows, cols - 1) + 9
}
/// The row of the hit pin, at the right: the first pixels' top row.
pub const fn screen_hit_pin(rows: usize) -> usize {
  SCREEN_ROW_PIN + 4 * rows.ilog2() as usize + 4
}

/// Screen: a pulse on draw flips the pixels of one row (its number is on the
/// left) in the columns whose data is on (top, column 0 at the left). Hit
/// (right) pulses three steps later if that turned any pixel off. A pulse on
/// clear (top right) turns all of them off.
///
/// Set the row two steps before draw, and keep it and the data for a step after
/// it. Three steps from draw to the pixels, two from clear. `rows` is a power of 2.
pub fn screen(cols: usize, rows: usize) -> RgbaImage {
  assert!(rows.is_power_of_two() && (4..=32).contains(&rows));
  let bits = rows.ilog2() as usize;
  let mut g = Grid::default();
  let line = |j: usize| 4 + 4 * (bits - 1 - j); // each bit's column; its complement is 2 to the right
  let draw = screen_draw_pin(rows);
  let bar = draw + 2;
  let top = screen_hit_pin(rows);
  let head = top - 4;
  let bottom = top + SCREEN_PITCH * rows; // under the last pixels
  let left = screen_data_pin(rows, 0);
  let hit = left + SCREEN_PITCH * cols + 1;

  // The row's number: each bit and its complement (XOR with a constant 1) go
  // down, and each row taps its own into an AND, with draw
  g.art(1, head - 2, &["+=", "LL"]);
  for j in 0..bits {
    let (x, pin) = (line(j), SCREEN_ROW_PIN + 4 * j);
    g.across(0..=x, pin, 'o');
    g.down(x, pin + 1..=bottom - 1, 'o');
    g.art(x + 1, head, &["+.", "^="]);
    g.down(x + 2, head + 2..=bottom - 1, 's');
  }
  g.across(3..=line(0) + 1, head - 1, 'L');
  g.down(draw, 0..=bottom - 1, 'o');
  for r in 0..rows {
    let y = top + SCREEN_PITCH * r;
    for j in 0..bits {
      let (from, first) = if r >> j & 1 == 1 { (line(j), 'o') } else { (line(j) + 2, 's') };
      g.put(from + 1, y + 2 * j, first);
      g.across(from + 2..=bar - 1, y + 2 * j, 'l');
    }
    g.put(bar - 1, y + 1, 'o');
    let last = 2 * bits - 2;
    g.down(bar, y..=y + last, '+');
    g.art(bar + 1, y + last, &["&", "="]);
    g.down(bar + 2, y + last + 1..=y + 9, 'o');
    g.put(bar + 3, y + 9, 'o');
    for c in 0..cols {
      g.art(left + SCREEN_PITCH * c, y, PIXEL);
    }
    g.across(hit - 1..=hit, y, 'o');
  }
  g.down(hit, top..=bottom - SCREEN_PITCH, 'o'); // one wire: the OR of all rows
  g.put(hit + 1, top, 'o');
  for c in 0..cols {
    let x = screen_data_pin(rows, c);
    g.art(x, 0, &["o", "+"]);
    g.down(x, 2..=top - 1, 's');
    g.put(x + 9, bottom, 'l');
  }
  let clear = screen_clear_pin(cols, rows);
  g.art(clear, 0, &["o", "+"]);
  g.down(clear, 2..=top - 1, 'l');
  g.across(left + 9..=clear, bottom + 1, 'l');
  g.finish(hit + 2, bottom + 3, 4)
}

#[cfg(test)]
mod tests {
  use super::super::tests::{hold, port};
  use super::*;
  use crate::components::Bench;

  /// Random drawing, against a model of it.
  fn check(cols: usize, rows: usize, draws: usize) {
    let img = screen(cols, rows);
    let mut b = Bench::of(&img);
    let bits = rows.ilog2() as usize;
    let row = port(0, SCREEN_ROW_PIN, bits);
    let data: Vec<_> = (0..cols).map(|c| (screen_data_pin(rows, c), 0)).collect();
    let (draw, clear) = ((screen_draw_pin(rows), 0), (screen_clear_pin(cols, rows), 0));
    let hit = (img.width() as usize - 1, screen_hit_pin(rows));
    let hit = b.wire(hit);
    let pixels: Vec<Vec<usize>> = (0..rows).map(|r| (0..cols).map(|c| b.wire((screen_data_pin(rows, c) + 6, screen_hit_pin(rows) + SCREEN_PITCH * r + 3))).collect()).collect();
    let mut model = vec![vec![false; cols]; rows];
    let mut seed = 12345u32;
    let mut random = || {
      seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
      (seed >> 16) as usize
    };
    let mut hits = [0, 0];
    for n in 0..draws {
      let r = if n < rows { n } else { random() % rows };
      let on: Vec<bool> = (0..cols).map(|_| random() % 3 == 0).collect();
      let wiping = n % 13 == 12;
      let mut held = hold(&row, r);
      held.extend(data.iter().copied().zip(on.iter().copied()));
      let with = |d: bool, c: bool| [held.clone(), vec![(draw, d), (clear, c)]].concat();
      b.run(&with(false, false), 2);
      b.run(&with(!wiping, wiping), 1);
      b.run(&with(false, false), 2);
      let got_hit = b.rc.wire_state[hit];
      if wiping {
        model.iter_mut().flatten().for_each(|p| *p = false);
      } else {
        let want = (0..cols).any(|c| model[r][c] && on[c]);
        assert_eq!(got_hit, want, "hit, draw {n}");
        hits[usize::from(want)] += 1;
        (0..cols).for_each(|c| model[r][c] ^= on[c]);
      }
      b.run(&with(false, false), 1);
      assert!(!b.rc.wire_state[hit], "hit is one step");
      for (r, line) in pixels.iter().enumerate() {
        let got: Vec<bool> = line.iter().map(|&w| b.rc.wire_state[w]).collect();
        assert_eq!(got, model[r], "row {r} after draw {n}");
      }
    }
    assert!(hits[1] > 0 && (hits[0] > 0 || cols > 16), "both kinds seen: {hits:?}");
  }

  #[test]
  fn screen_draws_by_xor_and_tells_hits() {
    check(8, 8, 200);
    check(5, 4, 100);
  }

  #[test]
  fn screen_of_chip_8() {
    check(64, 32, 80);
  }
}
