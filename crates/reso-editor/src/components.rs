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
const NOT: &[&str] = &[
  "#######",
  "oo+^=OO",
  "#.LL..#",
  "#.+=..#",
  "#######",
];

/// AND, OR and XOR: both inputs touch one input region. One step.
const AND: &[&str] = &[
  "#######",
  "oo+...#",
  "#.+&=oo",
  "oo+...#",
  "#######",
];

const OR: &[&str] = &[
  "#######",
  "oo+...#",
  "#.+=ooo",
  "oo+...#",
  "#######",
];

const XOR: &[&str] = &[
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
const SEVEN_SEGMENT: &[&str] = &[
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

/// All built-in components.
pub fn builtins() -> Vec<Component> {
  BUILTINS.iter().map(|b| Component { name: b.id.to_string(), img: from_ascii(b.rows), builtin: true }).collect()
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

/// Components from a .zip (each PNG in it) or a single PNG, named after their files.
pub fn import(name: &str, bytes: &[u8]) -> Result<Vec<Component>, String> {
  let stem = |n: &str| {
    let file = n.rsplit(['/', '\\']).next().unwrap_or(n);
    clean_name(file.strip_suffix(".png").or_else(|| file.strip_suffix(".PNG")).unwrap_or(file))
  };
  if !bytes.starts_with(b"PK") {
    return Ok(vec![Component { name: stem(name), img: doc::decode_png(bytes)?, builtin: false }]);
  }
  let mut out = Vec::new();
  for (file, data) in zip::read(bytes)? {
    let base = file.rsplit('/').next().unwrap_or(&file);
    // Skip folders, other files, and the hidden files macOS adds to zips
    if !base.to_lowercase().ends_with(".png") || base.starts_with("._") || file.starts_with("__MACOSX/") {
      continue;
    }
    out.push(Component { name: stem(&file), img: doc::decode_png(&data)?, builtin: false });
  }
  Ok(out)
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

  /// Every file in the zip: (path, contents).
  pub fn read(b: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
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
      if u32_at(b, local)? != LOCAL as usize {
        return Err("zip: bad file header".into());
      }
      let start = local + 30 + u16_at(b, local + 26)? + u16_at(b, local + 28)?;
      let raw = b.get(start..start + size).ok_or("zip: cut short")?;
      let data = match method {
        0 => raw.to_vec(),
        8 => miniz_oxide::inflate::decompress_to_vec(raw).map_err(|e| format!("zip: {e:?}"))?,
        m => return Err(format!("zip: {name}: unknown compression ({m})")),
      };
      if crc32fast::hash(&data) != crc {
        return Err(format!("zip: {name} is damaged"));
      }
      files.push((name, data));
    }
    Ok(files)
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use reso::ResoCircuit;

  /// A component under test, with its pins at (x, y) on its edge.
  struct Bench {
    rc: ResoCircuit,
  }

  impl Bench {
    fn new(rows: &[&str]) -> Self {
      // A black margin, so nothing touches across the torus's edges
      let img = from_ascii(rows);
      let mut board = doc::blank(img.width() + 2, img.height() + 2);
      doc::paste(&mut board, &img, 1, 1);
      Bench { rc: crate::sim::compile(&board) }
    }

    fn wire(&self, (x, y): (usize, usize)) -> usize {
      let ri = self.rc.rm.xy_to_region[x + 1][y + 1];
      self.rc.rm.wire_regions.iter().position(|&r| r == ri).expect("a pin is a wire")
    }

    fn get(&self, pin: (usize, usize)) -> bool {
      self.rc.wire_state[self.wire(pin)]
    }

    /// Hold the inputs at these values for `steps` steps.
    fn run(&mut self, inputs: &[((usize, usize), bool)], steps: usize) {
      for _ in 0..steps {
        for &(pin, v) in inputs {
          let wi = self.wire(pin);
          self.rc.wire_state[wi] = v;
        }
        self.rc.iterate();
      }
    }
  }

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
      let img = from_ascii(b.rows);
      assert!(b.rows.iter().all(|r| r.len() == b.rows[0].len()), "{}: rows of one length", b.id);
      let (w, h) = img.dimensions();
      for x in 0..w {
        assert_eq!(*img.get_pixel(x, 0), BOX, "{}: top", b.id);
        assert_eq!(*img.get_pixel(x, h - 1), BOX, "{}: bottom", b.id);
      }
      // The sides are the box, or pins (wires)
      for y in 0..h {
        for x in [0, w - 1] {
          let px = *img.get_pixel(x, y);
          assert!(px == BOX || WireColor::of(doc::resel_of(px)).is_some(), "{}: side at ({x}, {y})", b.id);
        }
      }
      // Small, but for the display
      if b.id != "comp-seven-segment" {
        assert!(w <= 12 && h <= 8, "{}: {w}x{h}", b.id);
      }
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
    let back = import("parts.zip", &bytes).unwrap();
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
    let back = import("parts.zip", &bytes).unwrap();
    assert_eq!(back.len(), 1);
    assert_eq!((back[0].name.as_str(), &back[0].img), ("xor", &from_ascii(XOR)));
    // A single PNG works too; junk does not
    assert_eq!(import("Mine.png", &png).unwrap()[0].name, "Mine");
    assert!(import("x.zip", b"PK\x03\x04nonsense").is_err());
  }
}
