//! gesture.rs: Multi-finger taps on touch screens (two fingers: undo, three: redo).
//!
//! A gesture runs from the first finger down to the last finger up. It is a
//! tap if it was short and no finger moved far; its size is the most fingers
//! down at once. While a gesture has had two or more fingers, the canvas should
//! ignore the pointer: browsers turn the first finger into mouse events, which
//! would otherwise draw (or fill) where the fingers landed.

use eframe::egui::{Event, Pos2, TouchPhase};
use std::collections::HashMap;

/// Longest tap, in seconds
pub const MAX_TAP_TIME: f64 = 0.4;
/// Farthest a finger may move during a tap, in points
pub const MAX_TAP_MOVE: f32 = 20.0;

#[derive(Default)]
pub struct Taps {
  /// Fingers down, where each landed
  down: HashMap<u64, Pos2>,
  start: f64,
  most: usize,
  moved: bool,
  /// Still true in the frame the gesture ends, so its last clicks are ignored too
  multi: bool,
}

impl Taps {
  /// Feed one frame's events. Returns the finger count of a tap that just ended.
  pub fn update(&mut self, events: &[Event], time: f64) -> Option<usize> {
    if self.down.is_empty() {
      self.multi = false;
    }
    let mut tap = None;
    for e in events {
      let Event::Touch { id, phase, pos, .. } = *e else { continue };
      match phase {
        TouchPhase::Start => {
          if self.down.is_empty() {
            *self = Taps { start: time, ..Taps::default() };
          }
          self.down.insert(id.0, pos);
          self.most = self.most.max(self.down.len());
          self.multi |= self.down.len() >= 2;
        }
        TouchPhase::Move => {
          if self.down.get(&id.0).is_some_and(|p| p.distance(pos) > MAX_TAP_MOVE) {
            self.moved = true;
          }
        }
        TouchPhase::End | TouchPhase::Cancel => {
          if self.down.remove(&id.0).is_some() && self.down.is_empty() {
            let quick = time - self.start <= MAX_TAP_TIME;
            if phase == TouchPhase::End && quick && !self.moved && self.most >= 2 {
              tap = Some(self.most);
            }
          }
        }
      }
    }
    tap
  }

  /// Whether the current (or just-ended) gesture has had two or more fingers.
  pub fn multi(&self) -> bool {
    self.multi
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use eframe::egui::{TouchDeviceId, TouchId};

  fn touch(id: u64, phase: TouchPhase, x: f32) -> Event {
    Event::Touch { device_id: TouchDeviceId(0), id: TouchId(id), phase, pos: Pos2::new(x, 100.0), force: None }
  }

  #[test]
  fn two_and_three_finger_taps() {
    let mut t = Taps::default();
    assert_eq!(t.update(&[touch(1, TouchPhase::Start, 10.0)], 0.0), None);
    assert!(!t.multi());
    assert_eq!(t.update(&[touch(2, TouchPhase::Start, 60.0)], 0.03), None);
    assert!(t.multi());
    assert_eq!(t.update(&[touch(1, TouchPhase::End, 10.0)], 0.1), None);
    assert_eq!(t.update(&[touch(2, TouchPhase::End, 61.0)], 0.12), Some(2));
    assert!(t.multi(), "still ignoring the pointer in the frame it ends");
    t.update(&[], 0.2);
    assert!(!t.multi());

    let three: Vec<Event> = (1..=3).map(|i| touch(i, TouchPhase::Start, i as f32 * 40.0)).collect();
    t.update(&three, 1.0);
    let up: Vec<Event> = (1..=3).map(|i| touch(i, TouchPhase::End, i as f32 * 40.0)).collect();
    assert_eq!(t.update(&up, 1.2), Some(3));
  }

  #[test]
  fn not_taps() {
    let mut t = Taps::default();
    // One finger
    t.update(&[touch(1, TouchPhase::Start, 10.0)], 0.0);
    assert_eq!(t.update(&[touch(1, TouchPhase::End, 10.0)], 0.1), None);
    // Too slow
    t.update(&[touch(1, TouchPhase::Start, 10.0), touch(2, TouchPhase::Start, 50.0)], 1.0);
    assert_eq!(t.update(&[touch(1, TouchPhase::End, 10.0), touch(2, TouchPhase::End, 50.0)], 1.0 + MAX_TAP_TIME + 0.1), None);
    // A pinch (a finger moves)
    t.update(&[touch(1, TouchPhase::Start, 10.0), touch(2, TouchPhase::Start, 50.0)], 3.0);
    t.update(&[touch(2, TouchPhase::Move, 90.0)], 3.05);
    assert!(t.multi());
    assert_eq!(t.update(&[touch(1, TouchPhase::End, 10.0), touch(2, TouchPhase::End, 90.0)], 3.1), None);
    // Cancelled
    t.update(&[touch(1, TouchPhase::Start, 10.0), touch(2, TouchPhase::Start, 50.0)], 5.0);
    assert_eq!(t.update(&[touch(1, TouchPhase::Cancel, 10.0), touch(2, TouchPhase::Cancel, 50.0)], 5.1), None);
  }
}
