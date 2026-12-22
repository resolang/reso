//! layer.rs: A selection or a paste floating over the board.
//!
//! Moving or turning it draws the board under it again, then the layer on
//! top, so nothing it passes over is lost until it is set down.

use std::rc::Rc;

use image::RgbaImage;

use crate::doc::{self, Corners, Turn, WireColor, CLEAR};
use crate::sim;

/// Which kind of selection a layer is
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
  /// A rectangle (and any paste)
  Rect,
  /// A pixel selection (Edit > Invert selection)
  Pixels,
  /// A region, with the clicked pixel's index in `part`
  Region(usize),
}

#[derive(Clone)]
pub struct Layer {
  /// The board under it. A selection lifted off the board leaves `CLEAR` there.
  pub base: Rc<RgbaImage>,
  pub img: Rc<RgbaImage>,
  /// The pixels of `img` that belong to it, if not all
  part: Option<Rc<Vec<(usize, usize)>>>,
  pub kind: Kind,
  /// Its top left, on the board
  pub at: (i64, i64),
  /// `edit_gen` when last drawn: any other edit sets it down
  pub gen: u64,
  /// `img_gen` when last drawn: if it moved on, the circuit ran since
  pub img_gen: u64,
  /// Each move is an undo step. Not for a paste: undo takes back its
  /// placing, moves and all
  pub steps: bool,
  /// Placing it made an undo step (it changed the board)
  pub undoable: bool,
  /// Watches on the board, not on it: they stay when it moves
  pub under: Vec<(usize, usize)>,
}

impl Layer {
  /// `img` put on `base` at `at`; with `shape` (a copied region), its `CLEAR`
  /// pixels are not part of it.
  pub fn placed(base: RgbaImage, img: RgbaImage, at: (i64, i64), shape: bool) -> Self {
    let part = shape.then(|| Rc::new(img.enumerate_pixels().filter(|(.., px)| **px != CLEAR).map(|(x, y, _)| (x as usize, y as usize)).collect()));
    let at = doc::wrap_point(&base, at);
    Layer { base: Rc::new(base), img: Rc::new(img), part, kind: Kind::Rect, at, gen: 0, img_gen: 0, steps: false, undoable: false, under: Vec::new() }
  }

  /// Lift a rectangle off the board.
  pub fn lift_rect(board: &RgbaImage, (a, b): Corners) -> Self {
    let (x0, y0, ..) = doc::rect_bounds(a, b);
    let mut base = board.clone();
    doc::clear_rect(&mut base, a, b);
    Layer { steps: true, ..Self::placed(base, doc::copy_rect(board, a, b), (x0, y0), false) }
  }

  /// Lift a set of pixels off the board.
  pub fn lift_pixels(board: &RgbaImage, xys: &[(usize, usize)], kind: Kind) -> Self {
    let (at, part) = doc::pixel_box(board, xys);
    let mut base = board.clone();
    doc::clear_pixels(&mut base, xys);
    let img = doc::copy_pixels(board, xys);
    Layer { part: Some(Rc::new(part)), kind, steps: true, ..Self::placed(base, img, at, false) }
  }

  /// Only some of its box belongs to it
  pub fn is_shape(&self) -> bool {
    self.part.is_some()
  }

  fn size(&self) -> (i64, i64) {
    (self.img.width() as i64, self.img.height() as i64)
  }

  pub fn rect(&self) -> Corners {
    let (w, h) = self.size();
    (self.at, (self.at.0 + w - 1, self.at.1 + h - 1))
  }

  /// The board pixel under its pixel (u, v)
  fn board_point(&self, (u, v): (i64, i64)) -> (usize, usize) {
    let (x, y) = doc::wrap_point(&self.base, (self.at.0 + u, self.at.1 + v));
    (x as usize, y as usize)
  }

