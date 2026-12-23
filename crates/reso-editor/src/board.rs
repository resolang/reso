//! board.rs: Builds a board out of components: places them, routes the wires
//! between their pins, and checks the result. For the example boards on the
//! website (`boards`) and the computer (`computer`), not used by the editor.
//!
//! Wires run on a grid of every second pixel, so two never touch by accident,
//! not even at corners. Those that run across are orange, those that run down
//! are sapphire, and where one turns, an input pixel (a crossing with only one
//! wire) changes its color. So where two wires meet, they can always cross.
//! Crossings take no time, so routing adds no delay.

use image::{Rgba, RgbaImage};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};

use crate::doc;

type Xy = (i32, i32);
/// A grid point, and the direction a wire came to it in.
type Going = (Xy, usize);

/// The color of labels: decoration.
const LABEL: Rgba<u8> = Rgba([150, 158, 168, 255]);

/// A pin on a board: its pixel, and the way out of its component.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pin {
  pub at: Xy,
  out: Xy,
}

/// A component on the board.
#[derive(Clone, Copy, Debug)]
pub struct Part {
  x: i32,
  y: i32,
  w: i32,
  h: i32,
  turn: Option<doc::Turn>,
}

impl Part {
  /// The pin at (x, y) in the component, as it was before any turn.
  pub fn pin(&self, x: usize, y: usize) -> Pin {
    let (x, y) = (x as i32, y as i32);
    let (x, y) = match self.turn {
      None => (x, y),
      Some(doc::Turn::Cw) => (self.w - 1 - y, x),
      Some(doc::Turn::FlipH) => (self.w - 1 - x, y),
      Some(_) => unimplemented!("other turns"),
    };
    let out = if x == 0 { (-1, 0) } else if x == self.w - 1 { (1, 0) } else if y == 0 { (0, -1) } else if y == self.h - 1 { (0, 1) } else { panic!("({x}, {y}) is not on the edge") };
    Pin { at: (self.x + x, self.y + y), out }
  }

  /// The pins of a number on the left or right side, bit 0 first.
  pub fn side(&self, x: usize, y: usize, bits: usize) -> Vec<Pin> {
    (0..bits).map(|k| self.pin(x, y + crate::datapath::PITCH * k)).collect()
  }
}

