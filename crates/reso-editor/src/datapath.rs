//! datapath.rs: Built-in components toward an 8-bit CPU: registers, a bus
//! gate, a selector, a bus crossing, an adder/subtractor, RAM, a program
//! counter, a decoder, a zero test, clocks and a sequencer, drawn by code.
//!
//! They share one plan, so that they connect when placed edge to edge:
//!
//! - Data runs left to right, one bit every `PITCH` rows, bit 0 at the top.
//! - Control lines come in at the top (the RAM's at the left, above its data).
//! - A part with two operands takes the second at the top, bit 0 at the
//!   right: where a register turned clockwise has its outputs.
//! - Outputs that share a wire are ORed, so a bus is just a wire: each part
//!   that may write to it goes through a gate that is off when it is not its turn.
//!
//! Time: a write is a pulse of one step. A register reads its data one step
//! after the pulse and shows it on the next, so registers written by the same
//! pulse can feed each other, as with a clock edge.

use image::RgbaImage;
use std::collections::HashMap;

use crate::components::{from_ascii, settle};

mod byte_display;
mod control_unit;
mod cpu_registers;
mod logic_unit;
mod random;
mod rom;
mod screen;
mod shifter;
mod timer;
#[cfg(test)]
pub(crate) use byte_display::read_large;
pub use byte_display::{byte_display, large_byte_display, LARGE_DOT_PIN};
pub use control_unit::{control_in_pin, control_out_pin, control_unit, control_write_pin, INSTRUCTIONS, PHASES};
pub use cpu_registers::{flags, instruction_register, FLAGS_CARRY_PIN, FLAGS_PIN, FLAGS_WRITE_PIN, INSTRUCTION_ENABLE_PIN};
pub use logic_unit::logic_unit;
pub use random::{random, RANDOM_PERIOD, RANDOM_PIN};
pub use rom::{rom, CHIP_8_DIGITS, ROM_ADDR_PIN, ROM_DATA_PIN};
pub use screen::{screen, screen_clear_pin, screen_data_pin, screen_draw_pin, screen_hit_pin, SCREEN_PITCH, SCREEN_ROW_PIN};
pub use shifter::shifter;
pub use timer::{timer, timer_on_pin, TIMER_LOAD_PIN, TIMER_PIN, TIMER_TICK_PIN};

/// Rows from one bit's pin to the next bit's.
pub const PITCH: usize = 4;

/// A drawing in progress. `put` refuses to draw one thing over another, so a
/// layout can't silently collide.
#[derive(Default)]
struct Grid(HashMap<(usize, usize), char>);

impl Grid {
  fn put(&mut self, x: usize, y: usize, c: char) {
    let old = self.0.insert((x, y), c);
    assert!(old.is_none() || old == Some(c), "({x}, {y}) is {old:?}, not {c}");
  }

  /// Rows of ASCII with their top left corner at (x, y); `.` leaves a pixel alone.
  fn art(&mut self, x: usize, y: usize, rows: &[&str]) {
    for (j, row) in rows.iter().enumerate() {
      for (i, c) in row.chars().enumerate().filter(|(_, c)| *c != '.') {
        self.put(x + i, y + j, c);
      }
    }
  }

  fn down(&mut self, x: usize, ys: std::ops::RangeInclusive<usize>, c: char) {
    for y in ys {
      self.put(x, y, c);
    }
  }

  /// A wire to the right. Where it meets a wire of another color, the two cross.
  fn across(&mut self, xs: std::ops::RangeInclusive<usize>, y: usize, c: char) {
    for x in xs {
      match self.0.get(&(x, y)) {
        Some(&o) if "oOsSlL".contains(o) && !o.eq_ignore_ascii_case(&c) => {
          self.0.insert((x, y), '+');
        }
        _ => self.put(x, y, c),
      }
    }
  }

  /// The component: boxed in white, but for the pins, and settled for `steps` steps.
  fn finish(self, w: usize, h: usize, steps: usize) -> RgbaImage {
    assert!(self.0.keys().all(|&(x, y)| x < w && y < h), "drawn outside the box");
    let edge = |x, y| x == 0 || y == 0 || x == w - 1 || y == h - 1;
    let rows: Vec<String> = (0..h).map(|y| (0..w).map(|x| *self.0.get(&(x, y)).unwrap_or(if edge(x, y) { &'#' } else { &'.' })).collect()).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    settle(&from_ascii(&rows), steps)
  }
}

/// From a write wire (its row is the first), the two lines that run down a
/// column of memory bits: "load" (lime, a copy) and "keep" (sapphire, its
/// complement, by XOR with a constant 1). One step.
const LOAD_KEEP: &[&str] = &[
  "oooo...",
  "+.L+^=S",
  "=.LLL.S",
  "l..+=.S",
];

/// The rows of a register's first bit pin.
pub const REGISTER_PIN: usize = 7;

/// A register of `bits` bits: data on the left, outputs on the right, write on
/// top. Each bit is a wire that feeds itself: Q' = (D and load) or (Q and keep).
/// Two steps from the write pulse to the outputs.
pub fn register(bits: usize) -> RgbaImage {
  let mut g = Grid::default();
  draw_register(&mut g, 0, bits);
  g.finish(9, 5 + PITCH * bits + 1, 4)
}

/// A register's insides, from column x.
fn draw_register(g: &mut Grid, x: usize, bits: usize) {
  g.put(x + 1, 0, 'o');
  g.art(x + 1, 1, LOAD_KEEP);
  for k in 0..bits {
    g.art(x, 5 + PITCH * k, &[
      ".l.....S.",
      ".l+&=..S.",
      "o+o.=oo+o",
      ".l..=&+S.",
    ]);
  }
}

