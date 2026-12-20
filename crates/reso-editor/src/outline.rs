//! outline.rs: The outline of a set of pixels (a selected region or wire
//! group, or the one under the pointer), drawn around it on the canvas.
//!
//! The edges are found once, when the set changes. When zoomed in, only the
//! edges in view are drawn, as one mesh of thin rectangles. When zoomed out,
//! or when too many edges are in view (a checkerboard of wire is one region
//! with four edges per pixel), the outline is a texture instead: the set's
//! border pixels, tinted, drawn as one image over the board.

use eframe::egui::{self, Color32, Mesh, Pos2, Rect, TextureHandle, TextureOptions, Vec2};
use image::{Rgba, RgbaImage};

/// Keep at most this many edges; past it, only the texture is used.
const MAX_EDGES: usize = 400_000;
/// Draw edges (rather than the texture) only up to this many in view.
const MAX_VISIBLE_EDGES: usize = 20_000;
/// Draw edges only when a board pixel is at least this many points wide.
pub const MIN_EDGE_ZOOM: f32 = 6.0;

/// One unit edge between pixel corners: from (x, y) one step right
/// (horizontal) or down.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Edge {
  pub x: u32,
  pub y: u32,
  pub horizontal: bool,
}

pub struct Outline {
  width: u32,
  height: u32,
  /// The edges between pixels in the set and pixels not in it, or None if there are too many
  edges: Option<Vec<Edge>>,
  /// Pixels in the set with a neighbour outside it
  border: Vec<(u32, u32)>,
  texture: Option<TextureHandle>,
}

/// How to draw an outline: a light line, with a dark one under it if `halo`
#[derive(Clone, Copy)]
pub struct Style {
  pub color: Color32,
  pub width: f32,
  pub halo: bool,
  /// Use the texture when edges can't be drawn; otherwise draw nothing then
  pub texture_fallback: bool,
  /// Marching ants: the light line in dashes, shifted by this many points
  /// (moving it over time makes them march); None for a solid line
  pub ants: Option<f32>,
}

/// Marching ants: a dash and a gap, in points
pub const ANTS_PERIOD: f32 = 8.0;
const ANTS_DASH: f32 = 4.0;

/// The dashes of marching ants along a line from `start` (its position along
/// the ants' pattern) for `len` points: (from, to) within 0..len.
fn ant_dashes(start: f32, len: f32, phase: f32) -> Vec<(f32, f32)> {
  let mut out = Vec::new();
  let mut t = 0.0;
  while t < len {
    let m = (start + t - phase).rem_euclid(ANTS_PERIOD);
    if m < ANTS_DASH {
      let end = (t + ANTS_DASH - m).min(len);
      out.push((t, end));
      t = end;
    } else {
      t += ANTS_PERIOD - m;
    }
  }
  out
}

pub const SELECTED: Style = Style { color: Color32::WHITE, width: 1.5, halo: true, texture_fallback: true, ants: None };
pub const HOVERED: Style = Style { color: Color32::from_rgba_premultiplied(150, 150, 150, 150), width: 1.0, halo: false, texture_fallback: false, ants: None };

impl Outline {
  /// The outline of `xys` on a `width`×`height` torus: pixels across an edge
  /// of the board are neighbours, so a set running off one side is open there.
  pub fn new(width: u32, height: u32, xys: &[(usize, usize)]) -> Self {
    let (w, h) = (width as usize, height as usize);
    let mut inside = vec![false; w * h];
    let xys: Vec<(usize, usize)> = xys.iter().copied().filter(|&(x, y)| x < w && y < h).collect();
    for &(x, y) in &xys {
      inside[y * w + x] = true;
    }
    let is_in = |x: usize, y: usize| inside[y * w + x];
    let mut edges = Some(Vec::new());
    let mut border = Vec::new();
    for &(x, y) in &xys {
      let up = is_in(x, (y + h - 1) % h);
      let down = is_in(x, (y + 1) % h);
      let left = is_in((x + w - 1) % w, y);
      let right = is_in((x + 1) % w, y);
      if up && down && left && right {
        continue;
      }
      border.push((x as u32, y as u32));
      if let Some(e) = edges.as_mut() {
        let (x, y) = (x as u32, y as u32);
        if !up {
          e.push(Edge { x, y, horizontal: true });
        }
        if !down {
          e.push(Edge { x, y: y + 1, horizontal: true });
        }
        if !left {
          e.push(Edge { x, y, horizontal: false });
        }
        if !right {
          e.push(Edge { x: x + 1, y, horizontal: false });
        }
        if e.len() > MAX_EDGES {
          edges = None;
        }
      }
    }
    Outline { width, height, edges, border, texture: None }
  }

