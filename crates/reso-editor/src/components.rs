//! components.rs: Ready-made circuits to place on the board (the components
//! panel), and the user's own.
//!
//! A built-in component is a tiny circuit in a white box (white is never part
//! of a circuit). Its pins are the wires that run through the box's edge:
//! inputs on the left, outputs on the right. Pins are orange, so components
//! placed edge to edge connect; inside, a constant 1 is lime, and other wires
//! are sapphire. The seven-segment display is the exception: it is big, and
//! its segments are the pins' own wires.
//!
//! Custom components are any picture the user saved from a selection. They
//! are kept with the settings, and go in and out of the editor as a .zip of
//! PNGs (one per component, named after it).

use image::{Rgba, RgbaImage};
use reso::Resel;

use crate::datapath;
use crate::doc::{self, Px, WireColor};

/// The box around a built-in component (white: decoration, never a circuit).
const BOX: Px = Rgba([255, 255, 255, 255]);

/// A component: a name, and the pixels it places.
#[derive(Clone, Debug, PartialEq)]
pub struct Component {
  /// A built-in component's message id (its name is `tr(id)` and its
  /// description `tr(id-hint)`); a custom component's name
  pub name: String,
  pub img: RgbaImage,
  pub builtin: bool,
}

/// A built-in component: its message id and its pixels, as ASCII. `o O s S l L
/// & ^ + =` are Reso's classes (as in `reselboard::ascii_to_reselboard`), `.`
/// is Empty (black) and `#` is the white box.
pub struct Builtin {
  pub id: &'static str,
  pub rows: &'static [&'static str],
}

/// NOT: in XOR a constant 1 (the lime loop below it). One step.
pub(crate) const NOT: &[&str] = &[
  "#######",
  "oo+^=OO",
  "#.LL..#",
  "#.+=..#",
  "#######",
];

/// AND, OR and XOR: both inputs touch one input region. One step.
pub(crate) const AND: &[&str] = &[
  "#######",
  "oo+...#",
  "#.+&=oo",
  "oo+...#",
  "#######",
];

pub(crate) const OR: &[&str] = &[
  "#######",
  "oo+...#",
  "#.+=ooo",
  "oo+...#",
  "#######",
];

pub(crate) const XOR: &[&str] = &[
  "#######",
  "oo+...#",
  "#.+^=oo",
  "oo+...#",
  "#######",
];

/// NAND: (a XOR 1) OR (b XOR 1), one XOR region over two inputs that share
/// the constant 1 (the lime column, kept on by its loop on the left). One step.
const NAND: &[&str] = &[
  "########",
  "ooo+^..#",
  "#..L^..#",
  "#.+L^=OO",
  "#.=L^..#",
  "#..L^..#",
  "ooo+^..#",
  "########",
];

/// Half adder: a and b (left) give their sum (top right) and carry (bottom
/// right). One step.
const HALF_ADDER: &[&str] = &[
  "#######",
  "oo+^=oo",
  "#.+...#",
  "oo+&=oo",
  "#######",
];

/// Full adder: a, b and carry in (left, top to bottom) give the carry out
/// (right, middle) and sum (right, bottom). Two half adders and an OR; carry
/// in waits a step in a buffer to meet the first half adder. Two steps.
const FULL_ADDER: &[&str] = &[
  "###########",
  "oo+&=ssss.#",
  "#.+.....+.#",
  "oo+^=s+&=oo",
  "#.....+...#",
  "oo+=ss+^=oo",
  "###########",
];

/// Set/reset latch: set (top left) turns the output (top right) on, reset
/// (bottom left) turns it off; set wins. Q' = S or (Q and not R): not R is R
/// XOR the constant 1, so a reset takes two steps, a set one.
const LATCH: &[&str] = &[
  "#########",
  "oo+=ooooo",
  "#..&+...#",
  "#...S...#",
  "oo+^=...#",
  "#.LL....#",
  "#.+=....#",
  "#########",
];

/// Oscillator: two wires in a ring, one on: they swap every step. The output
/// copies one of them: on, off, on, off.
const OSCILLATOR_2: &[&str] = &[
  "########",
  "#O+=s..#",
  "#O..s+=o",
  "#O=+s..#",
  "########",
];

/// Oscillator: four wires in a ring, two on: on for two steps, off for two.
const OSCILLATOR_4: &[&str] = &[
  "##########",
  "#OO+=SS..#",
  "#=....+..#",
  "#+....=..#",
  "#ss=+oo+=o",
  "##########",
];

/// Pulse: the four-wire ring with one wire on: on for one step in four.
const PULSE_4: &[&str] = &[
  "##########",
  "#OO+=ss..#",
  "#=....+..#",
  "#+....=..#",
  "#ss=+oo+=o",
  "##########",
];

/// Seven-segment display: each segment is the wire of one pin, so it lights
/// the step its pin does. Pins top to bottom: b a f g e d c (in that order so
/// that no wire crosses another).
pub(crate) const SEVEN_SEGMENT: &[&str] = &[
  "#################",
  "oooooooooooooooo#",
  "#..............o#",
  "ooooooooooooo..o#",
  "#......oooooo..o#",
  "#..............o#",
  "#...oo........oo#",
  "#...oo........oo#",
  "oooooo........oo#",
  "#...oo........oo#",
  "#...oo........oo#",
  "#...oo........oo#",
  "#...............#",
  "ooooooooooooo...#",
  "#......oooooo...#",
  "#...............#",
  "#...oo........oo#",
  "#...oo........oo#",
  "oooooo........oo#",
  "#...oo........oo#",
  "#...oo........oo#",
  "#...oo........oo#",
  "#..............o#",
  "#......oooooo..o#",
  "ooooooooooooo..o#",
  "#..............o#",
  "oooooooooooooooo#",
  "#################",
];