/// The row of a gate's first bit pin.
pub const GATE_PIN: usize = 4;

/// A gate for `bits` bits: the outputs (right) are the inputs (left) while
/// enable (top) is on, else off. One step.
pub fn gate(bits: usize) -> RgbaImage {
  let mut g = Grid::default();
  g.art(1, 0, &["o", "+"]);
  for k in 0..bits {
    g.art(0, 2 + PITCH * k, &[
      ".l....",
      ".l+&=.",
      "o+o.=o",
      ".l....",
    ]);
  }
  g.finish(6, 2 + PITCH * bits + 1, 2)
}

/// The row of the adder's first bit pin, and the column of its top pin for bit 0.
pub const ADD_SUB_PIN: usize = 10;
pub const fn add_sub_top_pin(bits: usize, k: usize) -> usize {
  2 + PITCH * (bits - 1 - k)
}

/// The most steps the adder takes: one for b, one for the first half adders,
/// one per bit for the carry, and one for the last sum.
#[cfg(test)]
pub const fn add_sub_delay(bits: usize) -> usize {
  bits + 3
}

/// Adder and subtractor: a (left) plus b (top), or minus b while subtract
/// (left, above a) is on. Sum on the right, and under it the carry out (in a
/// subtraction, on when there was no borrow).
///
/// Subtracting adds b's complement (b XOR subtract) and 1 (subtract is also
/// the carry in). Each bit is two half adders; the carry runs down.
pub fn add_sub(bits: usize) -> RgbaImage {
  let mut g = Grid::default();
  let top = ADD_SUB_PIN - 2; // row 0 of bit 0
  let fa = add_sub_top_pin(bits, 0) + 3; // the adders' first column
  let carry = fa + 5;
  // Subtract comes in, orange as every pin, and turns lime (a crossing may)
  // b, and b XOR subtract under the subtract line; then down to its bit
  for k in 0..bits {
    let x = add_sub_top_pin(bits, k);
    g.art(x, 0, &["o.", "o.", "o.", "o+", ".^", ".="]);
    g.down(x + 1, 6..=top + PITCH * k + 4, 's');
  }
  g.art(0, 2, &["o+"]);
  g.across(add_sub_top_pin(bits, bits - 1)..=carry, 2, 'l');
  g.down(carry, 3..=top + 1, 'l');
  for k in 0..bits {
    let y = top + PITCH * k;
    g.across(add_sub_top_pin(bits, k) + 1..=fa - 1, y + 4, 's');
    g.across(0..=fa - 1, y + 2, 'o');
    g.art(fa, y + 2, &[
      "+^=oo+^=o",
      "+....&...",
      "+&====...",
      ".....s...",
    ]);
  }
  // The last carry goes out
  let y = top + PITCH * bits + 1;
  g.art(carry + 1, y, &["s+o"]);
  g.finish(fa + 9, y + 2, 3 * bits)
}

/// The RAM: words, and bits in a word.
pub const RAM_WORDS: usize = 16;
pub const RAM_BITS: usize = 8;
const RAM_ADDR: usize = 4;
/// The rows of its pins: address bit 0, write, and data bit 0.
pub const RAM_ADDR_PIN: usize = 3;
pub const RAM_WRITE_PIN: usize = RAM_ADDR_PIN + 4 * RAM_ADDR + 6;
pub const RAM_DATA_PIN: usize = RAM_WRITE_PIN + 9;

/// RAM, 16 bytes: address, write and data in on the left, data out on the
/// right. The outputs always show the byte at the address.
///
/// Each word is a block of columns. At the top, the address bits and their
/// complements run across, and each word taps its own four into an AND, its
/// select line. Select AND write gives the word's load and keep lines, as in
/// `register`. Under them each bit has a data line in, its cell, and a line
/// out, which every word's bit joins through an AND with its select line.
pub fn ram() -> RgbaImage {
  ram_holding(&[])
}

/// The RAM with these bytes in it, from address 0 up.
pub fn ram_holding(bytes: &[u8]) -> RgbaImage {
  assert!(bytes.len() <= RAM_WORDS);
  const WORD: usize = 12; // columns per word
  const ROW: usize = 2 * PITCH; // rows per bit
  let fan = 2 * RAM_BITS + 1; // columns for the data wires to spread out
  let word_x = |w: usize| fan + WORD * w;
  let end = word_x(RAM_WORDS);
  let width = end + fan;
  let mut g = Grid::default();

  let select = draw_select(&mut g, word_x);
  let (write, load) = (RAM_WRITE_PIN, RAM_WRITE_PIN + 4);
  let cells = load + 5; // a row apart, or the constant 1 would drive data line 0
  for w in 0..RAM_WORDS {
    let x = word_x(w);
    g.across(x + 3..=x + 11, select, 'l');
    g.down(x + 3, select..=write + 1, 'l');
    g.down(x + 11, select..=cells + ROW * RAM_BITS - 2, 'l');
    g.art(x + 2, write + 1, &["+", "&", "="]);
    g.art(x + 1, load, LOAD_KEEP);
    g.down(x + 1, cells - 1..=cells + ROW * RAM_BITS - 2, 'l');
    g.down(x + 7, cells - 1..=cells + ROW * RAM_BITS - 2, 'S');
    for k in 0..RAM_BITS {
      let y = cells + ROW * k;
      g.0.insert((x + 7, y + 2), '+'); // the bit crosses its keep line
      g.art(x + 2, y + 1, &[
        "+&.......",
        ".&=oo.oo+",
        "..=&+..&&",
        ".......=.",
      ]);
      if bytes.get(w).is_some_and(|b| b >> k & 1 == 1) {
        g.0.insert((x + 5, y + 2), 'O');
      }
    }
  }
  g.across(0..=word_x(RAM_WORDS - 1) + 3, write, 'o');
  // Data: pins every PITCH rows, spread out to the cells and back
  assert_eq!(cells, RAM_DATA_PIN);
  for k in 0..RAM_BITS {
    let (pin, y) = (cells + PITCH * k, cells + ROW * k);
    let lane = 1 + 2 * (RAM_BITS - 1 - k);
    g.across(0..=lane, pin, 'o');
    g.down(lane, pin..=y, 'o');
    g.across(lane..=word_x(RAM_WORDS - 1) + 2, y, 'o');
    let (out, lane) = (y + 5, width - 1 - lane);
    g.across(word_x(0) + 9..=lane, out, 'o');
    g.down(lane, pin..=out, 'o');
    g.across(lane..=width - 1, pin, 'o');
  }
  g.finish(width, cells + ROW * RAM_BITS, 12)
}

