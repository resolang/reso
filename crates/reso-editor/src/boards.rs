//! boards.rs: The example boards of the website's components page: each shows
//! how some of the built-in components connect, and runs by itself.
//! `cargo run -p reso-editor --example boards` writes them to
//! `examples/components/`; a test checks that the files are up to date.

use image::RgbaImage;

use crate::board::{Board, Part, Pin};
use crate::components::{from_ascii, hex_decoder, AND, NOT, OR, SEVEN_SEGMENT, XOR};
use crate::computer::{computer, FIBONACCI, MULTIPLY};
use crate::datapath::*;

/// A lamp: a wire big enough to see. Its pins are the middles of its sides.
fn lamp() -> RgbaImage {
  from_ascii(&["###o###", "#ooooo#", "#ooooo#", "ooooooo", "#ooooo#", "#ooooo#", "###o###"])
}

/// A hex decoder with its display; returns the decoder's four pins.
fn hex_digit(b: &mut Board, x: i32, y: i32) -> Vec<Pin> {
  let decoder = hex_decoder();
  let d = b.place(&decoder, x, y);
  b.place(&from_ascii(SEVEN_SEGMENT), x + decoder.width() as i32, y);
  (0..4).map(|k| d.pin(4 + 4 * k, 0)).collect()
}

/// A NOT with nothing on its input: always on.
fn one(b: &mut Board, x: i32, y: i32) -> Pin {
  b.place(&from_ascii(NOT), x, y).pin(6, 1)
}

/// The clock with a stop: write and next.
struct Clock {
  stop: Pin,
  write: Pin,
  next: Pin,
}

fn stop_clock_at(b: &mut Board, x: i32, y: i32) -> Clock {
  let c = b.place(&stop_clock(32), x, y);
  Clock { stop: c.pin(0, STOP_PIN), write: c.pin(50, CLOCK_WRITE_PIN), next: c.pin(50, CLOCK_NEXT_PIN) }
}

/// A 4-bit program counter: jump (to 0, with nothing on its left), write, and the count.
struct Counter {
  jump: Pin,
  write: Pin,
  count: Vec<Pin>,
}

fn counter_at(b: &mut Board, x: i32, y: i32) -> Counter {
  let img = counter(4);
  let c = b.place(&img, x, y);
  Counter { jump: c.pin(1, 0), write: c.pin(counter_write_pin(4), 0), count: c.side(img.width() as usize - 1, REGISTER_PIN, 4) }
}

/// A register that holds this number at first.
fn starting_at(mut img: RgbaImage, value: usize) -> RgbaImage {
  let x = img.width() - 1;
  for k in (0..8).filter(|k| value >> k & 1 == 1) {
    img.put_pixel(x, (REGISTER_PIN + PITCH * k) as u32, crate::doc::px_of(reso::Resel::from("O")));
  }
  img
}

fn top_pins(p: &Part, bits: usize) -> Vec<Pin> {
  (0..bits).map(|k| p.pin(add_sub_top_pin(bits, k), 0)).collect()
}

/// Clock, counter, decoder and display.
pub fn seven_segment() -> RgbaImage {
  let mut b = Board::new(204, 118);
  let clock = b.place(&clock(32), 5, 5);
  b.label(5, 14, "CLOCK");
  let n = counter_at(&mut b, 31, 27);
  b.label(31, 72, "COUNTER");
  let digit = hex_digit(&mut b, 103, 13);
  b.label(82, 80, "HEX");
  b.label(82, 87, "DECO-");
  b.label(82, 94, "DER");
  b.wire(&[clock.pin(50, 4), n.write]);
  b.bus(&n.count, &digit);
  b.finish()
}

/// A counter that a decoder sends back to 0 after 9.
pub fn decimal_counter() -> RgbaImage {
  let mut b = Board::new(314, 118);
  let clock = b.place(&clock(32), 9, 5);
  b.label(9, 14, "CLOCK");
  let n = counter_at(&mut b, 15, 31);
  b.label(15, 76, "COUNTER");
  let d = b.place(&decoder(), 69, 75);
  b.label(69, 68, "DECODER");
  let digit = hex_digit(&mut b, 213, 13);
  b.wire(&[clock.pin(50, 4), n.write]);
  b.wire(&[n.count[0], digit[0], d.pin(0, 3)]);
  b.wire(&[n.count[1], digit[1], d.pin(0, 7)]);
  b.wire(&[n.count[2], digit[2], d.pin(0, 11)]);
  b.wire(&[n.count[3], digit[3], d.pin(0, 15)]);
  b.wire(&[d.pin(decoder_pin(9), 23), n.jump]);
  b.finish()
}