  pub fn edges(&self) -> Option<&[Edge]> {
    self.edges.as_deref()
  }

  /// Draw the outline on the board drawn at `img_rect` (and at each of
  /// `offsets` from it, for the wrap-around copies), within `clip`.
  /// True if marching ants were drawn (`style.ants`, as edges, some in
  /// view), so they need the next frames to march.
  pub fn paint(&mut self, painter: &egui::Painter, img_rect: Rect, zoom: f32, offsets: &[Vec2], clip: Rect, style: Style) -> bool {
    if self.border.is_empty() {
      return false;
    }
    if zoom >= MIN_EDGE_ZOOM {
      if let Some(mesh) = self.edge_mesh(img_rect, zoom, offsets, clip, style) {
        let drawn = !mesh.is_empty();
        painter.add(mesh);
        return drawn && style.ants.is_some();
      }
    }
    if !style.texture_fallback {
      return false;
    }
    let tex = self.texture.get_or_insert_with(|| {
      let mut mask = RgbaImage::new(self.width, self.height);
      for &(x, y) in &self.border {
        mask.put_pixel(x, y, Rgba([255, 255, 255, 170]));
      }
      let image = egui::ColorImage::from_rgba_unmultiplied([mask.width() as usize, mask.height() as usize], mask.as_raw());
      painter.ctx().load_texture("outline", image, TextureOptions::NEAREST)
    });
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    for &off in offsets {
      painter.image(tex.id(), img_rect.translate(off), uv, Color32::WHITE);
    }
    false
  }