/// The columns of the counter's write pin.
pub const fn counter_write_pin(bits: usize) -> usize {
  2 * bits + 10
}

/// The most steps from a write pulse (or a change of jump) until a counter's
/// next value is ready: the register, the carry, and the gates.
#[cfg(test)]
pub const fn counter_delay(bits: usize) -> usize {
  bits + 4
}

/// Program counter: each write pulse (top right) adds 1, or, while jump (top
/// left) is on, takes the number on the left instead. The count is on the right.
///
/// On top, the number to jump to goes through a gate to a register. Under
/// them, right to left, the register's output goes through an incrementer and
/// a second gate, on while jump is off, and back up to the register.
pub fn counter(bits: usize) -> RgbaImage {
  let mut g = Grid::default();
  let reg = 2 * bits + 9; // the register's first column
  let pin = |k: usize| REGISTER_PIN + PITCH * k;
  let keep_row = 5 + PITCH * bits + 1;
  let low = keep_row + 3; // the lower half's first row
  let low_pin = |k: usize| low + 2 + PITCH * k;

  // Jump: "load" opens the upper gate, and "keep" goes down to open the lower
  g.put(1, 0, 'o');
  g.art(1, 1, LOAD_KEEP);
  for k in 0..bits {
    g.art(0, 5 + PITCH * k, &[
      ".l....",
      ".l+&=.",
      "o+o.=o",
      ".l....",
    ]);
  }
  g.down(7, 5..=keep_row, 'S');
  draw_register(&mut g, reg, bits);

  // Between the halves, a lane per bit on each side; it joins its row at each
  // end by a crossing, and crosses the others
  let left = |k: usize| 9 + 2 * k;
  let right = |k: usize| reg + 11 + 2 * k; // clear of the constant 1
  for k in 0..bits {
    for x in [left(k), right(k)] {
      g.put(x, pin(k) + 1, '+');
      g.down(x, pin(k) + 2..=low_pin(k) - 2, 'l');
      g.put(x, low_pin(k) - 1, '+');
    }
  }
  let width = right(bits) + 1;
  for k in 0..bits {
    g.across(6..=reg - 1, pin(k), 'o');
    g.across(reg + 9..=width - 1, pin(k), 'o');
    g.across(left(k)..=reg - 1, low_pin(k), 'o');
    g.across(reg + 11..=right(k), low_pin(k), 'o');
  }

  // The lower half, right to left: + 1 (a half adder per bit, the first
  // carry a constant 1), then the gate
  g.across(8..=reg + 4, keep_row, 'S');
  g.down(reg + 4, keep_row + 1..=low + PITCH * bits - 1, 'S');
  g.art(reg + 8, low - 1, &["=+", "LL"]);
  for k in 0..bits {
    let y = low + PITCH * k;
    g.0.insert((reg + 4, y + 2), '+'); // the next value crosses the keep line
    // out  = & (in, keep)   = ^ (count, carry)
    g.art(reg, y + 1, &[
      ".=&+.......",
      "o=.o+oo=^+o",
    ]);
    g.put(reg + 9, y + 1, if k == 0 { 'L' } else { 's' });
    if k + 1 < bits {
      g.art(reg + 9, y + 3, &["&", "="]);
    }
  }
  g.finish(width, low + PITCH * bits + 1, 3 * bits + 12)
}

/// Columns from one output of the decoder to the next.
pub const DECODER_PITCH: usize = 2 * PITCH;
/// The decoder's output for number n: its column on the bottom edge.
pub const fn decoder_pin(n: usize) -> usize {
  13 + DECODER_PITCH * n
}

/// The address part of the RAM and the decoder: a constant 1 down the left,
/// each address bit (pins on the left) with its two lines across, the bit and
/// its complement, and for each n < 16, with its first column at `word_x(n)`,
/// taps on the four lines that are on when the address is n, into an AND.
/// Returns the row under the ANDs' outputs. Two steps.
fn draw_select(g: &mut Grid, word_x: impl Fn(usize) -> usize) -> usize {
  g.art(2, 1, &["+=", "LL"]);
  for j in 0..RAM_ADDR {
    let y = RAM_ADDR_PIN + 4 * j;
    g.down(2, y..=y + if j + 1 < RAM_ADDR { 3 } else { 1 }, 'L');
    g.across(0..=4, y, 'o');
    g.art(3, y, &["..+=", "+^..", ".^=."]);
  }
  let bar = RAM_ADDR_PIN + 4 * RAM_ADDR;
  for n in 0..1 << RAM_ADDR {
    let x = word_x(n);
    // A tap per address bit: its line's color at first, then lime
    for j in 0..RAM_ADDR {
      let (from, first) = if n >> j & 1 == 1 { (0, 'o') } else { (2, 's') };
      let from = RAM_ADDR_PIN + 4 * j + from;
      for y in from + 1..bar {
        g.put(x + 2 + 2 * j, y, if y == from + 1 { first } else { 'l' });
      }
    }
    g.art(x + 2, bar, &["+++++++", "&&&&&&&", "...=..."]);
  }
  let end = word_x((1 << RAM_ADDR) - 1) + 8;
  for j in 0..RAM_ADDR {
    let y = RAM_ADDR_PIN + 4 * j;
    g.across(7..=end, y, 'o');
    g.across(6..=end, y + 2, 's');
  }
  bar + 3
}

