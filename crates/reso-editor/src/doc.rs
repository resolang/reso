//! doc.rs: The document being edited: an RGBA image.
//!
//! The image is the source of truth. Pixels outside the Reso palette are
//! decoration: they compile to `Empty` but are kept exactly, like comments in
//! source code. Every operation here is a pure pixel operation; the editor
//! records undo snapshots around them.

use image::{Rgba, RgbaImage};
use reso::Resel;

pub type Px = Rgba<u8>;

/// The color of the Empty resel (black).
pub const EMPTY: Px = Rgba([0, 0, 0, 255]);

/// What moves, cuts and deletes leave behind: transparent, so the canvas
/// shows through. Like any off-palette color it compiles to Empty.
pub const CLEAR: Px = Rgba([0, 0, 0, 0]);

/// Hard limit on board size, to keep wasm memory and compile times sane.
pub const MAX_SIDE: u32 = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WireColor {
  Orange,
  Sapphire,
  Lime,
}

impl WireColor {
  pub const ALL: [WireColor; 3] = [WireColor::Orange, WireColor::Sapphire, WireColor::Lime];

  /// The color's name, in the interface language
  pub fn name(self) -> String {
    crate::i18n::tr(match self {
      WireColor::Orange => "color-orange",
      WireColor::Sapphire => "color-sapphire",
      WireColor::Lime => "color-lime",
    })
  }

  pub fn of(resel: Resel) -> Option<WireColor> {
    match resel {
      Resel::WireOrangeOff | Resel::WireOrangeOn => Some(WireColor::Orange),
      Resel::WireSapphireOff | Resel::WireSapphireOn => Some(WireColor::Sapphire),
      Resel::WireLimeOff | Resel::WireLimeOn => Some(WireColor::Lime),
      _ => None,
    }
  }

  pub fn resel(self, on: bool) -> Resel {
    match (self, on) {
      (WireColor::Orange, false) => Resel::WireOrangeOff,
      (WireColor::Orange, true) => Resel::WireOrangeOn,
      (WireColor::Sapphire, false) => Resel::WireSapphireOff,
      (WireColor::Sapphire, true) => Resel::WireSapphireOn,
      (WireColor::Lime, false) => Resel::WireLimeOff,
      (WireColor::Lime, true) => Resel::WireLimeOn,
    }
  }
}

pub fn resel_of(px: Px) -> Resel {
  Resel::from(px)
}

pub fn px_of(resel: Resel) -> Px {
  Rgba::<u8>::from(resel)
}

/// The character for a class in Reso's ASCII boards (`reselboard::ascii_to_reselboard`):
/// o O s S l L for the wires off and on, & ^ + = for the nodes, . for Empty.
pub fn ascii_of(resel: Resel) -> &'static str {
  match resel {
    Resel::WireOrangeOff => "o",
    Resel::WireOrangeOn => "O",
    Resel::WireSapphireOff => "s",
    Resel::WireSapphireOn => "S",
    Resel::WireLimeOff => "l",
    Resel::WireLimeOn => "L",
    Resel::AND => "&",
    Resel::XOR => "^",
    Resel::Input => "+",
    Resel::Output => "=",
    Resel::Empty => ".",
  }
}

/// A new board filled with Empty.
pub fn blank(width: u32, height: u32) -> RgbaImage {
  RgbaImage::from_pixel(width.clamp(1, MAX_SIDE), height.clamp(1, MAX_SIDE), EMPTY)
}

/// Set a pixel, ignoring coordinates outside the image. Returns whether it changed.
pub fn put(img: &mut RgbaImage, x: i64, y: i64, px: Px) -> bool {
  if x < 0 || y < 0 || x >= img.width() as i64 || y >= img.height() as i64 {
    return false;
  }
  let p = img.get_pixel_mut(x as u32, y as u32);
  if *p == px {
    return false;
  }
  *p = px;
  true
}

/// Set a pixel, wrapping coordinates around the torus.
pub fn put_wrapped(img: &mut RgbaImage, x: i64, y: i64, px: Px) -> bool {
  let (x, y) = wrap_point(img, (x, y));
  put(img, x, y, px)
}

/// A point moved onto the board, wrapping around the torus.
pub fn wrap_point(img: &RgbaImage, (x, y): (i64, i64)) -> (i64, i64) {
  (x.rem_euclid(img.width() as i64), y.rem_euclid(img.height() as i64))
}

/// Set a pixel, wrapping (if `wrap`) or ignoring it outside the image.
fn plot(img: &mut RgbaImage, x: i64, y: i64, px: Px, wrap: bool) -> bool {
  if wrap { put_wrapped(img, x, y, px) } else { put(img, x, y, px) }
}

/// Points on the line from a to b, inclusive (Bresenham).
pub fn line_points(a: (i64, i64), b: (i64, i64)) -> Vec<(i64, i64)> {
  let (mut x0, mut y0) = a;
  let (x1, y1) = b;
  let dx = (x1 - x0).abs();
  let dy = -(y1 - y0).abs();
  let sx = if x0 < x1 { 1 } else { -1 };
  let sy = if y0 < y1 { 1 } else { -1 };
  let mut err = dx + dy;
  let mut out = Vec::with_capacity((dx.max(-dy) + 1) as usize);
  loop {
    out.push((x0, y0));
    if x0 == x1 && y0 == y1 {
      break;
    }
    let e2 = 2 * err;
    if e2 >= dy {
      err += dy;
      x0 += sx;
    }
    if e2 <= dx {
      err += dx;
      y0 += sy;
    }
  }
  out
}

/// The largest brush (Pencil and Line), in pixels per side, as typed in.
pub const MAX_BRUSH: u32 = 60;
/// The largest brush on the slider
pub const SLIDER_BRUSH: u32 = 24;

/// A Pencil and Line brush: its size (pixels per side) and shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Brush {
  pub size: u32,
  /// Round (a filled circle), else square
  pub round: bool,
}

impl Brush {
  pub fn square(size: u32) -> Self {
    Brush { size, round: false }
  }

  pub fn round(size: u32) -> Self {
    Brush { size, round: true }
  }

  /// The pixels it covers at (0, 0): see `brush_square` for where its box sits.
  pub fn footprint(self) -> Vec<(i64, i64)> {
    let ((x0, y0), n) = brush_square((0, 0), self.size);
    let (a, b) = ((x0, y0), (x0 + n - 1, y0 + n - 1));
    if self.round {
      ellipse_points(a, b, true)
    } else {
      (y0..=b.1).flat_map(|y| (x0..=b.0).map(move |x| (x, y))).collect()
    }
  }
}