/// A register that takes every fourth number of a counter.
pub fn register_holds() -> RgbaImage {
  let mut b = Board::new(310, 236);
  let c = stop_clock_at(&mut b, 5, 5);
  b.label(5, 24, "CLOCK");
  let n = counter_at(&mut b, 21, 41);
  b.label(21, 86, "COUNTER");
  let seq = b.place(&sequencer(4), 35, 103);
  b.label(35, 129, "SEQUENCER");
  let and = b.place(&from_ascii(AND), 71, 109);
  b.label(71, 117, "AND");
  let r = b.place(&register(4), 121, 133);
  b.label(107, 160, "REGISTER");
  let live = hex_digit(&mut b, 209, 13);
  let held = hex_digit(&mut b, 209, 131);
  b.label(286, 46, "NOW");
  b.label(286, 164, "KEPT");
  b.wire(&[c.next, n.write, seq.pin(3, 0)]);
  b.wire(&[c.write, and.pin(0, 1)]);
  b.wire(&[seq.pin(10, REGISTER_PIN), and.pin(0, 3)]);
  b.wire(&[and.pin(6, 2), r.pin(1, 0)]);
  for (k, d) in r.side(0, REGISTER_PIN, 4).into_iter().enumerate() {
    b.wire(&[n.count[k], live[k], d]);
  }
  b.bus(&r.side(8, REGISTER_PIN, 4), &held);
  b.finish()
}

/// Two numbers that take turns on one bus.
pub fn bus_gates() -> RgbaImage {
  let mut b = Board::new(260, 130);
  let clock = b.place(&clock(32), 5, 5);
  b.label(5, 14, "CLOCK");
  let seq = b.place(&sequencer(4), 71, 11);
  b.label(59, 37, "SEQUENCER");
  let n = counter_at(&mut b, 21, 49);
  b.label(21, 94, "COUNTER");
  let nine = one(&mut b, 41, 109);
  b.label(41, 117, "ONE");
  let (ga, gb) = (b.place(&gate(4), 111, 53), b.place(&gate(4), 111, 95));
  b.label(103, 75, "GATE");
  b.label(103, 117, "GATE");
  let digit = hex_digit(&mut b, 161, 25);
  b.wire(&[seq.pin(10, REGISTER_PIN), ga.pin(1, 0)]);
  b.wire(&[seq.pin(10, REGISTER_PIN + 8), gb.pin(1, 0)]);
  b.bus(&n.count, &ga.side(0, GATE_PIN, 4));
  b.wire(&[nine, gb.pin(0, GATE_PIN), gb.pin(0, GATE_PIN + 12)]);
  let (qa, qb) = (ga.side(5, GATE_PIN, 4), gb.side(5, GATE_PIN, 4));
  for k in 0..4 {
    b.wire(&[qa[k], qb[k], digit[k]]);
  }
  // Counts once a round, on the clock's pulse in the last phase
  let and = b.place(&from_ascii(AND), 95, 27);
  b.label(97, 20, "AND");
  b.wire(&[clock.pin(50, 4), seq.pin(3, 0), and.pin(0, 1)]);
  b.wire(&[seq.pin(10, REGISTER_PIN + 12), and.pin(0, 3)]);
  b.wire(&[and.pin(6, 2), n.write]);
  b.finish()
}

/// A counter or a fixed number, by the counter's highest bit.
pub fn selector_picks() -> RgbaImage {
  let mut b = Board::new(236, 118);
  let clock = b.place(&clock(32), 5, 5);
  b.label(5, 14, "CLOCK");
  let n = counter_at(&mut b, 13, 41);
  b.label(13, 86, "COUNTER");
  let five = one(&mut b, 71, 9);
  b.label(71, 17, "ONE");
  let s = b.place(&selector(4), 81, 42);
  b.label(81, 71, "SELECTOR");
  let digit = hex_digit(&mut b, 137, 13);
  b.wire(&[clock.pin(50, 4), n.write]);
  let a = s.side(0, ADD_SUB_PIN, 4);
  for k in 0..3 {
    b.wire(&[n.count[k], a[k]]);
  }
  b.wire(&[n.count[3], a[3], s.pin(0, 2)]);
  let top = top_pins(&s, 4);
  b.wire(&[five, top[0], top[2]]);
  b.bus(&s.side(27, ADD_SUB_PIN, 4), &digit);
  b.finish()
}