/// The built-in components, in the order the panel lists them.
pub const BUILTINS: &[Builtin] = &[
  Builtin { id: "comp-not", rows: NOT },
  Builtin { id: "comp-and", rows: AND },
  Builtin { id: "comp-or", rows: OR },
  Builtin { id: "comp-xor", rows: XOR },
  Builtin { id: "comp-nand", rows: NAND },
  Builtin { id: "comp-half-adder", rows: HALF_ADDER },
  Builtin { id: "comp-full-adder", rows: FULL_ADDER },
  Builtin { id: "comp-latch", rows: LATCH },
  Builtin { id: "comp-oscillator-2", rows: OSCILLATOR_2 },
  Builtin { id: "comp-oscillator-4", rows: OSCILLATOR_4 },
  Builtin { id: "comp-pulse-4", rows: PULSE_4 },
  Builtin { id: "comp-seven-segment", rows: SEVEN_SEGMENT },
];

/// A built-in component's pixels.
pub fn from_ascii(rows: &[&str]) -> RgbaImage {
  let (w, h) = (rows[0].len() as u32, rows.len() as u32);
  RgbaImage::from_fn(w, h, |x, y| {
    let c = &rows[y as usize][x as usize..x as usize + 1];
    match c {
      "#" => BOX,
      "." => doc::EMPTY,
      _ => doc::px_of(Resel::from(c)),
    }
  })
}

/// All built-in components: those drawn as ASCII, then those drawn by code
/// (`hex_decoder` and `datapath`).
pub fn builtins() -> Vec<Component> {
  let mut all: Vec<Component> = BUILTINS.iter().map(|b| Component { name: b.id.to_string(), img: from_ascii(b.rows), builtin: true }).collect();
  all.push(Component { name: "comp-hex-decoder".into(), img: hex_decoder(), builtin: true });
  for (id, img) in [
    ("comp-register-1", datapath::register(1)),
    ("comp-register-4", datapath::register(4)),
    ("comp-register-8", datapath::register(8)),
    ("comp-gate-4", datapath::gate(4)),
    ("comp-gate-8", datapath::gate(8)),
    ("comp-selector-4", datapath::selector(4)),
    ("comp-selector-8", datapath::selector(8)),
    ("comp-bus-crossing-8", datapath::bus_crossing(8)),
    ("comp-add-sub-8", datapath::add_sub(8)),
    ("comp-ram-16", datapath::ram()),
    ("comp-counter-4", datapath::counter(4)),
    ("comp-counter-8", datapath::counter(8)),
    ("comp-decoder-16", datapath::decoder()),
    ("comp-zero-8", datapath::zero_test(8)),
    ("comp-clock-32", datapath::clock(32)),
    ("comp-stop-clock-32", datapath::stop_clock(32)),
    ("comp-sequencer-4", datapath::sequencer(4)),
    ("comp-sequencer-5", datapath::sequencer(5)),
    ("comp-logic-8", datapath::logic_unit(8)),
    ("comp-shifter-8", datapath::shifter(8)),
    ("comp-instruction-register", datapath::instruction_register()),
    ("comp-flags", datapath::flags()),
    ("comp-byte-display", datapath::byte_display()),
    ("comp-byte-display-large", datapath::large_byte_display()),
    ("comp-control-unit", datapath::control_unit()),
    ("comp-timer-8", datapath::timer(8)),
    ("comp-random-8", datapath::random()),
    ("comp-rom-digits", datapath::rom(&datapath::CHIP_8_DIGITS)),
    ("comp-screen-8", datapath::screen(8, 8)),
    ("comp-screen-64", datapath::screen(64, 32)),
  ] {
    all.push(Component { name: id.into(), img, builtin: true });
  }
  all
}

/// The display's pins, top to bottom: (segment, row). The decoder's outputs
/// are on the same rows, so the two placed side by side, tops level, connect.
pub(crate) const DISPLAY_PINS: [(char, usize); 7] = [('b', 1), ('a', 3), ('f', 8), ('g', 13), ('e', 18), ('d', 24), ('c', 26)];

/// Each segment as an OR of terms over the four bits (b0 first). In a term,
/// `0` and `1` ask for a bit off or on (an AND of those), and `x` and `n` take
/// a bit or its complement into an XOR. Found by a search for the fewest
/// pixels, so terms repeat between segments, and are shared.
const SEGMENT_TERMS: [(char, &[&str]); 7] = [
  ('a', &["0-0-", "-11-", "nxxx"]),
  ('b', &["00-0", "0-0-", "10-1", "11-0", "-00-"]),
  ('c', &["10--", "1-0-", "-00-", "--xx"]),
  ('d', &["01-0", "-0-1", "nxx-"]),
  ('e', &["01--", "0-0-", "-1-1", "--11"]),
  ('f', &["00--", "0-1-", "-010", "-1-1", "--01"]),
  ('g', &["01--", "1--1", "-xxx"]),
];