/// The outline of a set of pixels: each pixel side with no pixel of the set
/// beyond it, as a segment between two pixel corners (corner (x, y) is the
/// top left of pixel (x, y)).
pub fn outline_edges(points: &[(i64, i64)]) -> Vec<[(i64, i64); 2]> {
  let set: std::collections::HashSet<(i64, i64)> = points.iter().copied().collect();
  let mut edges = Vec::new();
  for &(x, y) in points {
    if !set.contains(&(x, y - 1)) {
      edges.push([(x, y), (x + 1, y)]);
    }
    if !set.contains(&(x, y + 1)) {
      edges.push([(x, y + 1), (x + 1, y + 1)]);
    }
    if !set.contains(&(x - 1, y)) {
      edges.push([(x, y), (x, y + 1)]);
    }
    if !set.contains(&(x + 1, y)) {
      edges.push([(x + 1, y), (x + 1, y + 1)]);
    }
  }
  edges
}

/// The top-left corner and side of the box a brush of `size` covers at `p`. The box is
/// centered on `p` for odd sizes; for even sizes `p` is the pixel up and left of its center.
/// `size` is clamped to 1..=MAX_BRUSH.
pub fn brush_square((x, y): (i64, i64), size: u32) -> ((i64, i64), i64) {
  let n = size.clamp(1, MAX_BRUSH) as i64;
  let o = (n - 1) / 2;
  ((x - o, y - o), n)
}

/// Points covered by a brush dragged along the line from a to b, inclusive: row by row, no repeats.
pub fn brush_line_points(a: (i64, i64), b: (i64, i64), brush: Brush) -> Vec<(i64, i64)> {
  let foot = brush.footprint();
  let line = line_points(a, b);
  // Stamp the footprint into a mask over the bounding box (big brushes overlap a lot)
  let ((ox, oy), n) = brush_square((0, 0), brush.size);
  let (x0, y0, x1, y1) = rect_bounds(a, b);
  let (bx, by) = (x0 + ox, y0 + oy);
  let (w, h) = ((x1 - x0 + n) as usize, (y1 - y0 + n) as usize);
  let mut mask = vec![false; w * h];
  for (px, py) in line {
    for &(fx, fy) in &foot {
      mask[(py + fy - by) as usize * w + (px + fx - bx) as usize] = true;
    }
  }
  let mut out = Vec::new();
  for y in 0..h {
    for x in 0..w {
      if mask[y * w + x] {
        out.push((bx + x as i64, by + y as i64));
      }
    }
  }
  out
}

/// Draw a line with a brush (size 1 = one pixel wide); with `wrap`, parts off the
/// board wrap around the torus.
pub fn draw_line(img: &mut RgbaImage, a: (i64, i64), b: (i64, i64), px: Px, brush: Brush, wrap: bool) -> bool {
  let mut changed = false;
  for (x, y) in brush_line_points(a, b, brush) {
    changed |= plot(img, x, y, px, wrap);
  }
  changed
}

/// Normalize two corners into (min_x, min_y, max_x, max_y), inclusive.
pub fn rect_bounds(a: (i64, i64), b: (i64, i64)) -> (i64, i64, i64, i64) {
  (a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1))
}

/// Draw a rectangle; with `wrap`, parts off the board wrap around the torus
/// (and it is at most the board's size).
pub fn draw_rect(img: &mut RgbaImage, a: (i64, i64), b: (i64, i64), px: Px, filled: bool, wrap: bool) -> bool {
  let (x0, y0, mut x1, mut y1) = rect_bounds(a, b);
  if wrap {
    x1 = x1.min(x0 + img.width() as i64 - 1);
    y1 = y1.min(y0 + img.height() as i64 - 1);
  }
  let mut changed = false;
  for y in y0..=y1 {
    for x in x0..=x1 {
      if filled || x == x0 || x == x1 || y == y0 || y == y1 {
        changed |= plot(img, x, y, px, wrap);
      }
    }
  }
  changed
}

/// The corners of a shape dragged from `start` to `end`. `square` makes it
/// as wide as it is tall (the longer side wins); `centered` puts `start` at
/// its center instead of a corner.
pub fn shape_corners(start: (i64, i64), end: (i64, i64), square: bool, centered: bool) -> ((i64, i64), (i64, i64)) {
  let (mut dx, mut dy) = (end.0 - start.0, end.1 - start.1);
  if square {
    // Centered, the size is 2 * d + 1 either way; from a corner, |d| + 1
    let d = dx.abs().max(dy.abs());
    dx = if dx < 0 { -d } else { d };
    dy = if dy < 0 { -d } else { d };
  }
  if centered {
    ((start.0 - dx, start.1 - dy), (start.0 + dx, start.1 + dy))
  } else {
    (start, (start.0 + dx, start.1 + dy))
  }
}

/// The pixels of the ellipse that fits the box with corners a and b (inclusive):
/// all of it, or (not `filled`) its outline, which is one pixel thick and 8-connected.
pub fn ellipse_points(a: (i64, i64), b: (i64, i64), filled: bool) -> Vec<(i64, i64)> {
  let (x0, y0, x1, y1) = rect_bounds(a, b);
  let (w, h) = ((x1 - x0 + 1) as f64, (y1 - y0 + 1) as f64);
  let (cx, cy) = (x0 as f64 + (w - 1.0) / 2.0, y0 as f64 + (h - 1.0) / 2.0);
  // A little inside the box, so small circles come out round (a 3x3 one is a plus)
  let (rx, ry) = (w / 2.0 - 0.25, h / 2.0 - 0.25);
  // One or two pixels thin, it is the whole box (a bar)
  let bar = w <= 2.0 || h <= 2.0;
  let inside = |x: i64, y: i64| {
    let (u, v) = ((x as f64 - cx) / rx, (y as f64 - cy) / ry);
    (x0..=x1).contains(&x) && (y0..=y1).contains(&y) && (bar || u * u + v * v <= 1.0)
  };
  let mut pts = Vec::new();
  for y in y0..=y1 {
    for x in x0..=x1 {
      if inside(x, y) && (filled || [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| !inside(x + dx, y + dy))) {
        pts.push((x, y));
      }
    }
  }
  pts
}

