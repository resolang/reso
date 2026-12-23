//! byte_display.rs: A byte shown as two hex digits, small or large: the CPU's output.

use super::*;
use crate::components::{hex_decoder, DISPLAY_PINS, SEVEN_SEGMENT};
use crate::doc;

/// The top left corners of the two displays (as if they had their frames).
const HIGH_DISPLAY: (usize, usize) = (100, TOP);
const LOW_DISPLAY: (usize, usize) = (125, TOP);
/// The first row of the decoders and displays, under the high digit's wires.
const TOP: usize = 8;
/// The first columns of the two decoders.
const HIGH_DECODER: usize = 25;
const LOW_DECODER: usize = 142;

/// Byte display: a write pulse (top) stores the byte on the left, and it shows
/// as two hex digits. Five steps: two for the register, three for the decoders.
///
/// The high digit's decoder is left of the displays, and the low digit's,
/// turned halfway around, right of them. So the low digit's bits run under
/// everything, and its segments' wires under the displays and up between them.
pub fn byte_display() -> RgbaImage {
  let mut g = Grid::default();
  let bottom = draw_decoders(&mut g);
  let (dw, dh) = (hex_decoder().width() as usize, hex_decoder().height() as usize);
  let display: Vec<String> = SEVEN_SEGMENT.iter().map(|r| r.replace('#', ".")).collect();
  let display: Vec<&str> = display.iter().map(|r| r.as_str()).collect();
  for (x, y) in [HIGH_DISPLAY, LOW_DISPLAY] {
    g.art(x, y, &display);
  }
  // The low digit's segments: left, up between the displays, and right. The
  // lanes are side by side, in two colors that are not the pins'
  for (i, (_, pin)) in DISPLAY_PINS.iter().enumerate() {
    let (lane, from, to) = (117 + i, TOP + dh - 1 - pin, TOP + pin);
    g.across(lane..=LOW_DECODER - 1, from, 'o');
    g.put(lane, from - 1, '+');
    g.down(lane, to..=from - 2, ['s', 'l'][i % 2]);
    g.put(lane + 1, to, '+');
    g.across(lane + 2..=LOW_DISPLAY.0, to, 'o');
  }
  g.finish(LOW_DECODER + dw, bottom + 8, 6)
}

/// The register, the two decoders, and the wires between them. Returns the
/// first row under the decoders; the low digit's bits use 7 rows from there.
fn draw_decoders(g: &mut Grid) -> usize {
  draw_register(g, 0, 8);
  let decoder = hex_decoder();
  let (dw, dh) = (decoder.width() as usize, decoder.height() as usize);
  draw_inside(g, &decoder, HIGH_DECODER, TOP);
  draw_inside(g, &doc::turn_image(&doc::turn_image(&decoder, doc::Turn::Cw), doc::Turn::Cw), LOW_DECODER, TOP);

  let pin = |bit: usize| REGISTER_PIN + PITCH * bit;
  let decoder_in = |k: usize| 4 + 4 * k; // the decoder's pins, from its left
  let bottom = TOP + dh; // the first row under the decoders
  for k in 0..4 {
    // The low digit: down (a crossing at each end changes the color), then right and up
    let (lane, row) = (10 + 2 * k, bottom + 2 * (3 - k));
    g.put(lane, pin(k) + 1, '+');
    g.down(lane, pin(k) + 2..=row - 2, 's');
    g.put(lane, row - 1, '+');
    let x = LOW_DECODER + dw - 1 - decoder_in(k);
    g.across(lane..=x, row, 'o');
    g.down(x, bottom..=row, 'o');
  }
  for k in 0..4 {
    // The high digit: past those, up the same way, then right and down
    let (lane, row) = (24 - 2 * k, TOP - 1 - 2 * k);
    g.put(lane, row + 1, '+');
    g.down(lane, row + 2..=pin(4 + k) - 2, 's');
    g.put(lane, pin(4 + k) - 1, '+');
    let x = HIGH_DECODER + decoder_in(k);
    g.across(lane..=x, row, 'o');
    g.down(x, row..=TOP, 'o');
  }
  for k in 0..4 {
    g.across(9..=10 + 2 * k, pin(k), 'o');
    g.across(9..=24 - 2 * k, pin(4 + k), 'o');
  }
  bottom
}