/// Decoder: four bits in (left, bit 0 on top) turn on one of 16 outputs
/// (bottom, 0 on the left). Two steps.
pub fn decoder() -> RgbaImage {
  let mut g = Grid::default();
  let first = decoder_pin(0) - 5;
  let y = draw_select(&mut g, |n| first + DECODER_PITCH * n);
  for n in 0..16 {
    g.down(decoder_pin(n), y..=y + 1, 'o');
  }
  g.finish(decoder_pin(15) + 5, y + 2, 6)
}

/// The row of the zero test's first bit pin; its output is on the same row.
pub const ZERO_PIN: usize = 2;

/// Zero test: on (right) while all the inputs (left) are off. An OR of them
/// all, then NOT. Two steps.
pub fn zero_test(bits: usize) -> RgbaImage {
  let mut g = Grid::default();
  for k in 0..bits {
    g.put(0, ZERO_PIN + PITCH * k, 'o');
  }
  g.down(1, ZERO_PIN..=ZERO_PIN + PITCH * (bits - 1), '+');
  g.art(2, ZERO_PIN, &["=s+^=o", ".LL...", ".+=..."]);
  g.finish(8, ZERO_PIN + PITCH * (bits - 1) + 3, 4)
}

/// Clock: one pulse going around `period` wires (an even number), in two rows.
/// The output is on for one step in `period`.
pub fn clock(period: usize) -> RgbaImage {
  let mut g = Grid::default();
  let last = draw_ring(&mut g, period);
  g.art(last + 1, 4, &["+=oo"]);
  g.finish(last + 5, 6, 0)
}

/// The clocks' ring, in rows 1 to 4. Returns the column of its last wires.
fn draw_ring(g: &mut Grid, period: usize) -> usize {
  assert!(period.is_multiple_of(2) && period >= 4);
  let n = period / 2;
  let last = 1 + 3 * (n - 1);
  for i in 0..n {
    let x = 1 + 3 * i;
    g.put(x, 1, if i == 0 { 'S' } else { 's' });
    g.put(x, 4, 's');
    if i + 1 < n {
      g.art(x + 1, 1, &["+="]); // the upper row goes right, the lower left
      g.art(x + 1, 4, &["=+"]);
    }
  }
  g.art(last, 2, &["+", "="]);
  g.art(1, 2, &["=", "+"]);
  last
}

/// The clock with a stop: how long after a write pulse the next pulse comes,
/// and the rows of its pins.
pub const WRITE_TO_NEXT: usize = 8;
pub const STOP_PIN: usize = 12;
pub const CLOCK_WRITE_PIN: usize = 6;
pub const CLOCK_NEXT_PIN: usize = 10;

/// Clock with a stop: each period gives a pulse on write (upper right), then
/// `WRITE_TO_NEXT` steps later one on next (lower right). Neither comes while
/// stop (left) is on; the ring under them keeps turning.
///
/// Two pulses, since what is written must stay a few steps after its write
/// (the RAM's address, for one): write stores, and next moves the machine on.
pub fn stop_clock(period: usize) -> RgbaImage {
  let n = period / 2;
  assert!(n > WRITE_TO_NEXT + 2);
  let mut g = Grid::default();
  let last = draw_ring(&mut g, period);
  let width = last + 5;
  // The lower row goes left, a column per step, so next is left of write
  let write = 1 + 3 * (n - 2);
  let next = write - 3 * WRITE_TO_NEXT;
  // Run: the complement of stop, along the bottom
  g.art(0, STOP_PIN, &["oo+^=", ".SS..", ".+=.."]);
  g.across(5..=write, STOP_PIN, 'L');
  for (x, y) in [(write, CLOCK_WRITE_PIN), (next, CLOCK_NEXT_PIN)] {
    g.down(x, 5..=y - 1, 's');
    g.art(x, y, &["+&="]);
    g.down(x, y + 1..=STOP_PIN, 'L');
  }
  for (x, y) in [(write, CLOCK_WRITE_PIN), (next, CLOCK_NEXT_PIN)] {
    g.across(x + 3..=width - 1, y, 'o');
  }
  g.finish(width, STOP_PIN + 4, 0)
}

/// Sequencer: one of its outputs (right) is on at a time, the top one first;
/// each write pulse (top) moves on to the one below, and from the last back to
/// the first. Two steps, as a register: it is one whose bits each take the
/// value of the bit above.
pub fn sequencer(phases: usize) -> RgbaImage {
  let mut g = Grid::default();
  let x = 2;
  g.put(x + 1, 0, 'o');
  g.art(x + 1, 1, LOAD_KEEP);
  let bottom = 5 + PITCH * phases;
  for k in 0..phases {
    let y = 5 + PITCH * k;
    g.art(x, y, &[
      ".loo...S.",
      ".l+&...S.",
      ".l.==oo+o",
      ".l..=&+S.",
    ]);
    g.put(x + 4, y + 4, 'o'); // down to the next bit
  }
  g.0.insert((x + 5, 7), 'O'); // the first is on
  // The last bit goes around the left, back to the first
  g.across(x - 1..=x + 3, bottom, 'o');
  g.down(x - 1, 5..=bottom, 'o');
  g.across(x - 1..=x + 1, 5, 'o');
  g.finish(x + 9, bottom + 2, 6)
}