/// Draw an ellipse that fits the box with corners a and b; with `wrap`, parts
/// off the board wrap around the torus (and it is at most the board's size).
pub fn draw_ellipse(img: &mut RgbaImage, a: (i64, i64), b: (i64, i64), px: Px, filled: bool, wrap: bool) -> bool {
  let (x0, y0, mut x1, mut y1) = rect_bounds(a, b);
  if wrap {
    x1 = x1.min(x0 + img.width() as i64 - 1);
    y1 = y1.min(y0 + img.height() as i64 - 1);
  }
  let mut changed = false;
  for (x, y) in ellipse_points((x0, y0), (x1, y1), filled) {
    changed |= plot(img, x, y, px, wrap);
  }
  changed
}

/// Flood fill the 4-connected area of exactly-matching color at (x, y).
/// It spreads across the edges, like everything on the torus; (x, y) itself
/// must be on the board.
pub fn flood_fill(img: &mut RgbaImage, x: i64, y: i64, px: Px) -> bool {
  let (w, h) = (img.width() as i64, img.height() as i64);
  if x < 0 || y < 0 || x >= w || y >= h {
    return false;
  }
  let target = *img.get_pixel(x as u32, y as u32);
  if target == px {
    return false;
  }
  let mut stack = vec![(x, y)];
  while let Some((x, y)) = stack.pop() {
    let (x, y) = (x.rem_euclid(w), y.rem_euclid(h));
    if *img.get_pixel(x as u32, y as u32) != target {
      continue;
    }
    img.put_pixel(x as u32, y as u32, px);
    stack.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
  }
  true
}

/// Shift the image by (dx, dy), wrapping around the torus.
pub fn shift(img: &RgbaImage, dx: i64, dy: i64) -> RgbaImage {
  let (w, h) = (img.width() as i64, img.height() as i64);
  RgbaImage::from_fn(img.width(), img.height(), |x, y| {
    let sx = (x as i64 - dx).rem_euclid(w);
    let sy = (y as i64 - dy).rem_euclid(h);
    *img.get_pixel(sx as u32, sy as u32)
  })
}

/// Resize the canvas (not the pixels), anchored at the top-left. New area is Empty.
pub fn resize(img: &RgbaImage, width: u32, height: u32) -> RgbaImage {
  let mut out = blank(width, height);
  image::imageops::replace(&mut out, img, 0, 0);
  out
}

/// Repeat the image `nx` times across and `ny` times down (capped at MAX_SIDE).
pub fn tile(img: &RgbaImage, nx: u32, ny: u32) -> RgbaImage {
  let (w, h) = img.dimensions();
  let (tw, th) = ((w * nx.max(1)).min(MAX_SIDE.max(w)), (h * ny.max(1)).min(MAX_SIDE.max(h)));
  RgbaImage::from_fn(tw, th, |x, y| *img.get_pixel(x % w, y % h))
}

/// A selection rectangle as (x0, y0, width, height): at most the board's
/// size, and possibly hanging off the board (it wraps around the torus).
fn span(img: &RgbaImage, a: (i64, i64), b: (i64, i64)) -> (i64, i64, u32, u32) {
  let (x0, y0, x1, y1) = rect_bounds(a, b);
  let w = (x1 - x0 + 1).min(img.width() as i64) as u32;
  let h = (y1 - y0 + 1).min(img.height() as i64) as u32;
  (x0, y0, w, h)
}

/// Copy the inclusive rectangle out of the image, wrapping around the torus.
pub fn copy_rect(img: &RgbaImage, a: (i64, i64), b: (i64, i64)) -> RgbaImage {
  let (x0, y0, w, h) = span(img, a, b);
  RgbaImage::from_fn(w, h, |x, y| {
    let (sx, sy) = wrap_point(img, (x0 + x as i64, y0 + y as i64));
    *img.get_pixel(sx as u32, sy as u32)
  })
}

/// Clear the inclusive rectangle (to `CLEAR`), wrapping around the torus.
pub fn clear_rect(img: &mut RgbaImage, a: (i64, i64), b: (i64, i64)) -> bool {
  draw_rect(img, a, b, CLEAR, true, true)
}

/// Clear a set of pixels (to `CLEAR`).
pub fn clear_pixels(img: &mut RgbaImage, xys: &[(usize, usize)]) -> bool {
  xys.iter().fold(false, |changed, &(x, y)| put(img, x as i64, y as i64, CLEAR) | changed)
}

/// Whether (x, y) is inside the selection rectangle, counting its wrapped copies.
pub fn in_rect(img: &RgbaImage, a: (i64, i64), b: (i64, i64), (x, y): (i64, i64)) -> bool {
  let (x0, y0, w, h) = span(img, a, b);
  let (bw, bh) = (img.width() as i64, img.height() as i64);
  (x - x0).rem_euclid(bw) < w as i64 && (y - y0).rem_euclid(bh) < h as i64
}

/// The rectangle clipped to the image, or None if it's entirely outside.
pub fn clip_rect(img: &RgbaImage, a: (i64, i64), b: (i64, i64)) -> Option<((i64, i64), (i64, i64))> {
  let (x0, y0, x1, y1) = clip(img, a, b)?;
  Some(((x0 as i64, y0 as i64), (x1 as i64, y1 as i64)))
}

/// Paste `src` with its top-left corner at (x, y). Pixels outside the image are dropped.
pub fn paste(img: &mut RgbaImage, src: &RgbaImage, x: i64, y: i64) -> bool {
  let mut changed = false;
  for (sx, sy, px) in src.enumerate_pixels() {
    changed |= put(img, x + sx as i64, y + sy as i64, *px);
  }
  changed
}

/// Paste `src` with its top-left corner at (x, y), wrapping around the torus.
pub fn paste_wrapped(img: &mut RgbaImage, src: &RgbaImage, x: i64, y: i64) -> bool {
  let (w, h) = (img.width() as i64, img.height() as i64);
  let mut changed = false;
  for (sx, sy, px) in src.enumerate_pixels() {
    changed |= put(img, (x + sx as i64).rem_euclid(w), (y + sy as i64).rem_euclid(h), *px);
  }
  changed
}

/// Paste as `paste_wrapped` does; with `shape`, the `CLEAR` pixels of `src` are
/// not part of it, and leave the board as it is there.
pub fn paste_shape(img: &mut RgbaImage, src: &RgbaImage, x: i64, y: i64, shape: bool) -> bool {
  let mut changed = false;
  for (sx, sy, px) in src.enumerate_pixels() {
    if !(shape && *px == CLEAR) {
      changed |= put_wrapped(img, x + sx as i64, y + sy as i64, *px);
    }
  }
  changed
}

