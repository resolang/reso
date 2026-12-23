//! byte_display.rs: A byte shown as two hex digits: the CPU's output.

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
  draw_register(&mut g, 0, 8);
  let decoder = hex_decoder();
  let (dw, dh) = (decoder.width() as usize, decoder.height() as usize);
  draw_inside(&mut g, &decoder, HIGH_DECODER, TOP);
  draw_inside(&mut g, &doc::turn_image(&doc::turn_image(&decoder, doc::Turn::Cw), doc::Turn::Cw), LOW_DECODER, TOP);
  let display: Vec<String> = SEVEN_SEGMENT.iter().map(|r| r.replace('#', ".")).collect();
  let display: Vec<&str> = display.iter().map(|r| r.as_str()).collect();
  for (x, y) in [HIGH_DISPLAY, LOW_DISPLAY] {
    g.art(x, y, &display);
  }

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
  /// Each hex digit's lit segments.
  const DIGITS: [&str; 16] = ["abcdef", "bc", "abdeg", "abcdg", "bcfg", "acdfg", "acdefg", "abc", "abcdefg", "abcdfg", "abcefg", "cdefg", "adef", "bcdeg", "adefg", "aefg"];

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
  fn pins_are_free_and_orange() {
    let img = byte_display();
    let b = Bench::of(&img);
    let ins = [port(0, REGISTER_PIN, 8), vec![WRITE]].concat();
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