/// One of 16 lamps, and one of 4.
pub fn decoder_and_sequencer() -> RgbaImage {
  let mut b = Board::new(222, 90);
  let clock = b.place(&clock(32), 5, 5);
  b.label(5, 14, "CLOCK");
  let n = counter_at(&mut b, 11, 35);
  b.label(11, 80, "COUNTER");
  let d = b.place(&decoder(), 69, 41);
  b.label(69, 34, "DECODER");
  let seq = b.place(&sequencer(4), 85, 7);
  b.label(100, 2, "SEQUENCER");
  b.wire(&[clock.pin(50, 4), n.write, seq.pin(3, 0)]);
  b.bus(&n.count, &d.side(0, RAM_ADDR_PIN, 4));
  for m in 0..16 {
    let l = b.place(&lamp(), 69 + decoder_pin(m) as i32 - 3, 75);
    b.wire(&[d.pin(decoder_pin(m), 23), l.pin(3, 0)]);
  }
  for (k, q) in seq.side(10, REGISTER_PIN, 4).into_iter().enumerate() {
    let l = b.place(&lamp(), 115 + 14 * k as i32, 13);
    b.wire(&[q, l.pin(3, 6)]);
  }
  b.finish()
}

/// The first sixteen primes, in RAM, shown one after another.
pub const PRIMES: [u8; 16] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53];

pub fn ram_reads() -> RgbaImage {
  let mut b = Board::new(312, 284);
  let c = stop_clock_at(&mut b, 5, 5);
  b.label(5, 24, "CLOCK");
  let n = counter_at(&mut b, 9, 47);
  b.label(9, 92, "COUNTER");
  let ram = b.place(&ram_holding(&PRIMES), 71, 47);
  b.label(71, 40, "RAM");
  let d = b.place(&byte_display(), 59, 161);
  b.label(9, 170, "DISPLAY");
  b.wire(&[c.next, n.write]);
  b.wire(&[c.write, d.pin(1, 0)]);
  b.bus(&n.count, &ram.side(0, RAM_ADDR_PIN, 4));
  b.bus(&ram.side(225, RAM_DATA_PIN, 8), &d.side(0, REGISTER_PIN, 8));
  b.finish()
}

/// A creature with two poses, 8 × 8 pixels, the left one in bit 7.
const POSES: [[u8; 8]; 2] = [[0x18, 0x3c, 0x7e, 0xdb, 0xff, 0x24, 0x5a, 0xa5], [0x18, 0x3c, 0x7e, 0xdb, 0xff, 0x5a, 0x81, 0x42]];

/// Eight pictures for a screen that draws by XOR: a pose, six changes from one
/// pose to the other, and the first again, which leaves nothing.
pub fn creature() -> Vec<u8> {
  let change: [u8; 8] = std::array::from_fn(|r| POSES[0][r] ^ POSES[1][r]);
  [vec![POSES[0]], vec![change; 6], vec![POSES[0]]].concat().concat()
}

/// A counter reads pictures from ROM, and draws them on the screen row by row.
pub fn sprite() -> RgbaImage {
  let mut b = Board::new(640, 266);
  let c = stop_clock_at(&mut b, 5, 5);
  b.label(5, 24, "CLOCK");
  let img = counter(8);
  let n = b.place(&img, 71, 21);
  b.label(71, 14, "COUNTER");
  let count = n.side(img.width() as usize - 1, REGISTER_PIN, 6);
  let img = rom(&creature());
  let r = b.place(&img, 9, 184);
  b.label(9, 177, "ROM");
  let data = r.side(img.width() as usize - 1, ROM_DATA_PIN, 8);
  let s = b.place(&screen(8, 8), 397, 39);
  b.label(530, 44, "SCREEN");
  b.wire(&[c.next, n.pin(counter_write_pin(8), 0)]);
  b.wire(&[c.write, s.pin(screen_draw_pin(8), 0)]);
  for (k, &bit) in count.iter().enumerate() {
    let mut pins = vec![bit, r.pin(0, ROM_ADDR_PIN + PITCH * k)];
    if k < 3 {
      pins.push(s.pin(0, SCREEN_ROW_PIN + PITCH * k));
    }
    b.wire(&pins);
  }
  for (k, &bit) in data.iter().enumerate() {
    b.wire(&[bit, s.pin(screen_data_pin(8, 7 - k), 0)]);
  }
  b.finish()
}