/// Hex decoder: four bits in (pins on top, b0 on the left) give the seven
/// segments of a hex digit (0-9, A, b, C, d, E, F), on the right at the
/// display's pin rows. Three steps:
///
/// 1. Each bit gives two literal wires, the bit (a buffer) and its
///    complement (XOR with a constant 1, the lime row along the top).
/// 2. The AND plane: each literal is a column of input pixels (wire
///    crossings) with a wire at each of its taps; a tap runs right, crossing
///    the other columns, to its term's input bar, then AND or XOR, an output,
///    and the term's line.
/// 3. The OR plane: each term's line runs right, a crossing with a wire at
///    each of its taps; a tap runs down, crossing the lines under it, to its
///    segment's input bar, then an output, and a wire to the segment's pin.
pub(crate) fn hex_decoder() -> RgbaImage {
  use std::collections::HashMap;
  let mut grid: HashMap<(usize, usize), char> = HashMap::new();
  // Refuses to put one thing over another, so the layout can't silently collide
  fn put_in(grid: &mut HashMap<(usize, usize), char>, x: usize, y: usize, c: char) {
    let old = grid.insert((x, y), c);
    assert!(old.is_none() || old == Some(c), "decoder: ({x}, {y}) is {old:?}, not {c}");
  }
  macro_rules! put {
    ($x:expr, $y:expr, $c:expr) => {
      put_in(&mut grid, $x, $y, $c)
    };
  }
  // Wires that touch, of different signals, must differ in color: by row in
  // the AND plane, by column in the OR plane
  let color = |i: usize| ['o', 's', 'l'][i % 3];
  const X0: usize = 3; // the first literal column
  let lit_x = |lit: usize| X0 + 2 * lit; // literal 2k is bit k, 2k+1 its complement

  // 1. Literals. Bit k's pin is at the top, between its two columns
  for x in 1..=lit_x(7) {
    // (Pins cross it)
    put!(x, 1, if x > X0 && (x - X0) % 4 == 1 { '+' } else { 'L' });
  }
  put!(1, 2, '+'); // the constant's loop
  put!(2, 2, '=');
  for k in 0..4 {
    let (q, m, nq) = (lit_x(2 * k), lit_x(2 * k) + 1, lit_x(2 * k + 1));
    put!(m, 0, 'o'); // the pin
    put!(m, 2, 'o');
    put!(m, 3, 'o');
    put!(q, 3, '+');
    put!(q, 4, '=');
    put!(q, 5, color(6));
    put!(q, 6, color(6));
    put!(nq, 2, 'L');
    put!(nq, 3, '+');
    put!(nq, 4, '^');
    put!(nq, 5, '=');
    put!(nq, 6, color(6));
  }

  // The terms, each once
  let mut terms: Vec<&str> = Vec::new();
  for (_, ts) in SEGMENT_TERMS {
    for t in ts.iter() {
      if !terms.contains(t) {
        terms.push(t);
      }
    }
  }
  let lits = |t: &str| -> Vec<usize> {
    t.chars().enumerate().filter(|(_, c)| *c != '-').map(|(bit, c)| 2 * bit + usize::from(c == '0' || c == 'n')).collect()
  };

  // 2. The AND plane: row 7 is all crossing (under the literals' heads), taps from row 8
  let xa = lit_x(7) + 2; // input bars
  let mut own: HashMap<usize, Vec<usize>> = HashMap::new(); // literal -> its tap rows
  let mut term_row = Vec::new();
  let mut y = 8;
  for t in &terms {
    let ls = lits(t);
    term_row.push(y);
    let logic = if t.contains(['x', 'n']) { '^' } else { '&' };
    for (i, &l) in ls.iter().enumerate() {
      own.entry(l).or_default().push(y + i);
      for x in lit_x(l)..xa {
        let crossing = x > lit_x(l) && (x - X0).is_multiple_of(2) && x <= lit_x(7);
        put!(x, y + i, if crossing { '+' } else { color(y + i) });
      }
      put!(xa, y + i, '+');
      put!(xa + 1, y + i, logic);
    }
    put!(xa + 2, y, '=');
    y += ls.len() + 1;
  }
  let plane_end = y - 2;
  for l in 0..8 {
    for y in 7..=plane_end {
      if !own[&l].contains(&y) {
        put!(lit_x(l), y, '+');
      }
    }
  }

  // 3. The OR plane: segments left to right from the lowest pin up, so the
  // wires to the pins need not cross
  let mut order: Vec<(char, usize)> = DISPLAY_PINS.to_vec();
  order.sort_by_key(|&(_, row)| std::cmp::Reverse(row));
  let xo = xa + 5;
  let mut columns: Vec<(char, usize, usize)> = Vec::new(); // (segment, term, column)
  let mut x = xo;
  for &(seg, _) in &order {
    let ts = SEGMENT_TERMS.iter().find(|(s, _)| *s == seg).unwrap().1;
    for t in ts {
      columns.push((seg, terms.iter().position(|u| u == t).unwrap(), x));
      x += 1;
    }
    x += 1;
  }
  let yb = plane_end + 2; // the segments' input bars
  for (ti, &ty) in term_row.iter().enumerate() {
    let mine: Vec<usize> = columns.iter().filter(|c| c.1 == ti).map(|c| c.2).collect();
    let last = *mine.iter().max().unwrap();
    put!(xa + 3, ty, 's');
    for x in xa + 4..=last {
      if !mine.contains(&x) {
        put!(x, ty, '+');
      }
    }
    for &cx in &mine {
      for y in ty..yb {
        // Under other terms' lines, a crossing
        let other_line = y != ty && term_row.contains(&y) && columns.iter().filter(|c| term_row[c.1] == y).map(|c| c.2).max().is_some_and(|l| cx <= l);
        if !other_line {
          put!(cx, y, color(cx));
        }
      }
    }
  }
  // Bars, outputs, and the wires to the pins: down, right, up a lane, right
  let lanes_x = x + 2;
  let mut by_pin = DISPLAY_PINS.to_vec();
  by_pin.sort_by_key(|&(_, row)| row);
  let width = lanes_x + 2 * by_pin.len() + 1;
  let mut height = 0;
  for &(seg, _) in &order {
    let cols: Vec<usize> = columns.iter().filter(|c| c.0 == seg).map(|c| c.2).collect();
    for &cx in &cols {
      put!(cx, yb, '+');
    }
    let (i, &(_, pin)) = by_pin.iter().enumerate().find(|(_, p)| p.0 == seg).unwrap();
    let (x0, r, lane) = (cols[0], yb + 3 + 2 * i, lanes_x + 2 * i);
    put!(x0, yb + 1, '=');
    for y in yb + 2..=r {
      put!(x0, y, 'o');
    }
    for x in x0..=lane {
      put!(x, r, 'o');
    }
    for y in pin..=r {
      put!(lane, y, 'o');
    }
    for x in lane..width {
      put!(x, pin, 'o');
    }
    height = height.max(r + 2);
  }

  // The box: white, but for the pins
  let rows: Vec<String> = (0..height)
    .map(|y| {
      (0..width)
        .map(|x| match grid.get(&(x, y)) {
          Some(&c) => c,
          None if x == 0 || y == 0 || x == width - 1 || y == height - 1 => '#',
          None => '.',
        })
        .collect()
    })
    .collect();
  let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
  settle(&from_ascii(&rows), 4)
}