  /// Its own pixels (u, v)
  fn cells(&self) -> Box<dyn Iterator<Item = (usize, usize)> + '_> {
    match &self.part {
      Some(p) => Box::new(p.iter().copied()),
      None => Box::new((0..self.img.height() as usize).flat_map(|v| (0..self.img.width() as usize).map(move |u| (u, v)))),
    }
  }

  /// The board pixels it covers, in the order of the selection lifted
  pub fn xys(&self) -> Vec<(usize, usize)> {
    self.cells().map(|(u, v)| self.board_point((u as i64, v as i64))).collect()
  }

  /// Whether a pixel selection is still where the layer is
  pub fn is_at(&self, xys: &[(usize, usize)]) -> bool {
    let n = self.part.as_ref().map_or(0, |p| p.len());
    let first = self.cells().next().map(|(u, v)| self.board_point((u as i64, v as i64)));
    xys.len() == n && xys.first().copied() == first
  }

  /// Its pixel over a board pixel
  fn over(&self, (x, y): (usize, usize)) -> Option<(i64, i64)> {
    let (w, h) = self.size();
    let (u, v) = doc::wrap_point(&self.base, (x as i64 - self.at.0, y as i64 - self.at.1));
    let own = self.part.as_ref().is_none_or(|p| p.contains(&(u as usize, v as usize)));
    (u < w && v < h && own).then_some((u, v))
  }

  /// The board with the layer on it
  pub fn draw(&self) -> RgbaImage {
    let mut out = (*self.base).clone();
    for (u, v) in self.cells() {
      doc::put_wrapped(&mut out, self.at.0 + u as i64, self.at.1 + v as i64, *self.img.get_pixel(u as u32, v as u32));
    }
    out
  }

  /// Flip or turn it about its center. False, and unchanged, if it would no
  /// longer fit on the board.
  pub fn turn(&mut self, turn: Turn) -> bool {
    let (w, h) = self.size();
    let (tw, th) = turn.size(w, h);
    if (tw, th) != (w, h) && (tw > self.base.width() as i64 || th > self.base.height() as i64) {
      return false;
    }
    self.at = doc::wrap_point(&self.base, turn.origin(self.at, w, h));
    self.img = Rc::new(doc::turn_image(&self.img, turn));
    self.part = self.part.as_ref().map(|p| {
      let turned = |&(u, v): &(usize, usize)| turn.point((u as i64, v as i64), w, h);
      Rc::new(p.iter().map(turned).map(|(u, v)| (u as usize, v as usize)).collect())
    });
    true
  }

  /// Where the watches go now that the layer has moved from where `was` is
  /// (and turned): those on it go along, those under it stay.
  pub fn carry_watches(&mut self, was: &Layer, turn: Option<Turn>, watches: &[(usize, usize)]) -> Vec<(usize, usize)> {
    let (w, h) = was.size();
    let mut under = was.under.clone();
    let mut stay = Vec::new();
    let mut to = Vec::new();
    for &p in watches {
      let own = match under.iter().position(|&q| q == p) {
        Some(i) => {
          under.swap_remove(i);
          None
        }
        None => was.over(p),
      };
      to.push(match own {
        Some(uv) => self.board_point(turn.map_or(uv, |t| t.point(uv, w, h))),
        None => {
          stay.push(p);
          p
        }
      });
    }
    self.under = stay;
    to
  }

  /// Which watches are not on it
  pub fn find_under(&mut self, watches: &[(usize, usize)]) {
    self.under = watches.iter().copied().filter(|&p| self.over(p).is_none()).collect();
  }

  /// Take its pixels from the board, where they changed.
  pub fn read(&mut self, board: &RgbaImage) {
    if self.img.width() > board.width() || self.img.height() > board.height() {
      return; // it covers itself: no telling which pixel is whose
    }
    let mut img = (*self.img).clone();
    for (u, v) in self.cells() {
      let (x, y) = self.board_point((u as i64, v as i64));
      img.put_pixel(u as u32, v as u32, *board.get_pixel(x as u32, y as u32));
    }
    self.img = Rc::new(img);
  }

  /// The circuit ran since the layer was drawn: bring it and the board under
  /// it up to date, so moving it does not turn wires back. A wire under it
  /// takes the state of its uncovered part.
  pub fn sync(&mut self, now: &RgbaImage) {
    let w = self.base.width() as usize;
    let mut covered = vec![false; w * self.base.height() as usize];
    for (x, y) in self.xys() {
      covered[y * w + x] = true;
    }
    let mut rc = sim::compile(&self.base);
    for wires in &rc.wg.group_to_wires {
      let mut seen = None;
      for &wi in wires {
        let ri = rc.rm.wire_regions[wi];
        let color = WireColor::of(rc.rm.region_to_resel[ri]);
        for &(x, y) in &rc.rm.region_to_xys[ri] {
          let px = doc::resel_of(*now.get_pixel(x as u32, y as u32));
          if WireColor::of(px) == color && !covered[y * w + x] {
            seen = Some(seen == Some(true) || px.wire_state() == Some(true));
          }
        }
      }
      if let Some(on) = seen {
        for &wi in wires {
          rc.wire_state[wi] = on;
        }
      }
    }
    let mut base = (*self.base).clone();
    sim::write_state(&rc, &mut base);
    self.base = Rc::new(base);
    self.read(now);
  }
}

/// What is selected, and whether it floats: kept with an undo step that moved
/// it, so undo gives the selection back too, still floating.
#[derive(Clone, Default)]
pub struct Held {
  pub sel_rect: Option<Corners>,
  pub sel_mask: Option<Vec<(usize, usize)>>,
  pub region_anchor: Option<(usize, usize)>,
  pub moved_xys: Option<Vec<(usize, usize)>>,
  pub layer: Option<Layer>,
}