/// Two registers and an adder: each number is the sum of the two before it.
pub fn fibonacci() -> RgbaImage {
  let mut b = Board::new(388, 160);
  let c = stop_clock_at(&mut b, 5, 5);
  b.label(5, 24, "CLOCK");
  let old = b.place(&starting_at(register(8), 1), 35, 101);
  b.label(27, 142, "REGISTER");
  let new = b.place_turned(&register(8), 71, 45);
  b.label(112, 47, "REGISTER");
  let add = b.place(&add_sub(8), 71, 98);
  b.label(71, 144, "ADD");
  let d = b.place(&byte_display(), 155, 29);
  b.label(155, 148, "DISPLAY");
  b.wire(&[c.next, d.pin(1, 0)]);
  b.wire(&[c.write, old.pin(1, 0), new.pin(1, 0)]);
  let (q, top) = (new.side(8, REGISTER_PIN, 8), top_pins(&add, 8));
  let (from, a) = (old.side(0, REGISTER_PIN, 8), add.side(0, ADD_SUB_PIN, 8));
  let (sum, to) = (add.side(41, ADD_SUB_PIN, 8), new.side(0, REGISTER_PIN, 8));
  let shown = d.side(0, REGISTER_PIN, 8);
  b.bus(&old.side(8, REGISTER_PIN, 8), &a);
  for k in 0..8 {
    b.wire(&[q[k], top[k], from[k], shown[k]]);
    b.wire(&[sum[k], to[k]]);
  }
  b.finish()
}

/// A shifter that turns a byte around: what falls off comes back in.
pub fn shifter_turns() -> RgbaImage {
  let mut b = Board::new(112, 88);
  let clock = b.place(&clock(32), 5, 5);
  b.label(5, 14, "CLOCK");
  let on = one(&mut b, 71, 7);
  b.label(71, 15, "ONE");
  let r = b.place(&starting_at(register(8), 1), 31, 35);
  b.label(23, 76, "REGISTER");
  let s = b.place(&shifter(8), 65, 35);
  b.label(61, 79, "SHIFTER");
  b.wire(&[clock.pin(50, 4), r.pin(1, 0)]);
  b.wire(&[on, s.pin(8, 0)]);
  b.wire(&[s.pin(19, 4), s.pin(0, 3)]);
  let (from, to) = (r.side(8, REGISTER_PIN, 8), s.side(0, REGISTER_PIN, 8));
  let (out, back) = (s.side(19, REGISTER_PIN, 8), r.side(0, REGISTER_PIN, 8));
  b.bus(&from, &to);
  for k in 0..8 {
    b.wire(&[out[k], back[k]]);
  }
  b.finish()
}

/// F0 AND, OR and XOR CC, in turn.
pub fn logic_functions() -> RgbaImage {
  let mut b = Board::new(350, 150);
  let c = stop_clock_at(&mut b, 5, 5);
  b.label(5, 24, "CLOCK");
  let seq = b.place(&sequencer(4), 13, 45);
  b.label(5, 71, "SEQUENCER");
  let ones = one(&mut b, 9, 111);
  b.label(9, 119, "ONE");
  let l = b.place(&logic_unit(8), 57, 71);
  b.label(57, 115, "LOGIC UNIT");
  let d = b.place(&byte_display(), 125, 25);
  b.label(125, 144, "DISPLAY");
  b.wire(&[c.next, seq.pin(3, 0)]);
  b.wire(&[c.write, d.pin(1, 0)]);
  for (k, q) in seq.side(10, REGISTER_PIN, 3).into_iter().enumerate() {
    b.wire(&[q, l.pin(0, 3 + 2 * k)]);
  }
  let (a, t) = (l.side(0, ADD_SUB_PIN, 8), top_pins(&l, 8));
  b.wire(&[ones, a[4], a[5], a[6], a[7], t[2], t[3], t[6], t[7]]);
  b.bus(&l.side(48, ADD_SUB_PIN, 8), &d.side(0, REGISTER_PIN, 8));
  b.finish()
}