/// A component after `steps` steps with its inputs off: wires that start in
/// the state they settle to, so nothing flickers when it is placed.
pub(crate) fn settle(img: &RgbaImage, steps: usize) -> RgbaImage {
  let mut board = doc::blank(img.width() + 2, img.height() + 2);
  doc::paste(&mut board, img, 1, 1);
  let mut rc = crate::sim::compile(&board);
  for _ in 0..steps {
    rc.iterate();
  }
  crate::sim::write_state(&rc, &mut board);
  doc::copy_rect(&board, (1, 1), (img.width() as i64, img.height() as i64))
}

/// Which color each wire color becomes when placed: `map[c as usize]` for
/// orange, sapphire and lime (in `WireColor::ALL` order).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WireMap(pub [WireColor; 3]);

impl Default for WireMap {
  fn default() -> Self {
    WireMap(WireColor::ALL)
  }
}

impl WireMap {
  fn index(c: WireColor) -> usize {
    WireColor::ALL.iter().position(|&x| x == c).unwrap()
  }

  pub fn get(&self, c: WireColor) -> WireColor {
    self.0[Self::index(c)]
  }

  /// Swap two colors in what the wires become (as Board > Swap wire colors
  /// would, after placing).
  pub fn swap(&mut self, a: WireColor, b: WireColor) {
    for c in &mut self.0 {
      *c = if *c == a { b } else if *c == b { a } else { *c };
    }
  }

  pub fn is_identity(&self) -> bool {
    *self == WireMap::default()
  }

  /// `img` with its wires recolored, each keeping its state.
  pub fn apply(&self, img: &RgbaImage) -> RgbaImage {
    let mut out = img.clone();
    if self.is_identity() {
      return out;
    }
    for px in out.pixels_mut() {
      let resel = doc::resel_of(*px);
      if let (Some(c), Some(on)) = (WireColor::of(resel), resel.wire_state()) {
        // Only exact palette colors: decoration near a wire color stays
        if doc::px_of(resel) == *px {
          *px = doc::px_of(self.get(c).resel(on));
        }
      }
    }
    out
  }
}

/// How placed components are turned: flipped left to right (or not), then
/// turned clockwise a number of quarter turns. Any run of flips and turns
/// comes down to one of these eight.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Orient {
  pub flip: bool,
  /// Quarter turns clockwise, 0 to 3
  pub cw: u8,
}

impl Orient {
  /// This orientation, then `turn`.
  pub fn then(self, turn: doc::Turn) -> Orient {
    use doc::Turn::*;
    // A flip after k turns is the same as -k turns after the flip; a
    // vertical flip is a horizontal one then a half turn
    match turn {
      Cw => Orient { cw: (self.cw + 1) % 4, ..self },
      Ccw => Orient { cw: (self.cw + 3) % 4, ..self },
      FlipH => Orient { flip: !self.flip, cw: (4 - self.cw) % 4 },
      FlipV => Orient { flip: !self.flip, cw: (6 - self.cw) % 4 },
    }
  }

  pub fn is_identity(&self) -> bool {
    *self == Orient::default()
  }

  pub fn apply(&self, img: &RgbaImage) -> RgbaImage {
    let mut out = if self.flip { doc::turn_image(img, doc::Turn::FlipH) } else { img.clone() };
    for _ in 0..self.cw {
      out = doc::turn_image(&out, doc::Turn::Cw);
    }
    out
  }
}

/// Does `name` match the search text? Case is ignored, and every word of the
/// search must be in the name.
pub fn matches(name: &str, search: &str) -> bool {
  let name = name.to_lowercase();
  search.to_lowercase().split_whitespace().all(|w| name.contains(w))
}

/// The most base64 text kept for custom components in all (browser storage is small)
pub const MAX_STORED: usize = 1_000_000;

/// Custom components for storage: one per line, the name and a PNG in base64, separated by a tab.
pub fn to_storage(custom: &[Component]) -> String {
  use base64::Engine as _;
  custom
    .iter()
    .filter_map(|c| Some(format!("{}\t{}", clean_name(&c.name), base64::engine::general_purpose::STANDARD.encode(doc::encode_png(&c.img).ok()?))))
    .collect::<Vec<_>>()
    .join("\n")
}

/// Lines that do not parse are skipped.
pub fn from_storage(s: &str) -> Vec<Component> {
  use base64::Engine as _;
  s.lines()
    .filter_map(|line| {
      let (name, b64) = line.split_once('\t')?;
      let bytes = base64::engine::general_purpose::STANDARD.decode(b64).ok()?;
      let img = doc::decode_png(&bytes).ok()?;
      Some(Component { name: name.to_string(), img, builtin: false })
    })
    .collect()
}

/// A name with no tabs or line breaks (they separate stored components), trimmed.
pub fn clean_name(name: &str) -> String {
  name.replace(['\t', '\n', '\r'], " ").trim().to_string()
}