/// The large display: the row of its dot's pin (left).
pub const LARGE_DOT_PIN: usize = 236;
/// Its two digits: the columns down the middle of their upright segments, and
/// the rows along the middle of the level ones; and half a segment's thickness.
const LARGE_DIGITS: [(usize, usize); 2] = [(26, 92), (144, 210)];
const LARGE_ROWS: (usize, usize, usize) = (127, 175, 223);
const THICK: usize = 6;

/// Large byte display: as `byte_display`, with digits four times as high under
/// the decoders, and an eighth segment, the dot after them, which is on while
/// its pin (left, at the bottom) is.
///
/// The segments' wires come down between the decoders and go outward, so each
/// digit is reached from the middle: a wire enters between two segments, or
/// goes around over the top or under the bottom.
pub fn large_byte_display() -> RgbaImage {
  let mut g = Grid::default();
  let dh = hex_decoder().height() as usize;
  let row_of = |seg: char| DISPLAY_PINS.iter().find(|p| p.0 == seg).expect("a segment").1;
  let (top, middle, bottom) = LARGE_ROWS;
  let (upper, lower) = ((top + middle) / 2, (middle + bottom) / 2);
  for (digit, (x0, x1)) in LARGE_DIGITS.into_iter().enumerate() {
    // The segments, with pointed ends that keep them apart
    let level = |g: &mut Grid, y: usize| (x0..=x1).for_each(|x| {
      let end = (x - x0).min(x1 - x);
      (y - THICK..=y + THICK).filter(|&j| end >= j.abs_diff(y) + 2).for_each(|j| g.put(x, j, 'o'));
    });
    let upright = |g: &mut Grid, x: usize, y0: usize, y1: usize| (y0..=y1).for_each(|y| {
      let end = (y - y0).min(y1 - y);
      (x - THICK..=x + THICK).filter(|&i| end >= i.abs_diff(x) + 2).for_each(|i| g.put(i, y, 'o'));
    });
    [top, middle, bottom].into_iter().for_each(|y| level(&mut g, y));
    for x in [x0, x1] {
      upright(&mut g, x, top, middle);
      upright(&mut g, x, middle, bottom);
    }
    // Their wires, from the one that goes over the top to the one that goes
    // under the bottom: each leaves its lane at a row of its own
    let high = digit == 0;
    let order = if high { ['f', 'a', 'b', 'g', 'c', 'd', 'e'] } else { ['b', 'a', 'f', 'g', 'e', 'd', 'c'] };
    let (over, under) = (top - THICK - 3, bottom + THICK + 3);
    for (i, (seg, to)) in order.into_iter().zip([over, top, upper, middle, lower, bottom, under]).enumerate() {
      let (lane, from) = if high { (103 + 2 * i, TOP + row_of(seg)) } else { (133 - 2 * i, TOP + dh - 1 - row_of(seg)) };
      g.put(lane, from + 1, '+');
      g.down(lane, from + 2..=to - 2, 's');
      g.put(lane, to - 1, '+');
      // Around the outside, or to the segment's near edge, or the tip of a level one
      let near = match i {
        0 | 6 => if high { x0 - THICK - 3 } else { x1 + THICK + 3 },
        1 | 3 | 5 => if high { x1 - 1 } else { x0 + 1 },
        _ => if high { x1 + THICK + 1 } else { x0 - THICK - 1 },
      };
      g.across(near.min(lane)..=near.max(lane), to, 'o');
      if i == 0 || i == 6 {
        let into = if i == 0 { upper } else { lower };
        g.down(near, to.min(into)..=to.max(into), 'o');
        g.across(if high { near..=near + 2 } else { near - 2..=near }, into, 'o');
      }
    }
    for (_, row) in DISPLAY_PINS {
      let seg = DISPLAY_PINS.iter().find(|p| p.1 == row).expect("a segment").0;
      let i = order.iter().position(|&s| s == seg).expect("a segment");
      if high {
        g.across(HIGH_DISPLAY.0..=103 + 2 * i, TOP + row, 'o');
      } else {
        g.across(133 - 2 * i..=LOW_DECODER - 1, TOP + dh - 1 - row, 'o');
      }
    }
  }
  draw_decoders(&mut g);
  // The dot
  let x = LARGE_DIGITS[1].1 + 2 * THICK;
  (bottom - 1..=bottom + THICK).for_each(|y| g.across(x..=x + 7, y, 'o'));
  g.across(0..=x + 3, LARGE_DOT_PIN, 'o');
  g.down(x + 3, bottom + THICK + 1..=LARGE_DOT_PIN - 1, 'o');
  g.finish(x + 10, LARGE_DOT_PIN + 3, 6)
}