/// Counts down from 5, with lamps for zero and carry; zero stops the clock.
pub fn countdown() -> RgbaImage {
  let mut b = Board::new(292, 150);
  let c = stop_clock_at(&mut b, 21, 9);
  b.label(21, 28, "CLOCK");
  let on = one(&mut b, 21, 59);
  b.label(21, 67, "ONE");
  let a = b.place(&starting_at(register(8), 5), 35, 90);
  b.label(27, 131, "REGISTER");
  let add = b.place(&add_sub(8), 71, 87);
  b.label(71, 133, "SUBTRACT");
  let f = b.place(&flags(), 131, 90);
  b.label(131, 133, "FLAGS");
  let (zero, carry) = (b.place(&lamp(), 163, 89), b.place(&lamp(), 163, 105));
  b.label(159, 82, "ZERO");
  b.label(159, 115, "CARRY");
  let digit = hex_digit(&mut b, 191, 17);
  b.wire(&[c.write, a.pin(1, 0), f.pin(FLAGS_WRITE_PIN, 0)]);
  let top = top_pins(&add, 8);
  b.wire(&[on, top[0], add.pin(0, 2)]);
  let (from, to) = (a.side(8, REGISTER_PIN, 8), a.side(0, REGISTER_PIN, 8));
  let (left, sum) = (add.side(0, ADD_SUB_PIN, 8), add.side(41, ADD_SUB_PIN, 8));
  let byte = f.side(0, FLAGS_PIN, 8);
  for k in 0..8 {
    let shown = if k < 4 { vec![digit[k]] } else { vec![] };
    b.wire(&[vec![from[k], left[k]], shown].concat());
    b.wire(&[sum[k], byte[k], to[k]]);
  }
  b.wire(&[add.pin(41, ADD_SUB_PIN + 31), f.pin(0, FLAGS_CARRY_PIN)]);
  b.wire(&[f.pin(16, FLAGS_PIN), zero.pin(0, 3), c.stop]);
  b.wire(&[f.pin(16, FLAGS_PIN + PITCH), carry.pin(0, 3)]);
  b.finish()
}

/// Two numbers cross: a count from left to right, a phase from top to bottom.
pub fn buses_cross() -> RgbaImage {
  let mut b = Board::new(140, 116);
  let clock = b.place(&clock(32), 5, 5);
  b.label(5, 14, "CLOCK");
  let n = counter_at(&mut b, 9, 37);
  b.label(9, 82, "COUNTER");
  let seq = b.place(&sequencer(4), 71, 5);
  b.label(86, 19, "SEQUENCER");
  let x = b.place(&bus_crossing(8), 71, 53);
  b.label(61, 92, "BUS");
  b.label(61, 99, "CROS-");
  b.label(61, 106, "SING");
  b.wire(&[clock.pin(50, 4), n.write, seq.pin(3, 0)]);
  b.bus(&n.count, &x.side(0, GATE_PIN, 4));
  b.bus(&seq.side(10, REGISTER_PIN, 4), &top_pins(&x, 8)[..4]);
  for k in 0..4 {
    b.through(x.pin(0, GATE_PIN + PITCH * k), x.pin(32, GATE_PIN + PITCH * k));
    b.through(x.pin(add_sub_top_pin(8, k), 0), x.pin(add_sub_top_pin(8, k), 35));
  }
  for (k, q) in x.side(32, GATE_PIN, 4).into_iter().enumerate() {
    let l = b.place(&lamp(), 125, 45 + 10 * k as i32);
    b.wire(&[q, l.pin(0, 3)]);
  }
  for k in 0..4 {
    let l = b.place(&lamp(), 115 - 10 * k as i32, 101);
    b.wire(&[x.pin(add_sub_top_pin(8, k), 35), l.pin(3, 0)]);
  }
  b.finish()
}