/// Copy a set of pixels (e.g. a selected region) in the smallest box around
/// them on the torus, so one that runs over an edge stays in one piece. The
/// rest of the box is `CLEAR`.
pub fn copy_pixels(img: &RgbaImage, xys: &[(usize, usize)]) -> RgbaImage {
  let (w, h) = (img.width() as usize, img.height() as usize);
  let (x0, cw) = torus_span(xys.iter().map(|p| p.0), w);
  let (y0, ch) = torus_span(xys.iter().map(|p| p.1), h);
  let mut out = RgbaImage::from_pixel(cw as u32, ch as u32, CLEAR);
  for &(x, y) in xys {
    out.put_pixel(((x + w - x0) % w) as u32, ((y + h - y0) % h) as u32, *img.get_pixel(x as u32, y as u32));
  }
  out
}

/// The shortest stretch of a circle of `n` that holds all of `at`: (start, length)
fn torus_span(at: impl Iterator<Item = usize>, n: usize) -> (usize, usize) {
  let mut at: Vec<usize> = at.collect();
  at.sort_unstable();
  at.dedup();
  let (Some(&first), Some(&last)) = (at.first(), at.last()) else { return (0, 1) };
  // All but the widest gap; the gap over the edge first, to stay on the board if it can
  let (mut start, mut gap) = (first, first + n - last);
  for pair in at.windows(2) {
    if pair[1] - pair[0] > gap {
      (start, gap) = (pair[1], pair[1] - pair[0]);
    }
  }
  (start, n - gap + 1)
}

/// Move the pixels in `rect` (or the whole board, if None) by (dx, dy),
/// wrapping around the torus. The area left behind is cleared to `CLEAR`.
pub fn move_area(img: &RgbaImage, rect: Option<((i64, i64), (i64, i64))>, dx: i64, dy: i64) -> RgbaImage {
  let Some((a, b)) = rect else { return shift(img, dx, dy) };
  let (x0, y0, _, _) = span(img, a, b);
  let lifted = copy_rect(img, a, b);
  let mut out = img.clone();
  clear_rect(&mut out, a, b);
  paste_wrapped(&mut out, &lifted, x0 + dx, y0 + dy);
  out
}

/// Where a rectangle ends up after `move_area`, with its top-left corner
/// wrapped back onto the board.
pub fn moved_rect(img: &RgbaImage, a: (i64, i64), b: (i64, i64), dx: i64, dy: i64) -> ((i64, i64), (i64, i64)) {
  let (x0, y0, w, h) = span(img, a, b);
  let (nx, ny) = wrap_point(img, (x0 + dx, y0 + dy));
  ((nx, ny), (nx + w as i64 - 1, ny + h as i64 - 1))
}

/// A rectangle by two opposite corners (inclusive)
pub type Corners = ((i64, i64), (i64, i64));

/// A flip or a quarter turn (Flip and Rotate tools, Board menu)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
  /// Left to right
  FlipH,
  /// Top to bottom
  FlipV,
  /// A quarter turn clockwise
  Cw,
  /// A quarter turn counterclockwise
  Ccw,
}

impl Turn {
  /// The size of a w×h box once turned
  pub fn size(self, w: i64, h: i64) -> (i64, i64) {
    match self {
      Turn::FlipH | Turn::FlipV => (w, h),
      Turn::Cw | Turn::Ccw => (h, w),
    }
  }

  /// Where pixel (u, v) of a w×h box goes, in the turned box
  pub fn point(self, (u, v): (i64, i64), w: i64, h: i64) -> (i64, i64) {
    match self {
      Turn::FlipH => (w - 1 - u, v),
      Turn::FlipV => (u, h - 1 - v),
      Turn::Cw => (h - 1 - v, u),
      Turn::Ccw => (v, w - 1 - u),
    }
  }

  /// Where the turned box's top-left corner goes, from the box's, keeping
  /// its center (rounding toward the box's, so turning back returns it)
  fn origin(self, (x0, y0): (i64, i64), w: i64, h: i64) -> (i64, i64) {
    let (tw, th) = self.size(w, h);
    (x0 + (w - tw) / 2, y0 + (h - th) / 2)
  }
}

/// Flip or turn a whole image (turning swaps its width and height).
pub fn turn_image(img: &RgbaImage, turn: Turn) -> RgbaImage {
  match turn {
    Turn::FlipH => image::imageops::flip_horizontal(img),
    Turn::FlipV => image::imageops::flip_vertical(img),
    Turn::Cw => image::imageops::rotate90(img),
    Turn::Ccw => image::imageops::rotate270(img),
  }
}

/// Flip or turn the pixels in a rectangle about its center, wrapping around
/// the torus; the area left uncovered is cleared to `CLEAR`. Returns the new
/// image and rectangle, or None if the turned rectangle is bigger than the board.
pub fn turn_rect(img: &RgbaImage, a: (i64, i64), b: (i64, i64), turn: Turn) -> Option<(RgbaImage, Corners)> {
  let (x0, y0, w, h) = span(img, a, b);
  let (w, h) = (w as i64, h as i64);
  let (tw, th) = turn.size(w, h);
  if tw > img.width() as i64 || th > img.height() as i64 {
    return None;
  }
  let turned = turn_image(&copy_rect(img, a, b), turn);
  let (nx, ny) = turn.origin((x0, y0), w, h);
  let mut out = img.clone();
  clear_rect(&mut out, a, b);
  paste_wrapped(&mut out, &turned, nx, ny);
  let (nx, ny) = wrap_point(img, (nx, ny));
  Some((out, ((nx, ny), (nx + tw - 1, ny + th - 1))))
}

/// Flip or turn a set of pixels (e.g. a selected region) about the center of
/// the box around them, wrapping around the torus. The pixels left behind are
/// cleared to `CLEAR`. Returns the new image and where each pixel went.
pub fn turn_pixels(img: &RgbaImage, xys: &[(usize, usize)], turn: Turn) -> (RgbaImage, Vec<(usize, usize)>) {
  if xys.is_empty() {
    return (img.clone(), Vec::new());
  }
  let x0 = xys.iter().map(|p| p.0).min().unwrap() as i64;
  let y0 = xys.iter().map(|p| p.1).min().unwrap() as i64;
  let w = xys.iter().map(|p| p.0).max().unwrap() as i64 - x0 + 1;
  let h = xys.iter().map(|p| p.1).max().unwrap() as i64 - y0 + 1;
  let (nx, ny) = turn.origin((x0, y0), w, h);
  let moved: Vec<(usize, usize)> = xys
    .iter()
    .map(|&(x, y)| {
      let (u, v) = turn.point((x as i64 - x0, y as i64 - y0), w, h);
      let (x, y) = wrap_point(img, (nx + u, ny + v));
      (x as usize, y as usize)
    })
    .collect();
  let mut out = img.clone();
  for &(x, y) in xys {
    put(&mut out, x as i64, y as i64, CLEAR);
  }
  for (&(x, y), &(mx, my)) in xys.iter().zip(&moved) {
    put(&mut out, mx as i64, my as i64, *img.get_pixel(x as u32, y as u32));
  }
  (out, moved)
}