/// What the large display shows (with its corner at `at`), and its dot.
#[cfg(test)]
pub(crate) fn read_large(on: impl Fn(usize, usize) -> bool) -> (Option<usize>, bool) {
  let (top, middle, bottom) = LARGE_ROWS;
  let (upper, lower) = ((top + middle) / 2, (middle + bottom) / 2);
  let digits = LARGE_DIGITS.map(|(x0, x1)| {
    let m = (x0 + x1) / 2;
    let lit: String = [('a', m, top), ('b', x1, upper), ('c', x1, lower), ('d', m, bottom), ('e', x0, lower), ('f', x0, upper), ('g', m, middle)].iter().filter(|s| on(s.1, s.2)).map(|s| s.0).collect();
    DIGITS.iter().position(|d| *d == lit)
  });
  (digits[0].zip(digits[1]).map(|(h, l)| h << 4 | l), on(LARGE_DIGITS[1].1 + 2 * THICK + 3, bottom))
}

/// Each hex digit's lit segments.
#[cfg(test)]
const DIGITS: [&str; 16] = ["abcdef", "bc", "abdeg", "abcdg", "bcfg", "acdfg", "acdefg", "abc", "abcdefg", "abcdfg", "abcefg", "cdefg", "adef", "bcdeg", "adefg", "aefg"];

/// A component's pixels without its frame, with its corner at (x, y).
fn draw_inside(g: &mut Grid, img: &RgbaImage, x: usize, y: usize) {
  for (i, j, px) in img.enumerate_pixels() {
    if let Some(c) = "oOsSlL+=&^".chars().find(|c| doc::px_of(reso::Resel::from(c.to_string().as_str())) == *px) {
      g.put(x + i as usize, y + j as usize, c);
    }
  }
}

#[cfg(test)]
mod tests {
  use super::super::tests::{hold, port, read};
  use super::*;
  use crate::components::Bench;

  const WRITE: (usize, usize) = (1, 0);
  const DELAY: usize = 5;

  /// A pixel of each segment, a to g, away from the pins: in the drawn digit itself.
  const SEGMENTS: [(char, usize, usize); 7] = [('a', 10, 4), ('b', 15, 9), ('c', 15, 19), ('d', 10, 23), ('e', 5, 20), ('f', 5, 10), ('g', 10, 14)];

  fn lit(b: &Bench, (x, y): (usize, usize)) -> String {
    SEGMENTS.iter().filter(|s| b.get((x + s.1, y + s.2))).map(|s| s.0).collect()
  }

  fn shows(b: &Bench, v: usize) {
    assert_eq!(lit(b, HIGH_DISPLAY), DIGITS[v >> 4], "high digit of {v:#04x}");
    assert_eq!(lit(b, LOW_DISPLAY), DIGITS[v & 15], "low digit of {v:#04x}");
  }