/// The gates, each fed by two slow bits of a counter.
pub fn gates() -> RgbaImage {
  let mut b = Board::new(116, 92);
  let clock = b.place(&clock(32), 5, 5);
  b.label(5, 14, "CLOCK");
  let n = counter_at(&mut b, 9, 31);
  b.label(9, 76, "COUNTER");
  let (mut first, mut second) = (vec![n.count[0]], vec![n.count[1]]);
  b.wire(&[clock.pin(50, 4), n.write]);
  for (i, (rows, name)) in [(AND, "AND"), (OR, "OR"), (XOR, "XOR")].into_iter().enumerate() {
    let y = 21 + 22 * i as i32;
    let g = b.place(&from_ascii(rows), 71, y);
    b.label(71, y - 7, name);
    let l = b.place(&lamp(), 91, y);
    first.push(g.pin(0, 1));
    second.push(g.pin(0, 3));
    b.wire(&[g.pin(6, 2), l.pin(0, 3)]);
  }
  b.wire(&first);
  b.wire(&second);
  b.finish()
}

/// Every board: its file name, and what draws it.
#[allow(clippy::type_complexity)]
pub fn all() -> Vec<(&'static str, fn() -> RgbaImage)> {
  vec![
    ("seven_segment_parts", seven_segment),
    ("decimal_counter", decimal_counter),
    ("register", register_holds),
    ("bus_gates", bus_gates),
    ("selector", selector_picks),
    ("decoder_sequencer", decoder_and_sequencer),
    ("ram", ram_reads),
    ("sprite", sprite),
    ("fibonacci", fibonacci),
    ("shifter", shifter_turns),
    ("logic_unit", logic_functions),
    ("flags", countdown),
    ("bus_crossing", buses_cross),
    ("gates", gates),
    ("computer_fibonacci", || computer(&FIBONACCI)),
    ("computer_multiply", || computer(&MULTIPLY)),
  ]
}

#[cfg(test)]
mod tests {
  use super::*;

  /// Each hex digit's lit segments, and a pixel of each segment in a display.
  const DIGITS: [&str; 16] = ["abcdef", "bc", "abdeg", "abcdg", "bcfg", "acdfg", "acdefg", "abc", "abcdefg", "abcdfg", "abcefg", "cdefg", "adef", "bcdeg", "adefg", "aefg"];
  const SEGMENTS: [(char, usize, usize); 7] = [('a', 10, 4), ('b', 15, 9), ('c', 15, 19), ('d', 10, 23), ('e', 5, 20), ('f', 5, 10), ('g', 10, 14)];

  fn on(rc: &reso::ResoCircuit, x: usize, y: usize) -> bool {
    let region = rc.rm.xy_to_region[x][y];
    rc.wire_state[rc.rm.wire_regions.iter().position(|&r| r == region).expect("a wire")]
  }

  /// The hex digit on the display that `hex_digit` put with its decoder at (x, y).
  fn digit(rc: &reso::ResoCircuit, x: usize, y: usize) -> Option<usize> {
    let lit: String = SEGMENTS.iter().filter(|s| on(rc, x + s.1, y + s.2)).map(|s| s.0).collect();
    DIGITS.iter().position(|d| *d == lit)
  }
  fn hex(rc: &reso::ResoCircuit, x: usize, y: usize) -> Option<usize> {
    digit(rc, x + hex_decoder().width() as usize, y)
  }
  /// The number on a byte display at (x, y).
  fn byte(rc: &reso::ResoCircuit, x: usize, y: usize) -> Option<usize> {
    Some(digit(rc, x + 100, y + 8)? << 4 | digit(rc, x + 125, y + 8)?)
  }

  /// What a board shows, clock period by clock period: a reading just before
  /// each change, at the end of `periods` periods after the first `skip` steps.
  fn watch<T>(img: &RgbaImage, skip: usize, periods: usize, show: impl Fn(&reso::ResoCircuit) -> T) -> Vec<T> {
    let mut rc = crate::sim::compile(img);
    (0..skip).for_each(|_| rc.iterate());
    (0..periods)
      .map(|_| {
        let shown = show(&rc);
        (0..32).for_each(|_| rc.iterate());
        shown
      })
      .collect()
  }
  fn some(v: impl IntoIterator<Item = usize>) -> Vec<Option<usize>> {
    v.into_iter().map(Some).collect()
  }

