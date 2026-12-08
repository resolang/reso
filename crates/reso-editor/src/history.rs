//! history.rs: Undo/redo as whole-image snapshots.
//!
//! Reso boards are small (the logo is 576x288, under 1 MB), so snapshots are
//! simpler and safer than diffs. Memory is capped by total bytes.

use image::RgbaImage;

const MAX_BYTES: usize = 256 * 1024 * 1024;
const MAX_STEPS: usize = 200;

#[derive(Default)]
pub struct History {
  undo: Vec<RgbaImage>,
  redo: Vec<RgbaImage>,
}

impl History {
  /// Record the image as it was before an edit. Clears redo.
  pub fn push(&mut self, before: RgbaImage) {
    self.undo.push(before);
    self.redo.clear();
    self.trim();
  }

  /// Swap `current` for the last undo snapshot. Returns whether anything changed.
  pub fn undo(&mut self, current: &mut RgbaImage) -> bool {
    match self.undo.pop() {
      Some(prev) => {
        self.redo.push(std::mem::replace(current, prev));
        true
      }
      None => false,
    }
  }

  pub fn redo(&mut self, current: &mut RgbaImage) -> bool {
    match self.redo.pop() {
      Some(next) => {
        self.undo.push(std::mem::replace(current, next));
        true
      }
      None => false,
    }
  }

  pub fn can_undo(&self) -> bool {
    !self.undo.is_empty()
  }

  pub fn can_redo(&self) -> bool {
    !self.redo.is_empty()
  }

  pub fn clear(&mut self) {
    self.undo.clear();
    self.redo.clear();
  }

  fn trim(&mut self) {
    let mut bytes: usize = self.undo.iter().map(|i| i.as_raw().len()).sum();
    while self.undo.len() > 1 && (self.undo.len() > MAX_STEPS || bytes > MAX_BYTES) {
      bytes -= self.undo.remove(0).as_raw().len();
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use image::Rgba;

  fn img(v: u8) -> RgbaImage {
    RgbaImage::from_pixel(1, 1, Rgba([v, 0, 0, 255]))
  }

  #[test]
  fn undo_redo_roundtrip() {
    let mut h = History::default();
    let mut cur = img(0);
    h.push(cur.clone());
    cur = img(1);
    h.push(cur.clone());
    cur = img(2);
    assert!(h.undo(&mut cur));
    assert_eq!(cur, img(1));
    assert!(h.undo(&mut cur));
    assert_eq!(cur, img(0));
    assert!(!h.undo(&mut cur));
    assert!(h.redo(&mut cur));
    assert!(h.redo(&mut cur));
    assert_eq!(cur, img(2));
    assert!(!h.redo(&mut cur));
  }

  #[test]
  fn new_edit_clears_redo_and_steps_are_capped() {
    let mut h = History::default();
    let mut cur = img(0);
    h.push(cur.clone());
    h.undo(&mut cur);
    h.push(cur.clone());
    assert!(!h.can_redo());
    for i in 0..(MAX_STEPS + 10) {
      h.push(img(i as u8));
    }
    assert_eq!(h.undo.len(), MAX_STEPS);
  }
}