/// Grid directions: right, down, left, up. Even ones run across.
const DIRS: [Xy; 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

/// The routed wires: each net's edges, and who runs across and down at each grid point.
#[derive(Default)]
struct Routes {
  /// (from, axis): the edge to the right (0) or down (1) of a grid point
  edges: HashMap<(Xy, usize), usize>,
  owner: [HashMap<Xy, usize>; 2],
}

pub struct Board {
  pub img: RgbaImage,
  nets: Vec<Vec<Pin>>,
  parts: Vec<Part>,
  /// Where labels are: (x, y, width)
  labels: Vec<(i32, i32, i32)>,
  /// Pins that a component joins with only wires
  through: Vec<(Pin, Pin)>,
  /// The nets with a straight wire of their own: its column, and first and last row
  trunks: HashMap<usize, (i32, i32, i32)>,
}

impl Board {
  pub fn new(w: u32, h: u32) -> Self {
    Board { img: doc::blank(w, h), nets: vec![], parts: vec![], labels: vec![], through: vec![], trunks: HashMap::new() }
  }

  pub fn place(&mut self, img: &RgbaImage, x: i32, y: i32) -> Part {
    let (w, h) = (img.width() as i32, img.height() as i32);
    assert!(x > 0 && y > 0 && x + w < self.img.width() as i32 && y + h < self.img.height() as i32, "a part at ({x}, {y}), {w}x{h}, is off the board");
    for (i, j, px) in img.enumerate_pixels() {
      let at = self.img.get_pixel_mut(x as u32 + i, y as u32 + j);
      assert_eq!(*at, doc::EMPTY, "two parts overlap at ({}, {})", x + i as i32, y + j as i32);
      *at = *px;
    }
    let part = Part { x, y, w, h, turn: None };
    self.parts.push(part);
    part
  }

  /// The component turned clockwise: its outputs point down.
  pub fn place_turned(&mut self, img: &RgbaImage, x: i32, y: i32) -> Part {
    Part { turn: Some(doc::Turn::Cw), ..self.place(&doc::turn_image(img, doc::Turn::Cw), x, y) }
  }

  /// The component mirrored: its inputs are on the right, its outputs on the left.
  pub fn place_flipped(&mut self, img: &RgbaImage, x: i32, y: i32) -> Part {
    Part { turn: Some(doc::Turn::FlipH), ..self.place(&doc::turn_image(img, doc::Turn::FlipH), x, y) }
  }

  /// Connect pins to one straight wire, down column x between two rows (all
  /// even): a wire of a bus.
  pub fn trunk(&mut self, x: i32, rows: (i32, i32), pins: &[Pin]) {
    self.trunks.insert(self.nets.len(), (x, rows.0, rows.1));
    self.wire(pins);
  }

  /// Connect pins with a wire.
  pub fn wire(&mut self, pins: &[Pin]) {
    self.nets.push(pins.to_vec());
  }

  /// Tell the check that these pins are one wire inside their component.
  pub fn through(&mut self, a: Pin, b: Pin) {
    self.through.push((a, b));
  }

  /// Connect two numbers, bit by bit.
  pub fn bus(&mut self, from: &[Pin], to: &[Pin]) {
    assert_eq!(from.len(), to.len());
    for (&a, &b) in from.iter().zip(to) {
      self.wire(&[a, b]);
    }
  }

  /// Words, in gray, with their top left corner at (x, y): 3x5 pixel letters.
  pub fn label(&mut self, x: i32, y: i32, text: &str) {
    self.labels.push((x, y, 4 * text.len() as i32 - 1));
    for (i, c) in text.chars().enumerate() {
      let rows = glyph(c);
      for (j, row) in rows.iter().enumerate() {
        for b in (0..3).filter(|b| row >> (2 - b) & 1 == 1) {
          let at = self.img.get_pixel_mut((x + 4 * i as i32 + b) as u32, (y + j as i32) as u32);
          assert_eq!(*at, doc::EMPTY, "the label {text} covers something");
          *at = LABEL;
        }
      }
    }
  }

  /// Route all the wires, draw them, and check that they connect what they should.
  pub fn finish(self) -> RgbaImage {
    let mut order: Vec<usize> = (0..self.nets.len()).collect();
    let mut failed = HashMap::new();
    // When a net finds no way, it goes first the next time
    for _ in 0..200 {
      match self.route(&order) {
        Ok((routes, stubs)) => return self.draw(&routes, &stubs),
        Err(net) => {
          *failed.entry(net).or_insert(0) += 1;
          let i = order.iter().position(|&n| n == net).expect("a net");
          let n = order.remove(i);
          order.insert(0, n);
        }
      }
    }
    let worst: Vec<_> = failed.iter().map(|(&n, c)| (c, &self.nets[n])).collect();
    panic!("no way to route {worst:?}");
  }

  /// Every net's wires, or the first net that finds no way.
  #[allow(clippy::type_complexity)]
  fn route(&self, order: &[usize]) -> Result<(Routes, Vec<(usize, Xy)>), usize> {
    const ALL: usize = usize::MAX;
    let parts = &self.parts;
    let (w, h) = (self.img.width() as i32, self.img.height() as i32);
    // Pixels that only one net may use (those near its pins), or none
    let mut only: HashMap<Xy, usize> = HashMap::new();
    let mut claim = |at: Xy, net: usize| {
      only.entry(at).and_modify(|n| if *n != net { *n = ALL }).or_insert(net);
    };
    let inside = |(x, y): Xy| parts.iter().any(|p| x >= p.x && x < p.x + p.w && y >= p.y && y < p.y + p.h);
    let net_of: HashMap<Xy, usize> = self.nets.iter().enumerate().flat_map(|(n, pins)| pins.iter().map(move |p| (p.at, n))).collect();
    for p in parts {
      for y in p.y..p.y + p.h {
        for x in p.x..p.x + p.w {
          let edge = x == p.x || y == p.y || x == p.x + p.w - 1 || y == p.y + p.h - 1;
          if edge && doc::WireColor::of(doc::resel_of(*self.img.get_pixel(x as u32, y as u32))).is_some() {
            let net = net_of.get(&(x, y)).copied().unwrap_or(ALL);
            around((x, y)).filter(|&q| !inside(q)).for_each(|q| claim(q, net));
          }
        }
      }
    }
    // A short orange wire from each pin to the grid
    let mut stubs: Vec<(usize, Xy)> = vec![];
    let mut ends: Vec<Vec<Xy>> = vec![vec![]; self.nets.len()];
    let mut taken: HashMap<Xy, usize> = HashMap::new();
    for (n, pins) in self.nets.iter().enumerate() {
      for p in pins {
        let across = p.out.0 != 0;
        let mut found = None;
        'far: for far in 1..=8 {
          let end = (p.at.0 + far * p.out.0, p.at.1 + far * p.out.1);
          let (along, beside) = if across { (end.0, end.1) } else { (end.1, end.0) };
          if along % 2 != 0 {
            continue;
          }
          let mut cells: Vec<Xy> = (1..=far).map(|i| (p.at.0 + i * p.out.0, p.at.1 + i * p.out.1)).collect();
          for side in if beside % 2 == 0 { &[0][..] } else { &[1, -1][..] } {
            let last = if across { (end.0, end.1 + side) } else { (end.0 + side, end.1) };
            if *side != 0 {
              cells.push(last);
            }
            let ok = cells.iter().all(|&c| !inside(c) && only.get(&c).is_none_or(|&o| o == n) && *self.img.get_pixel(c.0 as u32, c.1 as u32) == doc::EMPTY && around(c).all(|q| taken.get(&q).is_none_or(|&o| o == n)));
            if ok {
              found = Some((cells, last));
              break 'far;
            }
            if *side != 0 {
              cells.pop();
            }
          }
        }
        let (cells, last) = found.unwrap_or_else(|| panic!("the pin at {:?} is walled in", p.at));
        for &c in &cells {
          taken.insert(c, n);
          stubs.push((n, c));
        }
        ends[n].push(last);
      }
    }
    for (&c, &n) in &taken {
      for q in around(c).filter(|&q| !inside(q)) {
        only.entry(q).and_modify(|o| if *o != n { *o = ALL }).or_insert(n);
      }
    }
    let end_points: HashSet<Xy> = ends.iter().flatten().copied().collect();
    let free = |at: Xy, net: usize| {
      at.0 > 1 && at.1 > 1 && at.0 < w - 2 && at.1 < h - 2 && !inside(at)
        && only.get(&at).is_none_or(|&o| o == net)
        && (end_points.contains(&at) || !taken.contains_key(&at))
        && !self.labels.iter().any(|&(x, y, w)| at.0 >= x - 1 && at.0 <= x + w && at.1 >= y - 1 && at.1 <= y + 5)
    };
    // Right along a part's frame a wire is hard to tell from it
    let hugs = |(x, y): Xy| parts.iter().any(|p| x >= p.x - 2 && x < p.x + p.w + 2 && y >= p.y - 2 && y < p.y + p.h + 2);

    let mut r = Routes::default();
    for (n, ends) in ends.iter().enumerate() {
      for &e in ends {
        for o in &mut r.owner {
          let old = o.insert(e, n);
          assert!(old.is_none_or(|m| m == n), "two nets' pins meet at {e:?}");
        }
      }
    }
    for (&n, &(x, from, to)) in &self.trunks {
      for y in (from..to).step_by(2) {
        r.edges.insert(((x, y), 1), n);
      }
      for y in (from..=to).step_by(2) {
        assert!(free((x, y), n), "the bus wire down column {x} meets something at row {y}");
        r.owner[1].insert((x, y), n);
      }
    }
    for &n in order {
      let mut tree: HashSet<Xy> = match self.trunks.get(&n) {
        Some(&(x, from, to)) => (from..=to).step_by(2).map(|y| (x, y)).collect(),
        None => HashSet::from([ends[n][0]]),
      };
      let mut left: Vec<Xy> = ends[n].clone();
      left.retain(|e| !tree.contains(e));
      while !left.is_empty() {
        let path = search(&tree, &left, &r, |at| free(at, n), hugs, n).ok_or(n)?;
        for pair in path.windows(2) {
          let (a, b) = (pair[0].min(pair[1]), pair[0].max(pair[1]));
          let axis = usize::from(a.0 == b.0);
          r.edges.insert((a, axis), n);
          for q in [a, b] {
            r.owner[axis].insert(q, n);
          }
        }
        // A wire may be joined where it crosses no other
        tree.extend(path.iter().copied());
        left.retain(|e| !tree.contains(e));
      }
    }
    Ok((r, stubs))
  }

  fn draw(self, r: &Routes, stubs: &[(usize, Xy)]) -> RgbaImage {
    let mut img = self.img;
    let mut put = |(x, y): Xy, c: &str| img.put_pixel(x as u32, y as u32, doc::px_of(reso::Resel::from(c)));
    let end: HashSet<Xy> = stubs.iter().map(|s| s.1).collect();
    // A point is orange if its net runs across there (or it is a pin's end)
    let at = |p: Xy, net: usize| -> &str {
      match (r.owner[0].get(&p), r.owner[1].get(&p)) {
        (Some(a), Some(b)) if a != b => "+",
        (Some(&a), _) if a == net => "o",
        _ if end.contains(&p) => "o",
        _ => "s",
      }
    };
    for (&(p, axis), &net) in &r.edges {
      let q = (p.0 + 2 * DIRS[axis].0, p.1 + 2 * DIRS[axis].1);
      let mid = (p.0 + DIRS[axis].0, p.1 + DIRS[axis].1);
      put(p, at(p, net));
      put(q, at(q, net));
      put(mid, if axis == 0 { "o" } else if at(p, net) == "o" || at(q, net) == "o" { "+" } else { "s" });
    }
    for &(_, c) in stubs {
      put(c, "o");
    }
    // Each net is one wire, and no two are the same
    let rc = crate::sim::compile(&img);
    let group = |p: &Pin| {
      let region = rc.rm.xy_to_region[p.at.0 as usize][p.at.1 as usize];
      rc.wg.wire_to_group[rc.rm.wire_regions.iter().position(|&x| x == region).expect("a pin is a wire")]
    };
    let mut seen: HashMap<usize, usize> = HashMap::new();
    for (n, pins) in self.nets.iter().enumerate() {
      for p in pins {
        assert_eq!(group(p), group(&pins[0]), "net {n} is cut between {:?} and {:?}", pins[0].at, p.at);
      }
      if let Some(m) = seen.insert(group(&pins[0]), n) {
        let joined = self.through.iter().any(|(a, b)| [(m, n), (n, m)].iter().any(|&(m, n)| self.nets[m].contains(a) && self.nets[n].contains(b)));
        assert!(joined, "nets {m} and {n} touch: {:?}, {:?}", self.nets[m][0].at, pins[0].at);
      }
    }
    img
  }
}

