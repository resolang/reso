//! history.rs: Undo/redo as whole-image snapshots.
//!
//! Reso boards are small (the logo is 576x288, under 1 MB), so snapshots are
//! simpler and safer than diffs. Memory is capped by total bytes.

use image::RgbaImage;

const MAX_BYTES: usize = 256 * 1024 * 1024;
const MAX_STEPS: usize = 200;

/// A snapshot: the image, and the board's name if this step changed it
/// (opening another board), so undoing an open brings the old name back too.
struct Entry {
  img: RgbaImage,
  name: Option<String>,
  /// The watched pixels, if this step changed them (they move with the wires)
  watches: Option<Watches>,
}

/// Watched wire groups, by a pixel in each
pub type Watches = Vec<(usize, usize)>;

#[derive(Default)]
pub struct History {
  undo: Vec<Entry>,
  redo: Vec<Entry>,
}

impl History {
  /// Record the image as it was before an edit. Clears redo.
  pub fn push(&mut self, before: RgbaImage) {
    self.push_entry(Entry { img: before, name: None, watches: None });
  }

  /// Record the board as it was before another one replaced it (new, open,
  /// example): its image, its name and its watches. Clears redo.
  pub fn push_doc(&mut self, before: RgbaImage, name: String, watches: Watches) {
    self.push_entry(Entry { img: before, name: Some(name), watches: Some(watches) });
  }

  /// The last step recorded also moved the watches: keep them as they were.
  pub fn note_watches(&mut self, before: Watches) {
    if let Some(e) = self.undo.last_mut() {
      e.watches.get_or_insert(before);
    }
  }

  /// Whether the next undo goes back to another board
  pub fn undo_switches_board(&self) -> bool {
    self.undo.last().is_some_and(|e| e.name.is_some())
  }

  /// Whether the next redo goes on to another board
  pub fn redo_switches_board(&self) -> bool {
    self.redo.last().is_some_and(|e| e.name.is_some())
  }

  fn push_entry(&mut self, entry: Entry) {
    self.undo.push(entry);
    self.redo.clear();
    self.trim();
  }

  /// Swap the current image (and name and watches, if the step changed them) for the last
  /// undo snapshot. Returns whether anything changed.
  pub fn undo(&mut self, img: &mut RgbaImage, name: &mut String, watches: &mut Watches) -> bool {
    match self.undo.pop() {
      Some(prev) => {
        let next = swap(prev, img, name, watches);
        self.redo.push(next);
        true
      }
      None => false,
    }
  }

  pub fn redo(&mut self, img: &mut RgbaImage, name: &mut String, watches: &mut Watches) -> bool {
    match self.redo.pop() {
      Some(next) => {
        let prev = swap(next, img, name, watches);
        self.undo.push(prev);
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
    let mut bytes: usize = self.undo.iter().map(|e| e.img.as_raw().len()).sum();
    while self.undo.len() > 1 && (self.undo.len() > MAX_STEPS || bytes > MAX_BYTES) {
      bytes -= self.undo.remove(0).img.as_raw().len();
    }
  }
}

/// Put `entry` in place of the current image (and name and watches), returning the
/// current state as an entry for the other stack.
fn swap(entry: Entry, img: &mut RgbaImage, name: &mut String, watches: &mut Watches) -> Entry {
  let old_img = std::mem::replace(img, entry.img);
  let old_name = entry.name.map(|n| std::mem::replace(name, n));
  let old_watches = entry.watches.map(|w| std::mem::replace(watches, w));
  Entry { img: old_img, name: old_name, watches: old_watches }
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
    let mut name = String::new();
    h.push(cur.clone());
    cur = img(1);
    h.push(cur.clone());
    cur = img(2);
    assert!(h.undo(&mut cur, &mut name, &mut vec![]));
    assert_eq!(cur, img(1));
    assert!(h.undo(&mut cur, &mut name, &mut vec![]));
    assert_eq!(cur, img(0));
    assert!(!h.undo(&mut cur, &mut name, &mut vec![]));
    assert!(h.redo(&mut cur, &mut name, &mut vec![]));
    assert!(h.redo(&mut cur, &mut name, &mut vec![]));
    assert_eq!(cur, img(2));
    assert!(!h.redo(&mut cur, &mut name, &mut vec![]));
  }

  #[test]
  fn undoing_an_open_restores_the_name() {
    let mut h = History::default();
    let (mut cur, mut name) = (img(0), "first".to_string());
    h.push_doc(cur.clone(), name.clone(), vec![]);
    (cur, name) = (img(1), "second".to_string());
    h.push(cur.clone());
    cur = img(2);
    assert!(h.undo(&mut cur, &mut name, &mut vec![]));
    assert_eq!((&cur, name.as_str()), (&img(1), "second"), "a plain edit keeps the name");
    assert!(h.undo(&mut cur, &mut name, &mut vec![]));
    assert_eq!((&cur, name.as_str()), (&img(0), "first"));
    assert!(h.redo(&mut cur, &mut name, &mut vec![]));
    assert_eq!((&cur, name.as_str()), (&img(1), "second"));
  }

  #[test]
  fn new_edit_clears_redo_and_steps_are_capped() {
    let mut h = History::default();
    let mut cur = img(0);
    h.push(cur.clone());
    h.undo(&mut cur, &mut String::new(), &mut vec![]);
    h.push(cur.clone());
    assert!(!h.can_redo());
    for i in 0..(MAX_STEPS + 10) {
      h.push(img(i as u8));
    }
    assert_eq!(h.undo.len(), MAX_STEPS);
  }
}