/// The custom components as a .zip of PNGs, `<name>.png` each (names made safe
/// for files, and unique).
pub fn export_zip(custom: &[Component]) -> Result<Vec<u8>, String> {
  let mut used = std::collections::HashSet::new();
  let mut files = Vec::new();
  for c in custom {
    let base: String = clean_name(&c.name).chars().map(|ch| if ch.is_alphanumeric() || " -_.()".contains(ch) { ch } else { '_' }).collect();
    let base = if base.trim_matches('.').is_empty() { "component".to_string() } else { base };
    let mut name = format!("{base}.png");
    let mut n = 2;
    while !used.insert(name.to_lowercase()) {
      name = format!("{base} {n}.png");
      n += 1;
    }
    files.push((name, doc::encode_png(&c.img)?));
  }
  Ok(zip::write(&files))
}

/// Components from a .zip (each PNG in it) or a single PNG, named after their
/// files; and the names of the PNGs in the .zip that could not be read.
pub fn import(name: &str, bytes: &[u8]) -> Result<(Vec<Component>, Vec<String>), String> {
  let stem = |n: &str| {
    let file = n.rsplit(['/', '\\']).next().unwrap_or(n);
    clean_name(file.strip_suffix(".png").or_else(|| file.strip_suffix(".PNG")).unwrap_or(file))
  };
  if !bytes.starts_with(b"PK") {
    return Ok((vec![Component { name: stem(name), img: doc::decode_png(bytes)?, builtin: false }], Vec::new()));
  }
  let (mut out, mut skipped) = (Vec::new(), Vec::new());
  for (file, data) in zip::read(bytes)? {
    let base = file.rsplit('/').next().unwrap_or(&file);
    // Skip folders, other files, and the hidden files macOS adds to zips
    if !base.to_lowercase().ends_with(".png") || base.starts_with("._") || file.starts_with("__MACOSX/") {
      continue;
    }
    match data.and_then(|d| doc::decode_png(&d)) {
      Ok(img) => out.push(Component { name: stem(&file), img, builtin: false }),
      Err(_) => skipped.push(clean_name(base)),
    }
  }
  Ok((out, skipped))
}

/// Just enough of the .zip format: writing without compression (PNGs are
/// compressed already), and reading stored or deflated files.
mod zip {
  const LOCAL: u32 = 0x0403_4b50;
  const CENTRAL: u32 = 0x0201_4b50;
  const END: u32 = 0x0605_4b50;
  /// Flag bit 11: the names are UTF-8
  const UTF8: u16 = 1 << 11;

  pub fn write(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, data) in files {
      let offset = out.len() as u32;
      let crc = crc32fast::hash(data);
      let header = |buf: &mut Vec<u8>, sig: u32, central: bool| {
        buf.extend(sig.to_le_bytes());
        if central {
          buf.extend(20u16.to_le_bytes()); // made by
        }
        for v in [20u16, UTF8, 0, 0, 0] {
          buf.extend(v.to_le_bytes()); // version needed, flags, stored, time, date
        }
        for v in [crc, data.len() as u32, data.len() as u32] {
          buf.extend(v.to_le_bytes());
        }
        buf.extend((name.len() as u16).to_le_bytes());
        buf.extend(0u16.to_le_bytes()); // extra
        if central {
          for v in [0u16, 0, 0] {
            buf.extend(v.to_le_bytes()); // comment, disk, internal attributes
          }
          buf.extend(0u32.to_le_bytes()); // external attributes
          buf.extend(offset.to_le_bytes());
        }
        buf.extend(name.as_bytes());
      };
      header(&mut out, LOCAL, false);
      out.extend(data);
      header(&mut central, CENTRAL, true);
    }
    let (cd_offset, cd_size) = (out.len() as u32, central.len() as u32);
    out.extend(central);
    out.extend(END.to_le_bytes());
    for v in [0u16, 0, files.len() as u16, files.len() as u16] {
      out.extend(v.to_le_bytes());
    }
    out.extend(cd_size.to_le_bytes());
    out.extend(cd_offset.to_le_bytes());
    out.extend(0u16.to_le_bytes());
    out
  }

  fn u16_at(b: &[u8], i: usize) -> Result<usize, String> {
    b.get(i..i + 2).map(|s| u16::from_le_bytes([s[0], s[1]]) as usize).ok_or_else(|| "zip: cut short".to_string())
  }

  fn u32_at(b: &[u8], i: usize) -> Result<usize, String> {
    b.get(i..i + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]) as usize).ok_or_else(|| "zip: cut short".to_string())
  }

  /// A file in a zip: its path, and its contents or what is wrong with them
  pub type File = (String, Result<Vec<u8>, String>);

  /// Every file in the zip. Err if the zip's own directory can't be read.
  pub fn read(b: &[u8]) -> Result<Vec<File>, String> {
    // The end record is last, before a comment of at most 64 KiB
    let end = (0..b.len().saturating_sub(21)).rev().take(65_536 + 22).find(|&i| u32_at(b, i) == Ok(END as usize)).ok_or("not a zip file")?;
    let count = u16_at(b, end + 10)?;
    let mut at = u32_at(b, end + 16)?;
    let mut files = Vec::new();
    for _ in 0..count {
      if u32_at(b, at)? != CENTRAL as usize {
        return Err("zip: bad directory".into());
      }
      let (method, crc) = (u16_at(b, at + 10)?, u32_at(b, at + 16)? as u32);
      let (size, name_len) = (u32_at(b, at + 20)?, u16_at(b, at + 28)?);
      let (extra, comment, local) = (u16_at(b, at + 30)?, u16_at(b, at + 32)?, u32_at(b, at + 42)?);
      let name = String::from_utf8_lossy(b.get(at + 46..at + 46 + name_len).ok_or("zip: cut short")?).into_owned();
      at += 46 + name_len + extra + comment;
      let data = contents(b, local, size, method, crc);
      files.push((name, data));
    }
    Ok(files)
  }

  /// The contents of the file whose own header is at `local`
  fn contents(b: &[u8], local: usize, size: usize, method: usize, crc: u32) -> Result<Vec<u8>, String> {
    if u32_at(b, local)? != LOCAL as usize {
      return Err("zip: bad file header".into());
    }
    let start = local + 30 + u16_at(b, local + 26)? + u16_at(b, local + 28)?;
    let raw = b.get(start..start + size).ok_or("zip: cut short")?;
    let data = match method {
      0 => raw.to_vec(),
      8 => miniz_oxide::inflate::decompress_to_vec(raw).map_err(|e| format!("zip: {e:?}"))?,
      m => return Err(format!("zip: unknown compression ({m})")),
    };
    if crc32fast::hash(&data) != crc {
      return Err("zip: damaged".into());
    }
    Ok(data)
  }
}