/// A pixel and its eight neighbors.
fn around((x, y): Xy) -> impl Iterator<Item = Xy> {
  (-1..=1).flat_map(move |j| (-1..=1).map(move |i| (x + i, y + j)))
}

/// The cheapest way from a net's wires so far to one of its other pins: short,
/// with few turns and few crossings.
fn search(tree: &HashSet<Xy>, goals: &[Xy], r: &Routes, free: impl Fn(Xy) -> bool, hugs: impl Fn(Xy) -> bool, net: usize) -> Option<Vec<Xy>> {
  let other = |axis: usize, p: Xy| r.owner[axis].get(&p).is_some_and(|&o| o != net);
  let mut best: HashMap<Going, (u32, Option<Going>)> = HashMap::new();
  let mut heap = BinaryHeap::new();
  let mut sources: Vec<Xy> = tree.iter().copied().filter(|&p| !other(0, p) && !other(1, p)).collect();
  sources.sort_unstable(); // the same board every time
  for p in sources {
    for d in 0..4 {
      best.insert((p, d), (0, None));
      heap.push(Reverse((0, p, d)));
    }
  }
  while let Some(Reverse((cost, p, d))) = heap.pop() {
    if best[&(p, d)].0 < cost {
      continue;
    }
    if goals.contains(&p) {
      let mut path = vec![p];
      let mut at = (p, d);
      while let Some(from) = best[&at].1 {
        path.push(from.0);
        at = from;
      }
      return Some(path);
    }
    let crossing = other(1 - d % 2, p);
    for (e, dir) in DIRS.iter().enumerate() {
      let start = cost == 0 && tree.contains(&p);
      if e == (d + 2) % 4 && !start || crossing && e != d {
        continue;
      }
      let axis = e % 2;
      let mid = (p.0 + dir.0, p.1 + dir.1);
      let q = (p.0 + 2 * dir.0, p.1 + 2 * dir.1);
      if !free(mid) || !free(q) || other(axis, q) || tree.contains(&q) {
        continue;
      }
      let cost = cost + 2 + if e != d && !start { 5 } else { 0 } + if other(1 - axis, q) { 3 } else { 0 } + if hugs(mid) { 3 } else { 0 };
      if best.get(&(q, e)).is_none_or(|b| cost < b.0) {
        best.insert((q, e), (cost, Some((p, d))));
        heap.push(Reverse((cost, q, e)));
      }
    }
  }
  None
}