impl Held {
  /// Its size in memory, at most (layers share images with each other)
  pub fn bytes(&self) -> usize {
    let xys = |v: &Option<Vec<(usize, usize)>>| v.as_ref().map_or(0, |v| std::mem::size_of_val(v.as_slice()));
    let layer = self.layer.as_ref().map_or(0, |l| {
      l.base.as_raw().len() + l.img.as_raw().len() + l.part.as_ref().map_or(0, |p| std::mem::size_of_val(p.as_slice()))
    });
    xys(&self.sel_mask) + xys(&self.moved_xys) + layer
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::doc::ascii_of;
  use reso::Resel;

  fn board(rows: &[&str]) -> RgbaImage {
    RgbaImage::from_fn(rows[0].len() as u32, rows.len() as u32, |x, y| doc::px_of(Resel::from(&rows[y as usize][x as usize..x as usize + 1])))
  }

  /// `CLEAR` as a space
  fn ascii(img: &RgbaImage) -> Vec<String> {
    let c = |x, y| match *img.get_pixel(x, y) {
      CLEAR => " ",
      px => ascii_of(doc::resel_of(px)),
    };
    (0..img.height()).map(|y| (0..img.width()).map(|x| c(x, y)).collect()).collect()
  }

  #[test]
  fn a_lifted_rectangle_moves_and_wraps() {
    let img = board(&["O+..", "s&..", "...."]);
    let mut l = Layer::lift_rect(&img, ((0, 0), (1, 1)));
    assert_eq!(l.draw(), img, "lifting changes nothing");
    l.at = (3, 2);
    // It lands at (3, 2) and wraps onto columns 3, 0 and rows 2, 0
    assert_eq!(ascii(&l.draw()), ["& .s", "  ..", "+..O"]);
    assert_eq!(l.rect(), ((3, 2), (4, 3)));
    // One hanging off the board: columns 3 and 0
    let mut l = Layer::lift_rect(&img, ((-1, 0), (0, 0)));
    l.at.1 += 1;
    assert_eq!(ascii(&l.draw()), [" +. ", "O&..", "...."]);
  }

  #[test]
  fn turning_keeps_what_is_under_it() {
    // A 3x1 rectangle turns about its middle pixel, over the ^ and the =
    let img = board(&["..^..", ".+s&.", "..=.."]);
    let mut l = Layer::lift_rect(&img, ((1, 1), (3, 1)));
    assert!(l.turn(Turn::Cw));
    assert_eq!(ascii(&l.draw()), ["..+..", ". s .", "..&.."]);
    assert_eq!(l.rect(), ((2, 0), (2, 2)));
    for _ in 0..3 {
      assert!(l.turn(Turn::Cw));
    }
    assert_eq!((l.draw(), l.rect()), (img.clone(), ((1, 1), (3, 1))), "all the way round: as it was");
    assert!(l.turn(Turn::FlipH));
    assert_eq!(ascii(&l.draw())[1], ".&s+.");
    // Too tall once turned
    let mut l = Layer::lift_rect(&board(&["....", "...."]), ((0, 0), (3, 0)));
    assert!(!l.turn(Turn::Cw) && l.turn(Turn::FlipH));
  }

  #[test]
  fn a_set_of_pixels_moves_alone() {
    let img = board(&["&....", "+++..", "+...."]);
    let xys = [(0, 1), (1, 1), (2, 1), (0, 2)];
    let mut l = Layer::lift_pixels(&img, &xys, Kind::Region(0));
    assert!(l.is_at(&xys));
    assert!(l.turn(Turn::FlipH));
    assert_eq!(ascii(&l.draw()), ["&....", "+++..", " .+.."]);
    assert_eq!(l.xys(), [(2, 1), (1, 1), (0, 1), (2, 2)], "in the same order");
    // Up over the &, and wrapping
    l.at = doc::wrap_point(&img, (l.at.0, l.at.1 - 1));
    assert_eq!(ascii(&l.draw())[0], "+++..");
    l.at.1 += 1;
    assert_eq!(ascii(&l.draw())[0], "&....");
  }

  #[test]
  fn watches_under_a_layer_stay() {
    let img = board(&["s.O..."]);
    let mut watches = vec![(0, 0), (2, 0)];
    let mut l = Layer::lift_rect(&img, ((0, 0), (0, 0)));
    l.find_under(&watches);
    // Onto the other watched wire, and off it again
    for x in [2, 5] {
      let was = l.clone();
      l.at.0 = x;
      watches = l.carry_watches(&was, None, &watches);
      watches.sort();
    }
    assert_eq!(watches, [(2, 0), (5, 0)]);
  }
}