/// A component under test, with its pins at (x, y) on its edge.
#[cfg(test)]
pub(crate) struct Bench {
  pub rc: reso::ResoCircuit,
}

#[cfg(test)]
impl Bench {
  pub fn new(rows: &[&str]) -> Self {
    Self::of(&from_ascii(rows))
  }

  pub fn of(img: &RgbaImage) -> Self {
    // A black margin, so nothing touches across the torus's edges
    let mut board = doc::blank(img.width() + 2, img.height() + 2);
    doc::paste(&mut board, img, 1, 1);
    Bench { rc: crate::sim::compile(&board) }
  }

  pub fn wire(&self, (x, y): (usize, usize)) -> usize {
    let ri = self.rc.rm.xy_to_region[x + 1][y + 1];
    self.rc.rm.wire_regions.iter().position(|&r| r == ri).expect("a pin is a wire")
  }

  pub fn get(&self, pin: (usize, usize)) -> bool {
    self.rc.wire_state[self.wire(pin)]
  }

  /// Hold the inputs at these values for `steps` steps.
  pub fn run(&mut self, inputs: &[((usize, usize), bool)], steps: usize) {
    for _ in 0..steps {
      // The pin's whole wire group, as a wire driven from outside would be
      for &(pin, v) in inputs {
        let g = self.rc.wg.wire_to_group[self.wire(pin)];
        for wi in self.rc.wg.group_to_wires[g].clone() {
          self.rc.wire_state[wi] = v;
        }
      }
      self.rc.iterate();
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  /// Check a gate's truth table: inputs held for `delay` steps, then each output.
  fn truth_table(rows: &[&str], ins: &[(usize, usize)], outs: &[(usize, usize)], delay: usize, f: impl Fn(&[bool]) -> Vec<bool>) {
    for bits in 0..1u32 << ins.len() {
      let vals: Vec<bool> = (0..ins.len()).map(|i| bits >> i & 1 == 1).collect();
      let mut b = Bench::new(rows);
      let held: Vec<_> = ins.iter().copied().zip(vals.iter().copied()).collect();
      b.run(&held, delay);
      let got: Vec<bool> = outs.iter().map(|&p| b.get(p)).collect();
      assert_eq!(got, f(&vals), "inputs {vals:?}");
    }
  }

  #[test]
  fn gates_compute_their_truth_tables() {
    truth_table(NOT, &[(0, 1)], &[(6, 1)], 1, |v| vec![!v[0]]);
    let two = [(0, 1), (0, 3)];
    truth_table(AND, &two, &[(6, 2)], 1, |v| vec![v[0] && v[1]]);
    truth_table(OR, &two, &[(6, 2)], 1, |v| vec![v[0] || v[1]]);
    truth_table(XOR, &two, &[(6, 2)], 1, |v| vec![v[0] ^ v[1]]);
    truth_table(NAND, &[(0, 1), (0, 6)], &[(7, 3)], 1, |v| vec![!(v[0] && v[1])]);
    truth_table(HALF_ADDER, &two, &[(6, 1), (6, 3)], 1, |v| vec![v[0] ^ v[1], v[0] && v[1]]);
    truth_table(FULL_ADDER, &[(0, 1), (0, 3), (0, 5)], &[(10, 5), (10, 3)], 2, |v| {
      let n = v.iter().filter(|&&b| b).count();
      vec![n % 2 == 1, n >= 2]
    });
  }

  #[test]
  fn gates_start_in_their_steady_state() {
    // With every input off, nothing changes: the outputs already show it
    for rows in [NOT, AND, OR, XOR, NAND, HALF_ADDER, FULL_ADDER, LATCH] {
      let mut b = Bench::new(rows);
      let before = b.rc.wire_state.clone();
      b.run(&[], 3);
      assert_eq!(b.rc.wire_state, before, "{rows:?}");
    }
  }

  #[test]
  fn latch_sets_holds_and_resets() {
    let (s, r, q) = ((0, 1), (0, 4), (8, 1));
    let mut b = Bench::new(LATCH);
    b.run(&[(s, true), (r, false)], 1);
    assert!(b.get(q), "set");
    b.run(&[(s, false), (r, false)], 5);
    assert!(b.get(q), "holds");
    b.run(&[(s, false), (r, true)], 2);
    assert!(!b.get(q), "reset");
    b.run(&[(s, false), (r, false)], 5);
    assert!(!b.get(q), "stays off");
    b.run(&[(s, true), (r, true)], 3);
    assert!(b.get(q), "set wins");
  }

  #[test]
  fn oscillators_keep_time() {
    for (rows, pattern) in [(OSCILLATOR_2, [true, false, true, false, true, false, true, false]), (OSCILLATOR_4, [true, true, false, false, true, true, false, false]), (PULSE_4, [true, false, false, false, true, false, false, false])] {
      let out = (rows[0].len() - 1, rows.iter().position(|r| r.ends_with('o')).unwrap());
      let mut b = Bench::new(rows);
      let mut seen = Vec::new();
      for _ in 0..12 {
        b.run(&[], 1);
        seen.push(b.get(out));
      }
      // Some phase of the expected pattern, repeating
      assert!((0..8).any(|p| seen.iter().enumerate().all(|(i, &v)| v == pattern[(i + p) % 8])), "{seen:?}");
    }
  }

  #[test]
  fn seven_segment_pins_light_their_segments() {
    let img = from_ascii(SEVEN_SEGMENT);
    let rc = crate::sim::compile(&img);
    let pins: Vec<usize> = (0..img.height()).filter(|&y| WireColor::of(doc::resel_of(*img.get_pixel(0, y))).is_some()).map(|y| y as usize).collect();
    assert_eq!(pins.len(), 7, "seven pins");
    // Seven wires in all, one per pin, each with a 12-pixel segment
    assert_eq!(rc.rm.wire_regions.len(), 7);
    for y in pins {
      let ri = rc.rm.xy_to_region[0][y];
      assert!(rc.rm.region_to_xys[ri].len() >= 12, "pin at row {y}");
    }
  }

  #[test]
  fn builtins_are_boxed_with_pins_on_the_edge() {
    for b in BUILTINS {
      assert!(b.rows.iter().all(|r| r.len() == b.rows[0].len()), "{}: rows of one length", b.id);
    }
    for c in builtins() {
      let img = &c.img;
      let (w, h) = img.dimensions();
      // The edge is the box, or pins (wires)
      for (x, y) in (0..w).flat_map(|x| [(x, 0), (x, h - 1)]).chain((0..h).flat_map(|y| [(0, y), (w - 1, y)])) {
        let px = *img.get_pixel(x, y);
        assert!(px == BOX || WireColor::of(doc::resel_of(px)).is_some(), "{}: edge at ({x}, {y})", c.name);
      }
      // The corners are box
      for (x, y) in [(0, 0), (w - 1, 0), (0, h - 1), (w - 1, h - 1)] {
        assert_eq!(*img.get_pixel(x, y), BOX, "{}: corner", c.name);
      }
      // Small, but for the display and those drawn by code
      if BUILTINS.iter().any(|b| b.id == c.name) && c.name != "comp-seven-segment" {
        assert!(w <= 12 && h <= 8, "{}: {w}x{h}", c.name);
      }
    }
  }

  #[test]
  fn hex_decoder_drives_the_display() {
    const DIGITS: [&str; 16] = ["abcdef", "bc", "abdeg", "abcdg", "bcfg", "acdfg", "acdefg", "abc", "abcdefg", "abcdfg", "abcefg", "cdefg", "adef", "bcdeg", "adefg", "aefg"];
    let dec = hex_decoder();
    let (w, h) = dec.dimensions();
    // Inputs: the four pins on top, b0 first
    let ins: Vec<(usize, usize)> = (0..w).filter(|&x| WireColor::of(doc::resel_of(*dec.get_pixel(x, 0))).is_some()).map(|x| (x as usize, 0)).collect();
    assert_eq!(ins.len(), 4);
    // Outputs: on the display's pin rows, on the right
    for (_, row) in DISPLAY_PINS {
      assert!(WireColor::of(doc::resel_of(*dec.get_pixel(w - 1, row as u32))).is_some(), "pin at row {row}");
    }
    let rows: Vec<String> = (0..h).map(|y| (0..w).map(|x| ascii_char(*dec.get_pixel(x, y))).collect()).collect();
    let rows: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    for (n, digit) in DIGITS.iter().enumerate() {
      let mut b = Bench::new(&rows);
      let held: Vec<_> = ins.iter().enumerate().map(|(k, &p)| (p, n >> k & 1 == 1)).collect();
      b.run(&held, 3);
      for (seg, row) in DISPLAY_PINS {
        assert_eq!(b.get((w as usize - 1, row)), digit.contains(seg), "digit {n:X}, segment {seg}");
      }
    }
    // Placed beside the display, they connect: one wire per segment
    let disp = from_ascii(SEVEN_SEGMENT);
    let mut board = doc::blank(w + disp.width() + 2, h.max(disp.height()) + 2);
    doc::paste(&mut board, &dec, 1, 1);
    doc::paste(&mut board, &disp, 1 + w as i64, 1);
    let rc = crate::sim::compile(&board);
    for (_, row) in DISPLAY_PINS {
      let (a, b) = (rc.rm.xy_to_region[w as usize][row + 1], rc.rm.xy_to_region[w as usize + 1][row + 1]);
      assert_eq!(a, b, "row {row} joins");
    }
    // And with the inputs off, it shows 0 from the start
    let mut b = Bench::new(&rows);
    let before = b.rc.wire_state.clone();
    b.run(&[], 2);
    assert_eq!(b.rc.wire_state, before, "settled");
  }

  /// A pixel as a `from_ascii` character
  fn ascii_char(px: Px) -> char {
    if px == BOX {
      return '#';
    }
    match doc::resel_of(px) {
      Resel::Empty => '.',
      r => doc::ascii_of(r).chars().next().unwrap(),
    }
  }

  #[test]
  fn wire_map_swaps_colors_and_keeps_state() {
    let img = from_ascii(&["oOsSlL&#"]);
    let mut m = WireMap::default();
    assert_eq!(m.apply(&img), img);
    m.swap(WireColor::Orange, WireColor::Lime);
    assert_eq!(m.apply(&img), from_ascii(&["lLsSoO&#"]));
    m.swap(WireColor::Orange, WireColor::Sapphire);
    // Orange went to lime; sapphire to orange; lime to orange then sapphire
    assert_eq!(m.apply(&img), from_ascii(&["lLoOsS&#"]));
    m.swap(WireColor::Sapphire, WireColor::Orange);
    m.swap(WireColor::Orange, WireColor::Lime);
    assert!(m.is_identity());
  }

  #[test]
  fn orientations_compose_like_the_turns() {
    use doc::Turn::*;
    let img = from_ascii(&["oO.", "s.&"]);
    // Every sequence of up to three turns
    let turns = [Cw, Ccw, FlipH, FlipV];
    for a in turns {
      for b in turns {
        for c in turns {
          let o = Orient::default().then(a).then(b).then(c);
          let direct = [a, b, c].iter().fold(img.clone(), |im, &t| doc::turn_image(&im, t));
          assert_eq!(o.apply(&img), direct, "{a:?} {b:?} {c:?}");
        }
      }
    }
    assert!(Orient::default().then(FlipV).then(FlipV).is_identity());
    assert!(Orient::default().then(Cw).then(Ccw).is_identity());
  }

  #[test]
  fn search_matches_every_word() {
    assert!(matches("Full adder", "add"));
    assert!(matches("Full adder", "ADDER full"));
    assert!(!matches("Half adder", "full adder"));
    assert!(matches("anything", "  "));
  }

  #[test]
  fn custom_components_survive_storage() {
    let custom = vec![
      Component { name: "my\tgate".into(), img: from_ascii(AND), builtin: false },
      Component { name: "Decor".into(), img: RgbaImage::from_pixel(2, 1, Rgba([1, 2, 3, 40])), builtin: false },
    ];
    let back = from_storage(&format!("{}\nbad line", to_storage(&custom)));
    assert_eq!(back.len(), 2);
    assert_eq!(back[0].name, "my gate");
    assert_eq!((back[0].img.clone(), back[1].img.clone()), (custom[0].img.clone(), custom[1].img.clone()));
  }

  #[test]
  fn zips_round_trip_with_unique_names() {
    let custom = vec![
      Component { name: "Adder".into(), img: from_ascii(HALF_ADDER), builtin: false },
      Component { name: "adder".into(), img: from_ascii(NOT), builtin: false },
      Component { name: "a/b:c".into(), img: from_ascii(OR), builtin: false },
    ];
    let bytes = export_zip(&custom).unwrap();
    let names: Vec<String> = zip::read(&bytes).unwrap().into_iter().map(|(n, _)| n).collect();
    assert_eq!(names, ["Adder.png", "adder 2.png", "a_b_c.png"]);
    let back = import("parts.zip", &bytes).unwrap().0;
    assert_eq!(back.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["Adder", "adder 2", "a_b_c"]);
    assert_eq!(back[1].img, custom[1].img);
  }

  #[test]
  fn zips_from_other_tools_open() {
    // Deflated, in a folder, with a macOS resource file and a text file
    let png = doc::encode_png(&from_ascii(XOR)).unwrap();
    let deflated = miniz_oxide::deflate::compress_to_vec(&png, 6);
    let mut bytes = zip::write(&[("parts/xor.png".into(), png.clone()), ("__MACOSX/parts/._xor.png".into(), vec![0; 4]), ("readme.txt".into(), b"hi".to_vec())]);
    // Make the first file deflated: method 8 and the new size, in both headers
    let at = bytes.windows(4).position(|w| w == b"PK\x03\x04").unwrap();
    let start = at + 30 + "parts/xor.png".len();
    bytes.splice(start..start + png.len(), deflated.iter().copied());
    let fix = |b: &mut Vec<u8>, at: usize, size_at: usize| {
      b[at..at + 2].copy_from_slice(&8u16.to_le_bytes());
      b[size_at..size_at + 4].copy_from_slice(&(deflated.len() as u32).to_le_bytes());
    };
    fix(&mut bytes, at + 8, at + 18);
    let cd = bytes.windows(4).position(|w| w == b"PK\x01\x02").unwrap();
    fix(&mut bytes, cd + 10, cd + 20);
    // The later local headers moved: fix their offsets in the directory, and the directory's
    let moved = png.len() as i64 - deflated.len() as i64;
    let mut i = cd;
    while bytes[i..i + 4] == *b"PK\x01\x02" {
      let off = u32::from_le_bytes(bytes[i + 42..i + 46].try_into().unwrap()) as i64;
      if off > at as i64 {
        bytes[i + 42..i + 46].copy_from_slice(&((off - moved) as u32).to_le_bytes());
      }
      let n = 46 + u16::from_le_bytes([bytes[i + 28], bytes[i + 29]]) as usize;
      i += n;
    }
    let end = bytes.len() - 22;
    bytes[end + 16..end + 20].copy_from_slice(&(cd as u32).to_le_bytes());
    let back = import("parts.zip", &bytes).unwrap().0;
    assert_eq!(back.len(), 1);
    assert_eq!((back[0].name.as_str(), &back[0].img), ("xor", &from_ascii(XOR)));
    // A single PNG works too; junk does not
    assert_eq!(import("Mine.png", &png).unwrap().0[0].name, "Mine");
    assert!(import("x.zip", b"PK\x03\x04nonsense").is_err());
    // A PNG that can't be read, or is damaged in the zip, doesn't keep the others out
    let mut bytes = zip::write(&[("good.png".into(), png.clone()), ("sub/bad.png".into(), b"not a png".to_vec()), ("hurt.png".into(), png.clone())]);
    let at = bytes.windows(8).position(|w| w == b"hurt.png").unwrap() + 8 + png.len() / 2;
    bytes[at] ^= 0xff;
    let (found, skipped) = import("x.zip", &bytes).unwrap();
    assert_eq!(found.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["good"]);
    assert_eq!(skipped, ["bad.png", "hurt.png"]);
  }
}