/// A letter's five rows of three pixels.
fn glyph(c: char) -> [u8; 5] {
  let n: u16 = match c {
    'A' => 0o25755, 'B' => 0o65656, 'C' => 0o34443, 'D' => 0o65556, 'E' => 0o74647, 'F' => 0o74644, 'G' => 0o34553,
    'H' => 0o55755, 'I' => 0o72227, 'J' => 0o11152, 'K' => 0o55655, 'L' => 0o44447, 'M' => 0o57755, 'N' => 0o65555,
    'O' => 0o25552, 'P' => 0o65644, 'Q' => 0o25563, 'R' => 0o65655, 'S' => 0o34216, 'T' => 0o72222, 'U' => 0o55557,
    'V' => 0o55552, 'W' => 0o55775, 'X' => 0o55255, 'Y' => 0o55222, 'Z' => 0o71247,
    '0' => 0o75557, '1' => 0o26227, '2' => 0o71747, '3' => 0o71717, '4' => 0o55711, '5' => 0o74717, '6' => 0o74757,
    '7' => 0o71111, '8' => 0o75757, '9' => 0o75717,
    '+' => 0o02720, '-' => 0o00700, '/' => 0o11244, ' ' => 0,
    _ => panic!("no letter for {c:?}"),
  };
  std::array::from_fn(|i| (n >> (3 * (4 - i)) & 7) as u8)
}