/// Selector: a (left), or b (top) while select (left, above a) is on. Its pins
/// are where the adder's are. Two steps for select, one for a and b.
///
/// b goes through its gate at the top, and down to its bit's row, where a
/// joins it through a gate that is on while select is off.
pub fn selector(bits: usize) -> RgbaImage {
  let mut g = Grid::default();
  let top = ADD_SUB_PIN - 2;
  let not = add_sub_top_pin(bits, 0) + 4;
  let c = not + 3; // the column of select's complement
  for k in 0..bits {
    let x = add_sub_top_pin(bits, k);
    g.art(x, 0, &["o.", "o.", "o.", "o+", ".&", ".="]);
    g.down(x + 1, 6..=top + PITCH * k + 3, 's');
  }
  g.art(0, 2, &["o+"]);
  g.across(add_sub_top_pin(bits, bits - 1)..=not - 1, 2, 'l');
  g.art(not, 2, &["+^=", "SS.", "+=."]);
  g.down(c, 2..=top + PITCH * bits, 'L');
  for k in 0..bits {
    let y = top + PITCH * k;
    g.across(0..=c + 1, y + 2, 'o');
    g.across(add_sub_top_pin(bits, k) + 1..=c + 3, y + 3, 's');
    g.art(c + 1, y + 1, &[
      "+&=...",
      "..=.oo",
      "...+o.",
    ]);
  }
  g.finish(c + 7, top + PITCH * bits + 2, 4)
}