  #[test]
  fn files_are_up_to_date() {
    let boards = all().into_iter().map(|(name, draw)| (name.to_string(), draw()));
    let parts = crate::components::builtins().into_iter().map(|c| (format!("parts/{}", c.name.trim_start_matches("comp-")), c.img));
    for (name, img) in boards.chain(parts) {
      let path = format!("../../examples/components/{name}.png");
      let saved = image::open(&path).unwrap_or_else(|e| panic!("{path}: {e}; run `cargo run -p reso-editor --example boards`")).to_rgba8();
      assert!(saved == img, "{path} is old: run `cargo run -p reso-editor --example boards`");
    }
  }

  // The clocks' first pulses come within 31 steps; the parts settle within 16.
  const START: usize = 16;

  #[test]
  fn counters_count() {
    assert_eq!(watch(&seven_segment(), START, 18, |rc| hex(rc, 103, 13)), some((0..18).map(|n| n % 16)));
    assert_eq!(watch(&decimal_counter(), START, 23, |rc| hex(rc, 213, 13)), some((0..23).map(|n| n % 10)));
  }

  #[test]
  fn register_keeps_every_fourth() {
    let seen = watch(&register_holds(), START + 32 + 9, 19, |rc| (hex(rc, 209, 13), hex(rc, 209, 131)));
    // (Read between the two pulses: the number was kept, and not yet counted on)
    for (i, (now, kept)) in seen.iter().enumerate() {
      let n = now.expect("a digit");
      assert_eq!(n, (seen[0].0.expect("a digit") + i) % 16);
      assert_eq!(*kept, Some(n / 4 * 4), "at {n}");
    }
  }

  #[test]
  fn bus_shows_who_speaks() {
    let seen = watch(&bus_gates(), START, 12, |rc| hex(rc, 161, 25));
    assert_eq!(seen, some([0, 0, 9, 0, 1, 0, 9, 0, 2, 0, 9, 0]));
  }

  #[test]
  fn selector_switches() {
    let seen = watch(&selector_picks(), START, 20, |rc| hex(rc, 137, 13));
    assert_eq!(seen, some((0..20).map(|n| if n % 16 < 8 { n % 16 } else { 5 })));
  }

  #[test]
  fn one_lamp_at_a_time() {
    let seen = watch(&decoder_and_sequencer(), START, 20, |rc| {
      let lit: Vec<usize> = (0..16).filter(|&m| on(rc, 69 + decoder_pin(m), 78)).collect();
      let phase: Vec<usize> = (0..4).filter(|&k| on(rc, 118 + 14 * k, 16)).collect();
      (lit, phase)
    });
    for (n, (lit, phase)) in seen.into_iter().enumerate() {
      assert_eq!((lit, phase), (vec![n % 16], vec![n % 4]));
    }
  }

  #[test]
  fn ram_shows_the_primes() {
    let seen = watch(&ram_reads(), START + 16, 18, |rc| byte(rc, 59, 161));
    assert_eq!(seen, some((0..18).map(|n| PRIMES[n % 16] as usize)));
  }

  #[test]
  fn fibonacci_adds_up() {
    let seen = watch(&fibonacci(), 40, 20, |rc| byte(rc, 155, 29));
    let (mut a, mut b) = (0, 1);
    for (i, n) in seen.into_iter().enumerate() {
      assert_eq!(n, Some(b), "number {i}");
      (a, b) = (b, (a + b) % 256);
    }
  }

  #[test]
  fn shifter_goes_around() {
    let seen = watch(&shifter_turns(), START, 18, |rc| (0..8).filter(|&k| on(rc, 39, 35 + REGISTER_PIN + PITCH * k)).collect::<Vec<_>>());
    assert_eq!(seen, (0..18).map(|n| vec![n % 8]).collect::<Vec<_>>());
  }

  #[test]
  fn logic_unit_takes_turns() {
    let seen = watch(&logic_functions(), START + 16, 8, |rc| byte(rc, 125, 25));
    assert_eq!(seen, some([0xc0, 0xfc, 0x3c, 0, 0xc0, 0xfc, 0x3c, 0]));
  }