  #[test]
  fn shows_every_byte_and_holds_it() {
    let d = port(0, REGISTER_PIN, 8);
    let mut b = Bench::of(&byte_display());
    shows(&b, 0);
    let before = b.rc.wire_state.clone();
    b.run(&[], 6);
    assert_eq!(b.rc.wire_state, before, "starts settled");
    for v in (0..256).chain([0xa5, 0x5a, 0, 0xff]) {
      b.run(&[hold(&d, v), vec![(WRITE, true)]].concat(), 1);
      b.run(&[hold(&d, v), vec![(WRITE, false)]].concat(), 1);
      b.run(&[hold(&d, !v & 0xff), vec![(WRITE, false)]].concat(), DELAY - 2);
      shows(&b, v);
      b.run(&[hold(&d, v ^ 0x3c), vec![(WRITE, false)]].concat(), 8);
      shows(&b, v);
      assert_eq!(read(&b, &port(8, REGISTER_PIN, 8)), v);
    }
  }

  #[test]
  fn the_large_one_shows_every_byte_and_its_dot() {
    let d = port(0, REGISTER_PIN, 8);
    let mut b = Bench::of(&large_byte_display());
    let before = b.rc.wire_state.clone();
    b.run(&[], 6);
    assert_eq!(b.rc.wire_state, before, "starts settled");
    for v in 0..256 {
      let dot = v % 3 == 0;
      let with = |v: usize, on: bool| [hold(&d, v), vec![(WRITE, on), ((0, LARGE_DOT_PIN), dot)]].concat();
      b.run(&with(v, true), 1);
      b.run(&with(v, false), 1);
      b.run(&with(!v & 0xff, false), DELAY - 2);
      // (The dot is only a wire, and nothing holds it after the step)
      assert_eq!(read_large(|x, y| b.get((x, y))).0, Some(v));
      let x = b.wire((0, LARGE_DOT_PIN));
      assert_eq!(x, b.wire((LARGE_DIGITS[1].1 + 2 * THICK + 3, LARGE_ROWS.2)), "the dot is its pin's wire");
    }
  }

  #[test]
  fn pins_are_free_and_orange() {
    check_pins(byte_display(), [port(0, REGISTER_PIN, 8), vec![WRITE]].concat());
    check_pins(large_byte_display(), [port(0, REGISTER_PIN, 8), vec![WRITE, (0, LARGE_DOT_PIN)]].concat());
  }

  fn check_pins(img: RgbaImage, ins: Vec<(usize, usize)>) {
    let b = Bench::of(&img);
    for &pin in &ins {
      let group = b.rc.wg.wire_to_group[b.wire(pin)];
      for &w in &b.rc.wg.group_to_wires[group] {
        assert!(b.rc.im.wire_inc_outputs[w].is_empty(), "the input at {pin:?} is driven from inside");
      }
    }
    // The edge is white but for those pins, and there is no white inside
    let (w, h) = img.dimensions();
    let white = from_ascii(&["#"]).get_pixel(0, 0).to_owned();
    for (x, y, px) in img.enumerate_pixels() {
      let edge = x == 0 || y == 0 || x == w - 1 || y == h - 1;
      let is_pin = ins.contains(&(x as usize, y as usize));
      assert_eq!(*px == white, edge && !is_pin, "({x}, {y})");
      if is_pin {
        assert_eq!(doc::WireColor::of(doc::resel_of(*px)), Some(doc::WireColor::Orange));
      }
    }
  }

  #[test]
  #[ignore = "writes a PNG showing A5 to $RESO_PARTS"]
  fn save_byte_display() {
    let img = byte_display();
    println!("{:?}", img.dimensions());
    let mut board = doc::blank(img.width() + 2, img.height() + 2);
    doc::paste(&mut board, &img, 1, 1);
    let mut b = Bench::of(&img);
    let d = hold(&port(0, REGISTER_PIN, 8), 0xa5);
    b.run(&[d.clone(), vec![(WRITE, true)]].concat(), 1);
    b.run(&d, 7);
    crate::sim::write_state(&b.rc, &mut board);
    board.save(format!("{}/byte-display-a5.png", std::env::var("RESO_PARTS").expect("set RESO_PARTS"))).expect("save");
  }
}