/// Bus crossing: one number goes left to right, another top to bottom (bit 0
/// at the right). No delay: it is only wires.
pub fn bus_crossing(bits: usize) -> RgbaImage {
  let mut g = Grid::default();
  let (w, h) = (PITCH * bits + 1, GATE_PIN + PITCH * bits);
  for k in 0..bits {
    let x = add_sub_top_pin(bits, k);
    // Sapphire inside, or the two would touch at the corners of a crossing
    for (y, c) in [(0, 'o'), (1, '+'), (h - 2, '+'), (h - 1, 'o')] {
      g.put(x, y, c);
    }
    g.down(x, 2..=h - 3, 's');
  }
  for k in 0..bits {
    g.across(0..=w - 1, GATE_PIN + PITCH * k, 'o');
  }
  g.finish(w, h, 0)
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::components::Bench;

  /// The pins of a number, bit 0 first: at column x, from row y.
  pub(super) fn port(x: usize, y: usize, bits: usize) -> Vec<(usize, usize)> {
    (0..bits).map(|k| (x, y + PITCH * k)).collect()
  }

  pub(super) fn hold(pins: &[(usize, usize)], v: usize) -> Vec<((usize, usize), bool)> {
    pins.iter().enumerate().map(|(k, &p)| (p, v >> k & 1 == 1)).collect()
  }

  pub(super) fn read(b: &Bench, pins: &[(usize, usize)]) -> usize {
    pins.iter().enumerate().map(|(k, &p)| usize::from(b.get(p)) << k).sum()
  }

  #[test]
  #[ignore = "writes a PNG of each component to $RESO_PARTS"]
  fn save_parts() {
    let dir = std::env::var("RESO_PARTS").expect("set RESO_PARTS");
    for c in crate::components::builtins() {
      c.img.save(format!("{dir}/{}.png", c.name)).expect("save");
    }
  }

  #[test]
  fn everything_starts_settled() {
    for (name, img) in [("bit", register(1)), ("register", register(8)), ("gate", gate(8)), ("add_sub", add_sub(8)), ("ram", ram()), ("counter 4", counter(4)), ("counter 8", counter(8)), ("decoder", decoder()), ("zero", zero_test(8)), ("sequencer", sequencer(4)), ("selector 4", selector(4)), ("selector 8", selector(8)), ("crossing", bus_crossing(8)), ("register 4", register(4)), ("gate 4", gate(4)), ("screen", screen(8, 8)), ("timer", timer(8))] {
      let mut b = Bench::of(&img);
      let before = b.rc.wire_state.clone();
      b.run(&[], 3);
      assert_eq!(b.rc.wire_state, before, "{name}");
    }
  }

  /// A part must leave its inputs to whoever drives them.
  #[test]
  fn nothing_drives_its_own_inputs() {
    let top: Vec<_> = (0..8).map(|k| (add_sub_top_pin(8, k), 0)).collect();
    for (name, img, ins) in [
      ("register", register(8), [port(0, REGISTER_PIN, 8), vec![(1, 0)]].concat()),
      ("gate", gate(8), [port(0, GATE_PIN, 8), vec![(1, 0)]].concat()),
      ("add_sub", add_sub(8), [port(0, ADD_SUB_PIN, 8), top.clone(), vec![(0, 2)]].concat()),
      ("counter", counter(8), [port(0, REGISTER_PIN, 8), vec![(1, 0), (counter_write_pin(8), 0)]].concat()),
      ("decoder", decoder(), port(0, RAM_ADDR_PIN, RAM_ADDR)),
      ("zero", zero_test(8), port(0, ZERO_PIN, 8)),
      ("clock", clock(32), vec![]),
      ("stop clock", stop_clock(32), vec![(0, STOP_PIN)]),
      ("sequencer", sequencer(4), vec![(3, 0)]),
      ("selector", selector(8), [port(0, ADD_SUB_PIN, 8), top.clone(), vec![(0, 2)]].concat()),
      ("crossing", bus_crossing(8), [port(0, GATE_PIN, 8), top.clone()].concat()),
      ("screen", screen(8, 8), [port(0, SCREEN_ROW_PIN, 3), (0..8).map(|c| (screen_data_pin(8, c), 0)).collect(), vec![(screen_draw_pin(8), 0), (screen_clear_pin(8, 8), 0)]].concat()),
      ("timer", timer(8), [port(0, TIMER_PIN, 8), vec![(TIMER_TICK_PIN, 0), (TIMER_LOAD_PIN, 0)]].concat()),
      ("random", random(), vec![]),
      ("ram", ram(), [port(0, RAM_ADDR_PIN, RAM_ADDR), port(0, RAM_DATA_PIN, 8), vec![(0, RAM_WRITE_PIN)]].concat()),
    ] {
      let b = Bench::of(&img);
      for pin in ins {
        let group = b.rc.wg.wire_to_group[b.wire(pin)];
        for &w in &b.rc.wg.group_to_wires[group] {
          assert!(b.rc.im.wire_inc_outputs[w].is_empty(), "{name}: the input at {pin:?} is driven from inside");
        }
      }
      // And every pin is orange, so that parts connect
      let (w, h) = img.dimensions();
      for (x, y, px) in img.enumerate_pixels().filter(|(x, y, _)| *x == 0 || *y == 0 || *x == w - 1 || *y == h - 1) {
        let c = crate::doc::WireColor::of(crate::doc::resel_of(*px));
        assert!(matches!(c, None | Some(crate::doc::WireColor::Orange)), "{name}: pin at ({x}, {y})");
      }
    }
  }

  #[test]
  fn register_loads_on_a_pulse_and_holds() {
    for bits in [1, 4, 8] {
      let (d, q, w) = (port(0, REGISTER_PIN, bits), port(8, REGISTER_PIN, bits), (1, 0));
      let mut b = Bench::of(&register(bits));
      let all = (1 << bits) - 1;
      let mut last = 0;
      for v in [0xa5 & all, 0x5a & all, all, 0, 1] {
        // Data alone changes nothing
        let data = hold(&d, v);
        b.run(&[data.clone(), vec![(w, false)]].concat(), 5);
        assert_eq!(read(&b, &q), last);
        // A pulse of one step, and the data one step longer
        b.run(&[data.clone(), vec![(w, true)]].concat(), 1);
        b.run(&[data, vec![(w, false)]].concat(), 1);
        assert_eq!(read(&b, &q), v);
        b.run(&[hold(&d, !v & all), vec![(w, false)]].concat(), 9);
        assert_eq!(read(&b, &q), v, "holds");
        last = v;
      }
    }
  }

  #[test]
  fn gate_passes_only_while_enabled() {
    for bits in [4, 8] {
      let (d, q) = (port(0, GATE_PIN, bits), port(5, GATE_PIN, bits));
      let mut b = Bench::of(&gate(bits));
      for v in 0..1 << bits {
        for on in [false, true] {
          b.run(&[hold(&d, v), vec![((1, 0), on)]].concat(), 1);
          assert_eq!(read(&b, &q), if on { v } else { 0 });
        }
      }
    }
  }

  #[test]
  fn add_sub_adds_and_subtracts() {
    let img = add_sub(8);
    let right = img.width() as usize - 1;
    let (a, s) = (port(0, ADD_SUB_PIN, 8), port(right, ADD_SUB_PIN, 9));
    // (The carry out is one row up from where a ninth bit would be)
    let carry = (right, s[8].1 - 1);
    let top: Vec<_> = (0..8).map(|k| (add_sub_top_pin(8, k), 0)).collect();
    let mut b = Bench::of(&img);
    let interesting = [0, 1, 2, 3, 0x0f, 0x10, 0x55, 0x7f, 0x80, 0xaa, 0xc3, 0xfe, 0xff];
    for x in interesting {
      for y in interesting {
        for sub in [false, true] {
          let held = [hold(&a, x), hold(&top, y), vec![((0, 2), sub)]].concat();
          b.run(&held, add_sub_delay(8));
          let want = if sub { x + (!y & 0xff) + 1 } else { x + y };
          let got = read(&b, &s[..8]) | usize::from(b.get(carry)) << 8;
          assert_eq!(got, want, "{x:#x} {} {y:#x}", if sub { '-' } else { '+' });
        }
      }
    }
  }

  #[test]
  fn ram_keeps_every_byte_apart() {
    let img = ram();
    let right = img.width() as usize - 1;
    let (addr, write) = (port(0, RAM_ADDR_PIN, RAM_ADDR), (0, RAM_WRITE_PIN));
    let (d, q) = (port(0, RAM_DATA_PIN, 8), port(right, RAM_DATA_PIN, 8));
    let mut b = Bench::of(&img);
    let mut go = |a: usize, v: usize, w: bool| {
      let held = [hold(&addr, a), hold(&d, v)].concat();
      b.run(&[held.clone(), vec![(write, false)]].concat(), 3); // the address settles
      if w {
        b.run(&[held.clone(), vec![(write, true)]].concat(), 1);
      }
      b.run(&[held, vec![(write, false)]].concat(), 4);
      read(&b, &q)
    };
    let byte = |a: usize| (a * 37 + 0x5b) & 0xff;
    for a in 0..RAM_WORDS {
      assert_eq!(go(a, 0xff, false), 0, "empty at first");
    }
    for a in 0..RAM_WORDS {
      assert_eq!(go(a, byte(a), true), byte(a), "written");
    }
    for a in (0..RAM_WORDS).rev() {
      assert_eq!(go(a, !byte(a) & 0xff, false), byte(a), "kept at {a}");
    }
    assert_eq!(go(5, 0, true), 0, "overwritten");
    assert_eq!(go(4, 0, false), byte(4));
  }

  #[test]
  fn counter_counts_and_jumps() {
    for bits in [4, 8] {
      let img = counter(bits);
      let (j, q) = (port(0, REGISTER_PIN, bits), port(img.width() as usize - 1, REGISTER_PIN, bits));
      let (jump, write) = ((1, 0), (counter_write_pin(bits), 0));
      let mut b = Bench::of(&img);
      let size = 1 << bits;
      // The least it may be given: jump and its number held until the write is done
      let mut go = |to: Option<usize>| {
        let held = [hold(&j, to.unwrap_or(size - 1)), vec![(jump, to.is_some())]].concat();
        b.run(&[held.clone(), vec![(write, false)]].concat(), counter_delay(bits));
        b.run(&[held.clone(), vec![(write, true)]].concat(), 1);
        b.run(&[held, vec![(write, false)]].concat(), 1);
        read(&b, &q)
      };
      for n in 1..=size + 3 {
        assert_eq!(go(None), n % size, "{bits} bits, count");
      }
      for to in [0, size - 1, 5, 10, size / 2 - 1] {
        assert_eq!(go(Some(to)), to, "{bits} bits, jump");
        assert_eq!(go(None), (to + 1) % size, "{bits} bits, on from {to}");
      }
    }
  }

  #[test]
  fn decoder_turns_on_one_output() {
    let img = decoder();
    let bottom = img.height() as usize - 1;
    let mut b = Bench::of(&img);
    for n in (0..16).chain([0, 15, 0, 5, 10]) {
      b.run(&hold(&port(0, RAM_ADDR_PIN, 4), n), 2);
      for m in 0..16 {
        assert_eq!(b.get((decoder_pin(m), bottom)), m == n, "output {m} for {n}");
      }
    }
  }

  #[test]
  fn zero_test_sees_every_bit() {
    let mut b = Bench::of(&zero_test(8));
    for v in 0..256 {
      b.run(&hold(&port(0, ZERO_PIN, 8), v), 2);
      assert_eq!(b.get((7, ZERO_PIN)), v == 0, "{v}");
    }
  }

  #[test]
  fn clock_pulses_once_a_period() {
    let img = clock(32);
    let out = (img.width() as usize - 1, 4);
    let mut b = Bench::of(&img);
    let on: Vec<usize> = (0..128).filter(|_| { b.run(&[], 1); b.get(out) }).collect();
    assert_eq!(on.len(), 4);
    assert!(on.windows(2).all(|w| w[1] - w[0] == 32), "{on:?}");
  }

  #[test]
  fn selector_picks_one() {
    for bits in [4, 8] {
      let img = selector(bits);
      let (a, q) = (port(0, ADD_SUB_PIN, bits), port(img.width() as usize - 1, ADD_SUB_PIN, bits));
      let top: Vec<_> = (0..bits).map(|k| (add_sub_top_pin(bits, k), 0)).collect();
      let mut b = Bench::of(&img);
      let all = (1 << bits) - 1;
      for x in 0..=all {
        for y in [0, all, x, !x & all, (x * 37 + 11) & all] {
          for sel in [false, true] {
            b.run(&[hold(&a, x), hold(&top, y), vec![((0, 2), sel)]].concat(), 2);
            assert_eq!(read(&b, &q), if sel { y } else { x }, "{x:#x} or {y:#x}, select {sel}");
          }
        }
      }
    }
  }

  #[test]
  fn bus_crossing_keeps_both_apart() {
    let img = bus_crossing(8);
    let (right, bottom) = (img.width() as usize - 1, img.height() as usize - 1);
    let column = |y: usize| -> Vec<_> { (0..8).map(|k| (add_sub_top_pin(8, k), y)).collect() };
    let mut b = Bench::of(&img);
    for v in 0..256 {
      let w = (v * 37 + 11) & 0xff;
      // Only wires: both ends of a line are one signal, and no other
      for (pins, n) in [(port(0, GATE_PIN, 8), v), (column(0), w)] {
        for (pin, on) in hold(&pins, n) {
          let g = b.rc.wg.wire_to_group[b.wire(pin)];
          for wi in b.rc.wg.group_to_wires[g].clone() {
            b.rc.wire_state[wi] = on;
          }
        }
      }
      assert_eq!((read(&b, &port(right, GATE_PIN, 8)), read(&b, &column(bottom))), (v, w));
    }
    b.run(&[], 1);
    assert_eq!(read(&b, &port(right, GATE_PIN, 8)), 0, "nothing holds it");
  }

  #[test]
  fn sequencer_moves_on_at_each_pulse() {
    let img = sequencer(4);
    let q = port(img.width() as usize - 1, REGISTER_PIN, 4);
    let mut b = Bench::of(&img);
    assert_eq!(read(&b, &q), 1);
    for n in 1..=9 {
      b.run(&[((3, 0), true)], 1);
      b.run(&[((3, 0), false)], 1);
      for _ in 0..7 {
        assert_eq!(read(&b, &q), 1 << (n % 4), "after {n} pulses");
        b.run(&[((3, 0), false)], 1);
      }
    }
  }

  #[test]
  fn stop_clock_pulses_twice_a_period_until_stopped() {
    let img = stop_clock(32);
    let right = img.width() as usize - 1;
    let (write, next, stop) = ((right, CLOCK_WRITE_PIN), (right, CLOCK_NEXT_PIN), (0, STOP_PIN));
    let mut b = Bench::of(&img);
    let mut watch = |on: bool, steps: usize| {
      let (mut w, mut n) = (vec![], vec![]);
      for t in 0..steps {
        b.run(&[(stop, on)], 1);
        if b.get(write) { w.push(t) }
        if b.get(next) { n.push(t) }
      }
      (w, n)
    };
    let (w, n) = watch(false, 96);
    assert_eq!((w.len(), n.len()), (3, 3));
    assert!(w.windows(2).all(|p| p[1] - p[0] == 32), "{w:?}");
    assert!(w.iter().zip(&n).all(|(w, n)| n - w == WRITE_TO_NEXT), "{w:?} {n:?}");
    assert_eq!(watch(true, 96), (vec![], vec![]), "stopped");
    assert_eq!(watch(false, 96), (w, n), "and on again, in time");
  }

  /// The clock's next pulse moves the sequencer on, so that each write pulse
  /// comes while one phase is on, and that phase stays on well after it.
  #[test]
  fn a_clock_steps_a_sequencer() {
    use crate::doc;
    let (clock, seq) = (stop_clock(32), sequencer(4));
    let mut board = doc::blank(90, 60);
    doc::paste(&mut board, &clock, 2, 2);
    let (right, row) = (2 + clock.width(), 2 + CLOCK_NEXT_PIN as u32);
    let (sx, sy) = (right + 3, row + 3);
    doc::paste(&mut board, &seq, sx as i64, sy as i64);
    let orange = doc::px_of(reso::Resel::from("o"));
    (right..=sx + 3).for_each(|x| board.put_pixel(x, row, orange));
    (row..sy).for_each(|y| board.put_pixel(sx + 3, y, orange));
    let mut b = Bench::of(&board);
    let q = port((sx + seq.width()) as usize - 1, sy as usize + REGISTER_PIN, 4);
    let write = (right as usize - 1, 2 + CLOCK_WRITE_PIN);
    let mut seen = vec![];
    let mut history = vec![];
    for _ in 0..32 * 9 {
      b.run(&[], 1);
      history.push((b.get(write), read(&b, &q)));
    }
    for (t, &(w, phase)) in history.iter().enumerate().filter(|(_, h)| h.0) {
      assert!(w && phase.count_ones() == 1);
      assert!(history[t..].iter().take(WRITE_TO_NEXT + 2).all(|h| h.1 == phase), "steady after the write at {t}");
      seen.push(phase);
    }
    assert_eq!(seen, [1, 2, 4, 8, 1, 2, 4, 8, 1]);
  }

  /// Placed edge to edge they connect: b's register turned clockwise on top of
  /// the adder, a's at its left, and the sum wired back to a. Each pulse adds b.
  #[test]
  fn an_accumulator_from_parts() {
    use crate::doc;
    let (reg, add) = (register(8), add_sub(8));
    let top_reg = doc::turn_image(&reg, doc::Turn::Cw);
    let (x, y) = (40i64, 24i64); // the adder's corner
    let mut board = doc::blank(130, 100);
    doc::paste(&mut board, &add, x, y);
    let ax = x - reg.width() as i64;
    let ay = y + ADD_SUB_PIN as i64 - REGISTER_PIN as i64;
    doc::paste(&mut board, &reg, ax, ay);
    // Turned clockwise, row r of the register is column (height - 1 - r)
    let bx = x + add_sub_top_pin(8, 0) as i64 - (reg.height() as i64 - 1 - REGISTER_PIN as i64);
    let by = y - reg.height().min(reg.width()) as i64;
    doc::paste(&mut board, &top_reg, bx, by);
    // The feedback: right, down, left under everything, and up to a's data
    let orange = doc::px_of(reso::Resel::from("o"));
    let (sx, bottom) = (x + add.width() as i64, y + add.height() as i64);
    for k in 0..8i64 {
      let row = y + ADD_SUB_PIN as i64 + 4 * k;
      let (r, l, under) = (sx + 2 + 2 * (7 - k), ax - 2 - 2 * (7 - k), bottom + 2 + 2 * (7 - k));
      let mut dot = |x: i64, y: i64| board.put_pixel(x as u32, y as u32, orange);
      (sx..=r).for_each(|x| dot(x, row));
      (row..=under).for_each(|y| dot(r, y));
      (l..=r).for_each(|x| dot(x, under));
      (row..=under).for_each(|y| dot(l, y));
      (l..ax).for_each(|x| dot(x, row));
    }
    let mut b = Bench::of(&board);
    let at = |x: i64, y: i64| (x as usize, y as usize);
    let sum: Vec<_> = (0..8).map(|k| at(sx, y + ADD_SUB_PIN as i64 + 4 * k)).collect();
    let b_in: Vec<_> = (0..8).map(|k| at(x + add_sub_top_pin(8, k as usize) as i64, by)).collect();
    let write_a = at(ax + 1, ay);
    let write_b = at(bx + reg.height() as i64 - 1, by + 1);
    b.run(&[hold(&b_in, 7), vec![(write_b, true)]].concat(), 1);
    b.run(&hold(&b_in, 7), 1);
    for n in 1..=40usize {
      b.run(&[], add_sub_delay(8));
      assert_eq!(read(&b, &sum), (n * 7) & 0xff, "after {n} additions");
      b.run(&[(write_a, true)], 1);
      b.run(&[(write_a, false)], 2);
    }
  }
}