  #[test]
  fn countdown_stops() {
    let seen = watch(&countdown(), START, 10, |rc| (hex(rc, 191, 17), on(rc, 166, 92), on(rc, 166, 108)));
    let digits: Vec<_> = seen.iter().map(|s| s.0).collect();
    // The first pulse may have come already
    assert!(digits[..].starts_with(&some([5, 4, 3, 2, 1, 0, 0])), "{digits:?}");
    for (n, zero, carry) in &seen[1..] {
      assert_eq!((*zero, *carry), (*n == Some(0), true), "at {n:?}");
    }
  }

  #[test]
  fn sprite_moves_and_goes() {
    let (x, y) = (397, 39);
    let seen = watch(&sprite(), START, 8 * 17, |rc| -> [u8; 8] {
      std::array::from_fn(|r| (0..8).map(|c| u8::from(on(rc, x + screen_data_pin(8, c) + 6, y + screen_hit_pin(8) + SCREEN_PITCH * r + 3)) << (7 - c)).sum())
    });
    // Before the first pulse, nothing; then a picture every 8 periods
    assert_eq!(seen[0], [0; 8]);
    for n in 0..16 {
      let want = if n % 8 == 7 { [0; 8] } else { POSES[n % 2] };
      assert_eq!(seen[8 * (n + 1)], want, "picture {n}");
    }
  }

  /// The computer's display: its number, and its dot.
  fn large(rc: &reso::ResoCircuit) -> (Option<usize>, bool) {
    let (x, y) = crate::computer::DISPLAY;
    read_large(|i, j| on(rc, x as usize + i, y as usize + j))
  }

  /// The numbers a program shows, read whenever the output's register takes one.
  fn runs(img: &RgbaImage, steps: usize) -> (Vec<usize>, reso::ResoCircuit) {
    let (x, y) = crate::computer::DISPLAY;
    let (x, y) = (x as usize, y as usize);
    let mut rc = crate::sim::compile(img);
    let wire = |rc: &reso::ResoCircuit| {
      let region = rc.rm.xy_to_region[x + 1][y];
      rc.rm.wire_regions.iter().position(|&r| r == region).expect("the write pin")
    };
    let write = wire(&rc);
    let mut shown = vec![];
    let mut since = None;
    for t in 0..steps {
      rc.iterate();
      if rc.wire_state[write] {
        since = Some(t);
      }
      if since == Some(t.wrapping_sub(6)) {
        shown.push(large(&rc).0.expect("two digits"));
      }
    }
    (shown, rc)
  }

  #[test]
  fn computer_runs_fibonacci() {
    let (shown, rc) = runs(&computer(&FIBONACCI), 32 * 5 * 155);
    assert!(!large(&rc).1, "no dot while it runs");
    assert!(shown.len() > 14, "{shown:?}");
    let want = [0, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89, 144];
    for (i, n) in shown.iter().enumerate() {
      assert_eq!(*n, want[i % want.len()], "number {i} of {shown:?}");
    }
  }

  #[test]
  fn computer_multiplies_and_halts() {
    let (shown, mut rc) = runs(&computer(&MULTIPLY), 32 * 5 * 72);
    assert_eq!(shown, [42]);
    assert_eq!(large(&rc), (Some(42), true), "halted: the dot is on");
    // Halted: only the clock's ring still turns
    let before = rc.wire_state.clone();
    (0..32).for_each(|_| rc.iterate());
    assert_eq!(rc.wire_state, before);
  }

  #[test]
  fn buses_and_gates() {
    let seen = watch(&buses_cross(), START, 17, |rc| {
      let count: usize = (0..4).map(|k| usize::from(on(rc, 128, 48 + 10 * k)) << k).sum();
      let phase: usize = (0..4).map(|k| usize::from(on(rc, 118 - 10 * k, 104)) << k).sum();
      (count, phase)
    });
    assert_eq!(seen, (0..17).map(|n| (n % 16, 1 << (n % 4))).collect::<Vec<_>>());
    let seen = watch(&gates(), START, 9, |rc| [24, 46, 68].map(|y| on(rc, 94, y)));
    assert_eq!(seen, (0..9).map(|n| (n & 1, n >> 1 & 1)).map(|(a, b)| [a & b, a | b, a ^ b].map(|v| v == 1)).collect::<Vec<_>>());
  }
}