/// Move a set of pixels (e.g. a selected region) by (dx, dy), wrapping
/// around the torus. The pixels left behind are cleared to `CLEAR`.
pub fn move_pixels(img: &RgbaImage, xys: &[(usize, usize)], dx: i64, dy: i64) -> RgbaImage {
  let mut out = img.clone();
  for &(x, y) in xys {
    put(&mut out, x as i64, y as i64, CLEAR);
  }
  for (&(x, y), &(nx, ny)) in xys.iter().zip(&moved_pixels(img, xys, dx, dy)) {
    put(&mut out, nx as i64, ny as i64, *img.get_pixel(x as u32, y as u32));
  }
  out
}

/// Where `move_pixels` puts each pixel.
pub fn moved_pixels(img: &RgbaImage, xys: &[(usize, usize)], dx: i64, dy: i64) -> Vec<(usize, usize)> {
  xys
    .iter()
    .map(|&(x, y)| {
      let (nx, ny) = wrap_point(img, (x as i64 + dx, y as i64 + dy));
      (nx as usize, ny as usize)
    })
    .collect()
}

fn clip(img: &RgbaImage, a: (i64, i64), b: (i64, i64)) -> Option<(u32, u32, u32, u32)> {
  let (x0, y0, x1, y1) = rect_bounds(a, b);
  let (w, h) = (img.width() as i64, img.height() as i64);
  let (x0, y0, x1, y1) = (x0.max(0), y0.max(0), x1.min(w - 1), y1.min(h - 1));
  if x0 > x1 || y0 > y1 {
    return None;
  }
  Some((x0 as u32, y0 as u32, x1 as u32, y1 as u32))
}

/// Recolor wire pixels to `color`, keeping each pixel's on/off state.
/// Non-wire pixels in `xys` are left alone.
pub fn recolor_wires(img: &mut RgbaImage, xys: &[(usize, usize)], color: WireColor) -> bool {
  let mut changed = false;
  for &(x, y) in xys {
    let resel = resel_of(*img.get_pixel(x as u32, y as u32));
    if let Some(on) = resel.wire_state() {
      changed |= put(img, x as i64, y as i64, px_of(color.resel(on)));
    }
  }
  changed
}

/// Swap two wire colors over the whole board (`a` becomes `b` and `b`
/// becomes `a`), keeping each pixel on or off. Other pixels are untouched.
pub fn swap_wire_colors(img: &mut RgbaImage, a: WireColor, b: WireColor) -> bool {
  let mut changed = false;
  for px in img.pixels_mut() {
    let resel = resel_of(*px);
    let (Some(color), Some(on)) = (WireColor::of(resel), resel.wire_state()) else { continue };
    let to = if color == a { b } else if color == b { a } else { continue };
    let next = px_of(to.resel(on));
    changed |= *px != next;
    *px = next;
  }
  changed
}

/// A smaller copy of `img`, at most `max` pixels across, by sampling (a pixel
/// stays a crisp pixel); boards already that small are returned as they are.
pub fn thumbnail(img: &RgbaImage, max: u32) -> RgbaImage {
  let (w, h) = img.dimensions();
  if w <= max && h <= max {
    return img.clone();
  }
  let scale = max as f64 / w.max(h) as f64;
  let (tw, th) = (((w as f64 * scale).round() as u32).max(1), ((h as f64 * scale).round() as u32).max(1));
  RgbaImage::from_fn(tw, th, |x, y| *img.get_pixel((x as u64 * w as u64 / tw as u64) as u32, (y as u64 * h as u64 / th as u64) as u32))
}

/// `img` centered in a square of see-through pixels
pub fn square(img: &RgbaImage) -> RgbaImage {
  let (w, h) = img.dimensions();
  let n = w.max(h);
  let mut out = RgbaImage::new(n, n);
  image::imageops::replace(&mut out, img, ((n - w) / 2) as i64, ((n - h) / 2) as i64);
  out
}

/// Fill a region's pixels with `px` (Fill in Region mode). A wire color on
/// wire pixels changes only their color: each keeps its own on or off state,
/// so the circuit's state survives. Anything else is painted exactly.
pub fn recolor_region(img: &mut RgbaImage, xys: &[(usize, usize)], px: Px) -> bool {
  let to = resel_of(px);
  let wire_color = WireColor::of(to).filter(|_| px_of(to) == px);
  let mut changed = false;
  for &(x, y) in xys {
    let here = resel_of(*img.get_pixel(x as u32, y as u32));
    let new = match (wire_color, here.wire_state()) {
      (Some(color), Some(on)) => px_of(color.resel(on)),
      _ => px,
    };
    changed |= put(img, x as i64, y as i64, new);
  }
  changed
}

pub fn encode_png(img: &RgbaImage) -> Result<Vec<u8>, String> {
  let mut bytes = Vec::new();
  image::DynamicImage::ImageRgba8(img.clone())
    .write_to(&mut std::io::Cursor::new(&mut bytes), image::ImageFormat::Png)
    .map_err(|e| e.to_string())?;
  Ok(bytes)
}

