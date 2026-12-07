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

  pub fn name(self) -> &'static str {
    match self {
      WireColor::Orange => "orange",
      WireColor::Sapphire => "sapphire",
      WireColor::Lime => "lime",
    }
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

pub fn draw_line(img: &mut RgbaImage, a: (i64, i64), b: (i64, i64), px: Px) -> bool {
  let mut changed = false;
  for (x, y) in line_points(a, b) {
    changed |= put(img, x, y, px);
  }
  changed
}

/// Normalize two corners into (min_x, min_y, max_x, max_y), inclusive.
pub fn rect_bounds(a: (i64, i64), b: (i64, i64)) -> (i64, i64, i64, i64) {
  (a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1))
}

pub fn draw_rect(img: &mut RgbaImage, a: (i64, i64), b: (i64, i64), px: Px, filled: bool) -> bool {
  let (x0, y0, x1, y1) = rect_bounds(a, b);
  let mut changed = false;
  for y in y0..=y1 {
    for x in x0..=x1 {
      if filled || x == x0 || x == x1 || y == y0 || y == y1 {
        changed |= put(img, x, y, px);
      }
    }
  }
  changed
}

/// Flood fill the 4-connected area of exactly-matching color at (x, y).
/// Does not wrap around the edges: a fill is a drawing operation, not a circuit one.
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
    if x < 0 || y < 0 || x >= w || y >= h || *img.get_pixel(x as u32, y as u32) != target {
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

/// Copy the inclusive rectangle out of the image (clipped to the image).
pub fn copy_rect(img: &RgbaImage, a: (i64, i64), b: (i64, i64)) -> Option<RgbaImage> {
  let (x0, y0, x1, y1) = clip(img, a, b)?;
  Some(image::imageops::crop_imm(img, x0, y0, x1 - x0 + 1, y1 - y0 + 1).to_image())
}

/// Fill the inclusive rectangle (clipped to the image) with Empty.
pub fn clear_rect(img: &mut RgbaImage, a: (i64, i64), b: (i64, i64)) -> bool {
  draw_rect(img, a, b, EMPTY, true)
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

/// Move the pixels in `rect` (or the whole board, if None) by (dx, dy),
/// wrapping around the torus. The area left behind becomes Empty.
pub fn move_area(img: &RgbaImage, rect: Option<((i64, i64), (i64, i64))>, dx: i64, dy: i64) -> RgbaImage {
  let Some((a, b)) = rect else { return shift(img, dx, dy) };
  let Some((x0, y0, _, _)) = clip(img, a, b) else { return img.clone() };
  let Some(lifted) = copy_rect(img, a, b) else { return img.clone() };
  let mut out = img.clone();
  clear_rect(&mut out, a, b);
  paste_wrapped(&mut out, &lifted, x0 as i64 + dx, y0 as i64 + dy);
  out
}

/// Where a rectangle ends up after `move_area`: clipped to the image, then
/// moved, with its top-left corner wrapped back onto the board.
pub fn moved_rect(img: &RgbaImage, a: (i64, i64), b: (i64, i64), dx: i64, dy: i64) -> Option<((i64, i64), (i64, i64))> {
  let (x0, y0, x1, y1) = clip(img, a, b)?;
  let (w, h) = (img.width() as i64, img.height() as i64);
  let nx = (x0 as i64 + dx).rem_euclid(w);
  let ny = (y0 as i64 + dy).rem_euclid(h);
  Some(((nx, ny), (nx + (x1 - x0) as i64, ny + (y1 - y0) as i64)))
}

/// Move a set of pixels (e.g. a selected region) by (dx, dy), wrapping
/// around the torus. The pixels left behind become Empty.
pub fn move_pixels(img: &RgbaImage, xys: &[(usize, usize)], dx: i64, dy: i64) -> RgbaImage {
  let mut out = img.clone();
  for &(x, y) in xys {
    put(&mut out, x as i64, y as i64, EMPTY);
  }
  for (&(x, y), &(nx, ny)) in xys.iter().zip(&moved_pixels(img, xys, dx, dy)) {
    put(&mut out, nx as i64, ny as i64, *img.get_pixel(x as u32, y as u32));
  }
  out
}

/// Where `move_pixels` puts each pixel.
pub fn moved_pixels(img: &RgbaImage, xys: &[(usize, usize)], dx: i64, dy: i64) -> Vec<(usize, usize)> {
  let (w, h) = (img.width() as i64, img.height() as i64);
  xys.iter().map(|&(x, y)| ((x as i64 + dx).rem_euclid(w) as usize, (y as i64 + dy).rem_euclid(h) as usize)).collect()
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

pub fn encode_png(img: &RgbaImage) -> Result<Vec<u8>, String> {
  let mut bytes = Vec::new();
  image::DynamicImage::ImageRgba8(img.clone())
    .write_to(&mut std::io::Cursor::new(&mut bytes), image::ImageOutputFormat::Png)
    .map_err(|e| e.to_string())?;
  Ok(bytes)
}

pub fn decode_png(bytes: &[u8]) -> Result<RgbaImage, String> {
  let img = image::load_from_memory(bytes).map_err(|e| e.to_string())?.to_rgba8();
  if img.width() == 0 || img.height() == 0 {
    return Err("image is empty".into());
  }
  if img.width() > MAX_SIDE || img.height() > MAX_SIDE {
    return Err(format!("image is larger than {MAX_SIDE}x{MAX_SIDE}"));
  }
  Ok(img)
}

#[cfg(test)]
mod tests {
  use super::*;

  fn ascii(img: &RgbaImage) -> Vec<String> {
    (0..img.height())
      .map(|y| {
        (0..img.width())
          .map(|x| {
            let px = *img.get_pixel(x, y);
            match resel_of(px) {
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
    draw_rect(&mut img, (3, 2), (1, 0), px_of(Resel::Input), false);
    assert_eq!(ascii(&img), [".+++.", ".+.+.", ".+++.", "....."]);
    draw_rect(&mut img, (0, 3), (4, 3), px_of(Resel::Output), true);
    assert_eq!(ascii(&img)[3], "=====");
  }

  #[test]
  fn fill_respects_exact_color_and_does_not_wrap() {
    let mut img = from_ascii(&["..O..", "OOOOO", "....."]);
    assert!(flood_fill(&mut img, 0, 0, px_of(Resel::Input)));
    assert_eq!(ascii(&img), ["++O..", "OOOOO", "....."]);
    assert!(!flood_fill(&mut img, 0, 0, px_of(Resel::Input)));
    assert!(!flood_fill(&mut img, 9, 9, px_of(Resel::Input)));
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
    let clip = copy_rect(&img, (2, 1), (1, 0)).unwrap();
    assert_eq!(ascii(&clip), ["+=", "&^"]);
    clear_rect(&mut img, (1, 0), (2, 1));
    assert_eq!(ascii(&img), ["O..", "s..", "..."]);
    paste(&mut img, &clip, 2, 2); // partly off the edge: clipped, no wrap
    assert_eq!(ascii(&img), ["O..", "s..", "..+"]);
    assert!(copy_rect(&img, (5, 5), (9, 9)).is_none());
  }

  #[test]
  fn move_selection_wraps_and_leaves_empty() {
    let img = from_ascii(&["O+..", "s&..", "...."]);
    let moved = move_area(&img, Some(((0, 0), (1, 1))), 3, 2);
    // the 2x2 block lands at (3, 2) and wraps onto columns 3,0 and rows 2,0
    assert_eq!(ascii(&moved), ["&..s", "....", "+..O"]);
    assert_eq!(moved_rect(&img, (0, 0), (1, 1), 3, 2), Some(((3, 2), (4, 3))));
    // moving the whole board is a torus shift
    assert_eq!(move_area(&img, None, 1, 0), shift(&img, 1, 0));
    // a selection entirely off the board moves nothing
    assert_eq!(move_area(&img, Some(((9, 9), (10, 10))), 1, 1), img);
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
    assert_eq!(*out.get_pixel(3, 1), EMPTY);
    assert_eq!(*out.get_pixel(1, 2), red);
    assert_eq!(*out.get_pixel(0, 0), red, "unselected pixels stay");
    assert_eq!(moved_pixels(&img, &[(3, 1)], 2, -2), vec![(1, 2)]);
  }

}