  /// The edges in view as one mesh, or None if there are too many to draw
  fn edge_mesh(&self, img_rect: Rect, zoom: f32, offsets: &[Vec2], clip: Rect, style: Style) -> Option<Mesh> {
    let edges = self.edges.as_ref()?;
    // In view: by pixel corner, with a pixel to spare
    let in_view = |e: &Edge, origin: Pos2| {
      let p = origin + Vec2::new(e.x as f32, e.y as f32) * zoom;
      clip.expand(zoom).contains(p)
    };
    let mut visible = Vec::new();
    for &off in offsets {
      let origin = img_rect.min + off;
      for e in edges.iter().filter(|e| in_view(e, origin)) {
        visible.push((*e, origin));
        if visible.len() > MAX_VISIBLE_EDGES {
          return None;
        }
      }
    }
    let mut mesh = Mesh::default();
    let mut add = |width: f32, color: Color32, ants: Option<f32>| {
      for &(e, origin) in &visible {
        let a = origin + Vec2::new(e.x as f32, e.y as f32) * zoom;
        let dir = if e.horizontal { Vec2::new(1.0, 0.0) } else { Vec2::new(0.0, 1.0) };
        match ants {
          // Reach half a width past each end, so the corners close
          None => mesh.add_colored_rect(Rect::from_two_pos(a, a + dir * zoom).expand(width / 2.0), color),
          // Dashes placed by their position on screen (x + y), so they line up
          // where edges meet, and march diagonally
          Some(phase) => {
            for (t0, t1) in ant_dashes(a.x + a.y, zoom, phase) {
              mesh.add_colored_rect(Rect::from_two_pos(a + dir * t0, a + dir * t1).expand(width / 2.0), color);
            }
          }
        }
      }
    };
    if style.halo {
      add(style.width + 2.0, Color32::from_black_alpha(200), None);
    }
    add(style.width, style.color, style.ants);
    Some(mesh)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn paint_says_when_ants_are_drawn() {
    let ctx = egui::Context::default();
    let mut drawn = Vec::new();
    let mut out = ctx.run_ui(Default::default(), |ui| {
      let painter = ui.painter().clone();
      let mut o = Outline::new(8, 8, &[(2, 2), (3, 2)]);
      let view = Rect::from_min_size(Pos2::ZERO, Vec2::splat(800.0));
      let ants = Style { ants: Some(0.0), ..SELECTED };
      let at = |zoom: f32| Rect::from_min_size(Pos2::ZERO, Vec2::splat(8.0 * zoom));
      drawn.push(o.paint(&painter, at(16.0), 16.0, &[Vec2::ZERO], view, ants));
      drawn.push(o.paint(&painter, at(16.0), 16.0, &[Vec2::ZERO], view, SELECTED));
      // Zoomed out: drawn as an image, without ants
      drawn.push(o.paint(&painter, at(2.0), 2.0, &[Vec2::ZERO], view, ants));
      // Out of view
      let far = at(16.0).translate(Vec2::splat(5000.0));
      drawn.push(o.paint(&painter, far, 16.0, &[Vec2::ZERO], view, ants));
    });
    out.textures_delta.clear();
    assert_eq!(drawn, vec![true, false, false, false]);
  }

  #[test]
  fn ant_dashes_alternate_and_march() {
    assert_eq!(ant_dashes(0.0, 16.0, 0.0), vec![(0.0, 4.0), (8.0, 12.0)]);
    // Shifted by 2: the dashes move along by 2
    assert_eq!(ant_dashes(0.0, 16.0, 2.0), vec![(2.0, 6.0), (10.0, 14.0)]);
    // A line starting partway through the pattern
    assert_eq!(ant_dashes(5.0, 6.0, 0.0), vec![(3.0, 6.0)]);
  }

  fn sorted(o: &Outline) -> Vec<Edge> {
    let mut e = o.edges().unwrap().to_vec();
    e.sort();
    e
  }

  #[test]
  fn one_pixel_has_four_edges() {
    let o = Outline::new(4, 4, &[(1, 2)]);
    assert_eq!(
      sorted(&o),
      vec![
        Edge { x: 1, y: 2, horizontal: false },
        Edge { x: 1, y: 2, horizontal: true },
        Edge { x: 1, y: 3, horizontal: true },
        Edge { x: 2, y: 2, horizontal: false },
      ]
    );
  }

  #[test]
  fn no_edges_between_pixels_of_the_set() {
    // A 2x1 block: 6 edges, none between the two pixels
    let o = Outline::new(4, 4, &[(1, 1), (2, 1)]);
    assert_eq!(o.edges().unwrap().len(), 6);
    assert!(!o.edges().unwrap().contains(&Edge { x: 2, y: 1, horizontal: false }));
  }

  #[test]
  fn a_set_running_off_the_board_is_open_there() {
    // A whole row: neighbours across the left and right edges, so no vertical edges
    let row: Vec<_> = (0..4).map(|x| (x, 1)).collect();
    let o = Outline::new(4, 3, &row);
    assert!(o.edges().unwrap().iter().all(|e| e.horizontal));
    assert_eq!(o.edges().unwrap().len(), 8);
  }

  #[test]
  fn interior_pixels_are_not_border() {
    let block: Vec<_> = (0..3).flat_map(|x| (0..3).map(move |y| (x + 1, y + 1))).collect();
    let o = Outline::new(5, 5, &block);
    assert_eq!(o.border.len(), 8);
    assert!(!o.border.contains(&(2, 2)));
  }

  #[test]
  fn a_wire_checkerboard_gives_up_on_edges() {
    // Half of a 1024x1024 board, every pixel with four edges: too many to keep
    let xys: Vec<_> = (0..1024).flat_map(|y| (0..1024).filter(move |x| (x + y) % 2 == 0).map(move |x| (x, y))).collect();
    let o = Outline::new(1024, 1024, &xys);
    assert!(o.edges().is_none());
    assert_eq!(o.border.len(), xys.len());
  }

  #[test]
  fn only_edges_in_view_are_drawn() {
    let xys: Vec<_> = (0..200).flat_map(|y| (0..200).filter(move |x| (x + y) % 2 == 0).map(move |x| (x, y))).collect();
    let o = Outline::new(200, 200, &xys);
    let board = Rect::from_min_size(Pos2::ZERO, Vec2::splat(200.0 * 10.0));
    // The whole board in view: 80k edges, too many
    assert!(o.edge_mesh(board, 10.0, &[Vec2::ZERO], board, SELECTED).is_none());
    // A 100x100 point window: about 10x10 pixels, each with 4 edges
    let mesh = o.edge_mesh(board, 10.0, &[Vec2::ZERO], Rect::from_min_size(Pos2::ZERO, Vec2::splat(100.0)), SELECTED).unwrap();
    assert!(!mesh.vertices.is_empty() && mesh.vertices.len() < 4 * 2 * 4 * 13 * 13);
  }
}