pub fn decode_png(bytes: &[u8]) -> Result<RgbaImage, String> {
  let img = image::load_from_memory(bytes).map_err(|e| e.to_string())?.to_rgba8();
  if img.width() == 0 || img.height() == 0 {
    return Err(crate::i18n::tr("err-image-empty"));
  }
  if img.width() > MAX_SIDE || img.height() > MAX_SIDE {
    return Err(crate::tr!("err-image-too-big", max = MAX_SIDE));
  }
  Ok(img)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn copied_pixels_keep_their_shape_over_the_edge() {
    let on = px_of(Resel::WireOrangeOn);
    let mut img = blank(8, 6);
    // Over the right edge: columns 7, 0 and 1
    let xys = [(7, 2), (0, 2), (1, 3)];
    for (x, y) in xys {
      img.put_pixel(x as u32, y as u32, on);
    }
    let c = copy_pixels(&img, &xys);
    assert_eq!(c.dimensions(), (3, 2));
    let row = |y| (0..3).map(|x| *c.get_pixel(x, y)).collect::<Vec<_>>();
    assert_eq!((row(0), row(1)), (vec![on, on, CLEAR], vec![CLEAR, CLEAR, on]));
    // Pasted as a shape, the rest of its box leaves the board alone
    let deco = Rgba([9, 9, 9, 255]);
    let mut to = RgbaImage::from_pixel(8, 6, deco);
    assert!(paste_shape(&mut to, &c, 7, 2, true));
    assert_eq!((*to.get_pixel(7, 2), *to.get_pixel(1, 2), *to.get_pixel(1, 3)), (on, deco, on));
    assert_eq!(copy_pixels(&img, &[(4, 4)]).dimensions(), (1, 1));
    let all: Vec<_> = (0..8).map(|x| (x, 0)).collect();
    assert_eq!(copy_pixels(&img, &all).dimensions(), (8, 1));
  }

  #[test]
  fn thumbnails_sample_big_boards() {
    let small = RgbaImage::new(10, 4);
    assert_eq!(thumbnail(&small, 96).dimensions(), (10, 4));
    let mut big = RgbaImage::new(400, 100);
    big.put_pixel(399, 99, image::Rgba([1, 2, 3, 255]));
    let t = thumbnail(&big, 96);
    assert_eq!(t.dimensions(), (96, 24));
    assert_eq!(*t.get_pixel(95, 23), image::Rgba([0, 0, 0, 0]), "sampled, not averaged");
    let sq = square(&t);
    assert_eq!(sq.dimensions(), (96, 96));
    assert_eq!(sq.get_pixel(0, 36)[3], 0, "centered: the board starts at row 36");
  }

  #[test]
  fn swapping_wire_colors_keeps_states_and_others() {
    let (o0, o1) = (px_of(Resel::WireOrangeOff), px_of(Resel::WireOrangeOn));
    let (s0, s1) = (px_of(Resel::WireSapphireOff), px_of(Resel::WireSapphireOn));
    let lime = px_of(Resel::WireLimeOn);
    let deco = Rgba([1, 2, 3, 255]);
    let mut img = RgbaImage::new(6, 1);
    for (x, px) in [o0, o1, s0, s1, lime, deco].into_iter().enumerate() {
      img.put_pixel(x as u32, 0, px);
    }
    assert!(swap_wire_colors(&mut img, WireColor::Orange, WireColor::Sapphire));
    let row: Vec<Px> = img.pixels().copied().collect();
    assert_eq!(row, vec![s0, s1, o0, o1, lime, deco]);
    assert!(!swap_wire_colors(&mut RgbaImage::new(2, 2), WireColor::Orange, WireColor::Lime));
  }

  #[test]
  fn recolor_region_keeps_wire_states() {
    let on = px_of(Resel::WireOrangeOn);
    let off = px_of(Resel::WireOrangeOff);
    let mut img = RgbaImage::from_pixel(2, 1, on);
    img.put_pixel(1, 0, off);
    let xys = [(0, 0), (1, 0)];
    // A wire color: same states, new color (the picked state does not matter)
    assert!(recolor_region(&mut img, &xys, px_of(Resel::WireLimeOff)));
    assert_eq!((resel_of(*img.get_pixel(0, 0)), resel_of(*img.get_pixel(1, 0))), (Resel::WireLimeOn, Resel::WireLimeOff));
    // Anything else paints exactly
    assert!(recolor_region(&mut img, &xys, px_of(Resel::AND)));
    assert!(img.pixels().all(|p| *p == px_of(Resel::AND)));
    // A wire color on a node region paints exactly too
    assert!(recolor_region(&mut img, &xys, on));
    assert!(img.pixels().all(|p| *p == on));
    assert!(!recolor_region(&mut img, &xys, px_of(Resel::WireOrangeOff)), "already orange: nothing changes");
  }

  #[test]
  fn ascii_of_reads_back() {
    for resel in reso::resel::PALETTE_RESEL.into_iter().chain([Resel::Empty]) {
      assert_eq!(Resel::from(ascii_of(resel)), resel);
    }
  }

  #[test]
  fn outline_of_pixels() {
    // One pixel: its four sides
    assert_eq!(outline_edges(&[(0, 0)]).len(), 4);
    // Two side by side: the shared side is not on the outline
    assert_eq!(outline_edges(&[(0, 0), (1, 0)]).len(), 6);
    // A round brush's outline is its perimeter: as many sides as a square's
    // when its rows step evenly (each step adds a side down and one across)
    let foot = Brush::round(5).footprint();
    let edges = outline_edges(&foot);
    assert!(edges.iter().all(|[a, b]| (a.0 - b.0).abs() + (a.1 - b.1).abs() == 1));
    assert_eq!(edges.len(), 20);
  }

  fn ascii(img: &RgbaImage) -> Vec<String> {
    (0..img.height())
      .map(|y| {
        (0..img.width())
          .map(|x| {
            let px = *img.get_pixel(x, y);
            match resel_of(px) {
              Resel::Empty if px == CLEAR => ' ',
              Resel::Empty if px != EMPTY => '?',
              Resel::Empty => '.',
              r => <&str>::from(r).chars().next().unwrap(),
            }
          })
          .collect()
      })
      .collect()
  }

  fn from_ascii(rows: &[&str]) -> RgbaImage {
    let mut img = blank(rows[0].len() as u32, rows.len() as u32);
    for (y, row) in rows.iter().enumerate() {
      for (x, c) in row.chars().enumerate() {
        let px = if c == '?' { Rgba([1, 2, 3, 255]) } else { px_of(Resel::from(c.to_string().as_str())) };
        img.put_pixel(x as u32, y as u32, px);
      }
    }
    img
  }

  #[test]
  fn line_is_continuous_and_inclusive() {
    let pts = line_points((0, 0), (5, 2));
    assert_eq!(pts.first(), Some(&(0, 0)));
    assert_eq!(pts.last(), Some(&(5, 2)));
    for w in pts.windows(2) {
      assert!((w[0].0 - w[1].0).abs() <= 1 && (w[0].1 - w[1].1).abs() <= 1);
    }
    assert_eq!(line_points((3, 3), (3, 3)), vec![(3, 3)]);
  }

  #[test]
  fn rect_outline_and_fill() {
    let mut img = blank(5, 4);
    draw_rect(&mut img, (3, 2), (1, 0), px_of(Resel::Input), false, false);
    assert_eq!(ascii(&img), [".+++.", ".+.+.", ".+++.", "....."]);
    draw_rect(&mut img, (0, 3), (4, 3), px_of(Resel::Output), true, false);
    assert_eq!(ascii(&img)[3], "=====");
    // wrapping: hangs off the left edge, comes back on the right
    let mut img = blank(5, 2);
    draw_rect(&mut img, (-1, 0), (1, 0), px_of(Resel::Input), true, true);
    assert_eq!(ascii(&img), ["++..+", "....."]);
    draw_line(&mut img, (3, 1), (6, 1), px_of(Resel::Output), Brush::square(1), true);
    assert_eq!(ascii(&img), ["++..+", "==.=="]);
  }

  #[test]
  fn shape_corners_square_and_centered() {
    assert_eq!(shape_corners((2, 2), (5, 3), false, false), ((2, 2), (5, 3)));
    // Shift: the longer side wins, keeping the drag's direction
    assert_eq!(shape_corners((2, 2), (5, 3), true, false), ((2, 2), (5, 5)));
    assert_eq!(shape_corners((5, 5), (3, 6), true, false), ((5, 5), (3, 7)));
    // Cmd: the start is the center
    assert_eq!(shape_corners((5, 5), (7, 6), false, true), ((3, 4), (7, 6)));
    assert_eq!(shape_corners((5, 5), (7, 6), true, true), ((3, 3), (7, 7)));
  }

  #[test]
  fn ellipse_outline_and_fill() {
    let mut img = blank(7, 6);
    draw_ellipse(&mut img, (4, 4), (0, 0), px_of(Resel::Input), false, false);
    assert_eq!(ascii(&img), [".+++...", "+...+..", "+...+..", "+...+..", ".+++...", "......."]);
    let mut img = blank(5, 3);
    draw_ellipse(&mut img, (0, 0), (2, 2), px_of(Resel::Output), true, false);
    draw_ellipse(&mut img, (3, 0), (4, 2), px_of(Resel::AND), true, false);
    assert_eq!(ascii(&img), [".=.&&", "===&&", ".=.&&"]);
    // A wide one stays one pixel thick, and connected
    let pts = ellipse_points((0, 0), (20, 6), false);
    for &(x, y) in &pts {
      let near = pts.iter().filter(|&&(u, v)| (u, v) != (x, y) && (u - x).abs() <= 1 && (v - y).abs() <= 1).count();
      assert!(near >= 2, "({x}, {y}) has {near} neighbors");
    }
    // Wrapping, like rectangles
    let mut img = blank(5, 3);
    draw_ellipse(&mut img, (-1, 0), (1, 2), px_of(Resel::Input), true, true);
    assert_eq!(ascii(&img), ["+....", "++..+", "+...."]);
  }

  #[test]
  fn turn_board_rect_and_pixels() {
    let img = from_ascii(&["+=..", "&..."]);
    assert_eq!(ascii(&turn_image(&img, Turn::FlipH)), ["..=+", "...&"]);
    assert_eq!(ascii(&turn_image(&img, Turn::FlipV)), ["&...", "+=.."]);
    assert_eq!(ascii(&turn_image(&img, Turn::Cw)), ["&+", ".=", "..", ".."]);
    assert_eq!(ascii(&turn_image(&img, Turn::Ccw)), ["..", "..", "=.", "+&"]);
    // A 3x1 rectangle turns about its middle pixel; four turns bring it back
    let img = from_ascii(&[".....", ".+=&.", "....."]);
    let (cw, r) = turn_rect(&img, (1, 1), (3, 1), Turn::Cw).unwrap();
    assert_eq!(ascii(&cw), ["..+..", ". = .", "..&.."]);
    assert_eq!(r, ((2, 0), (2, 2)));
    let (mut back, mut r) = (cw, r);
    for _ in 0..3 {
      (back, r) = turn_rect(&back, r.0, r.1, Turn::Cw).unwrap();
    }
    assert_eq!(r, ((1, 1), (3, 1)));
    assert_eq!(ascii(&back), [".. ..", ".+=&.", ".. .."]);
    let (flipped, r) = turn_rect(&img, (1, 1), (3, 1), Turn::FlipH).unwrap();
    assert_eq!((ascii(&flipped)[1].as_str(), r), (".&=+.", ((1, 1), (3, 1))));
    // Too tall once turned
    assert!(turn_rect(&from_ascii(&["....", "...."]), (0, 0), (3, 0), Turn::Cw).is_none());
    // A region: only its pixels move; decoration around it stays
    let img = from_ascii(&["?....", "+++..", "+...."]);
    let xys = [(0, 1), (1, 1), (2, 1), (0, 2)];
    let (out, moved) = turn_pixels(&img, &xys, Turn::FlipH);
    assert_eq!(ascii(&out), ["?....", "+++..", " .+.."]);
    assert_eq!(moved, [(2, 1), (1, 1), (0, 1), (2, 2)]);
  }

  #[test]
  fn brush_sizes() {
    // odd sizes center on the point; even ones put it up-left of center; size clamps to 1..=MAX_BRUSH
    assert_eq!(brush_square((5, 5), 1), ((5, 5), 1));
    assert_eq!(brush_square((5, 5), 2), ((5, 5), 2));
    assert_eq!(brush_square((5, 5), 3), ((4, 4), 3));
    assert_eq!(brush_square((5, 5), 8), ((2, 2), 8));
    assert_eq!(brush_square((5, 5), 0), ((5, 5), 1));
    assert_eq!(brush_square((5, 5), 99), ((5 - 29, 5 - 29), MAX_BRUSH as i64));
    assert_eq!(brush_line_points((2, 2), (2, 2), Brush::square(1)), vec![(2, 2)]);
    assert_eq!(brush_line_points((2, 2), (2, 2), Brush::square(8)).len(), 64);
    // a 3-wide horizontal line: 3 rows, no repeated points
    assert_eq!(brush_line_points((0, 1), (4, 1), Brush::square(3)).len(), 3 * 7);
    // Round brushes: 1 and 2 are squares, 3 is a plus, 5 a disc
    assert_eq!(Brush::round(1).footprint(), [(0, 0)]);
    assert_eq!(Brush::round(2).footprint().len(), 4);
    assert_eq!(Brush::round(3).footprint(), [(0, -1), (-1, 0), (0, 0), (1, 0), (0, 1)]);
    assert_eq!(Brush::round(5).footprint().len(), 21);
    // A round line has rounded ends
    let pts = brush_line_points((0, 0), (4, 0), Brush::round(3));
    assert_eq!(pts.len(), 7 + 2 * 5);
    assert!(!pts.contains(&(-1, -1)) && pts.contains(&(-1, 0)));
    // The biggest brush, along a long line
    assert_eq!(brush_line_points((0, 0), (199, 0), Brush::square(MAX_BRUSH)).len(), 259 * 60);

    let mut img = blank(7, 5);
    draw_line(&mut img, (1, 2), (5, 2), px_of(Resel::Input), Brush::square(3), false);
    assert_eq!(ascii(&img), [".......", "+++++++", "+++++++", "+++++++", "......."]);
    // 2 wide, diagonal, wrapping off the bottom-right corner
    let mut img = blank(4, 4);
    draw_line(&mut img, (2, 2), (3, 3), px_of(Resel::Output), Brush::square(2), true);
    assert_eq!(ascii(&img), ["=..=", "....", "..==", "=.=="]);
  }

  #[test]
  fn fill_respects_exact_color_and_wraps() {
    // Across the left and right edges, and from the top row to the bottom one
    let mut img = from_ascii(&["..O..", "OOOOO", "....."]);
    assert!(flood_fill(&mut img, 0, 0, px_of(Resel::Input)));
    assert_eq!(ascii(&img), ["++O++", "OOOOO", "+++++"]);
    assert!(!flood_fill(&mut img, 0, 0, px_of(Resel::Input)));
    assert!(!flood_fill(&mut img, 9, 9, px_of(Resel::Input)));
    // Not past a wall: only across the top and bottom edges
    let mut img = from_ascii(&["...", "OOO", "OOO", "..."]);
    assert!(flood_fill(&mut img, 1, 0, px_of(Resel::Input)));
    assert_eq!(ascii(&img), ["+++", "OOO", "OOO", "+++"]);
  }

  #[test]
  fn shift_wraps_the_torus() {
    let img = from_ascii(&["O..", "...", "..S"]);
    assert_eq!(ascii(&shift(&img, 1, 0)), [".O.", "...", "S.."]);
    assert_eq!(ascii(&shift(&img, 0, -1)), ["...", "..S", "O.."]);
    assert_eq!(shift(&shift(&img, 7, -4), -7, 4), img);
  }

  #[test]
  fn resize_keeps_top_left_and_decoration() {
    let img = from_ascii(&["O?", "+="]);
    assert_eq!(ascii(&resize(&img, 3, 1)), ["O?."]);
    assert_eq!(ascii(&resize(&img, 3, 3)), ["O?.", "+=.", "..."]);
  }

  #[test]
  fn copy_clear_paste() {
    let mut img = from_ascii(&["O+=", "s&^", "..."]);
    let clip = copy_rect(&img, (2, 1), (1, 0));
    assert_eq!(ascii(&clip), ["+=", "&^"]);
    clear_rect(&mut img, (1, 0), (2, 1));
    assert_eq!(ascii(&img), ["O  ", "s  ", "..."]);
    paste(&mut img, &clip, 2, 2); // partly off the edge: clipped, no wrap
    assert_eq!(ascii(&img), ["O  ", "s  ", "..+"]);
    // past the border, selections wrap around the torus
    let img = from_ascii(&["O+=", "s&^", "..."]);
    assert_eq!(ascii(&copy_rect(&img, (-1, 0), (0, 0))), ["=O"]);
    assert_eq!(ascii(&copy_rect(&img, (-9, 0), (9, 0))), ["O+="], "at most the board size");
    assert!(in_rect(&img, (-1, 0), (0, 0), (2, 0)));
    assert!(in_rect(&img, (-1, 0), (0, 0), (-3, 0)));
    assert!(!in_rect(&img, (-1, 0), (0, 0), (1, 0)));
    assert_eq!(clip_rect(&img, (-1, -1), (0, 5)), Some(((0, 0), (0, 2))));
    assert_eq!(clip_rect(&img, (5, 5), (9, 9)), None);
  }

  #[test]
  fn move_selection_wraps_and_leaves_empty() {
    let img = from_ascii(&["O+..", "s&..", "...."]);
    let moved = move_area(&img, Some(((0, 0), (1, 1))), 3, 2);
    // the 2x2 block lands at (3, 2) and wraps onto columns 3,0 and rows 2,0
    assert_eq!(ascii(&moved), ["& .s", "  ..", "+..O"]);
    assert_eq!(moved_rect(&img, (0, 0), (1, 1), 3, 2), ((3, 2), (4, 3)));
    // moving the whole board is a torus shift
    assert_eq!(move_area(&img, None, 1, 0), shift(&img, 1, 0));
    // a selection hanging off the board wraps: columns 3 and 0
    let moved = move_area(&img, Some(((-1, 0), (0, 0))), 0, 1);
    assert_eq!(ascii(&moved), [" +. ", "O&..", "...."]);
  }

  #[test]
  fn recolor_keeps_state_and_skips_non_wires() {
    let mut img = from_ascii(&["Oo+?"]);
    let xys = [(0, 0), (1, 0), (2, 0), (3, 0)];
    recolor_wires(&mut img, &xys, WireColor::Lime);
    assert_eq!(ascii(&img), ["Ll+?"]);
  }

  #[test]
  fn png_roundtrip_keeps_decoration() {
    let img = from_ascii(&["O?", "?+"]);
    assert_eq!(decode_png(&encode_png(&img).unwrap()).unwrap(), img);
  }

  #[test]
  fn move_pixels_wraps_and_clears() {
    let mut img = blank(4, 3);
    let red = Rgba([200, 0, 0, 255]);
    put(&mut img, 3, 1, red);
    put(&mut img, 0, 0, red);
    let out = move_pixels(&img, &[(3, 1)], 2, -2);
    assert_eq!(*out.get_pixel(3, 1), CLEAR);
    assert_eq!(*out.get_pixel(1, 2), red);
    assert_eq!(*out.get_pixel(0, 0), red, "unselected pixels stay");
    assert_eq!(moved_pixels(&img, &[(3, 1)], 2, -2), vec![(1, 2)]);
  }


  #[test]
  fn tile_repeats_the_board() {
    let img = from_ascii(&["O?", "+."]);
    assert_eq!(ascii(&tile(&img, 3, 2)), ["O?O?O?", "+.+.+.", "O?O?O?", "+.+.+."]);
    assert_eq!(tile(&img, 1, 1), img);
  }

}
