//! recent.rs: the last few boards the editor moved away from (File > Recent),
//! kept between visits, so a board replaced by an example or a new one can
//! still be brought back.

/// How many boards are kept
pub const MAX: usize = 5;
/// The most base64 text kept in all (browser storage is small); a board bigger
/// than this on its own is not kept
pub const MAX_BYTES: usize = 1_500_000;

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
  pub name: String,
  /// The board, a PNG in base64
  pub png_b64: String,
  /// When it was left, in seconds since 1970
  pub time: f64,
}

/// Newest first. `dirty` when changed since last written to storage.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Recent {
  pub entries: Vec<Entry>,
  pub dirty: bool,
}

impl Recent {
  /// Add a board at the front. The same board already in the list moves to
  /// the front; the oldest drop off past `MAX` boards or `MAX_BYTES`.
  pub fn push(&mut self, name: &str, png_b64: String, time: f64) {
    if png_b64.len() > MAX_BYTES {
      return;
    }
    self.entries.retain(|e| e.png_b64 != png_b64);
    let name = name.replace(['\t', '\n', '\r'], " ");
    self.entries.insert(0, Entry { name, png_b64, time });
    self.entries.truncate(MAX);
    while self.entries.iter().map(|e| e.png_b64.len()).sum::<usize>() > MAX_BYTES {
      self.entries.pop();
    }
    self.dirty = true;
  }

  /// Take entry `i` out of the list (it is being opened).
  pub fn take(&mut self, i: usize) -> Option<Entry> {
    (i < self.entries.len()).then(|| {
      self.dirty = true;
      self.entries.remove(i)
    })
  }

  /// One line per board: time, name and PNG, separated by tabs.
  pub fn to_storage(&self) -> String {
    self.entries.iter().map(|e| format!("{}\t{}\t{}", e.time, e.name, e.png_b64)).collect::<Vec<_>>().join("\n")
  }

  /// Lines that do not parse are skipped.
  pub fn from_storage(s: &str) -> Self {
    let entries = s
      .lines()
      .filter_map(|line| {
        let mut parts = line.splitn(3, '\t');
        let time = parts.next()?.parse().ok()?;
        let name = parts.next()?.to_string();
        let png_b64 = parts.next()?.to_string();
        Some(Entry { name, png_b64, time })
      })
      .take(MAX)
      .collect();
    Recent { entries, dirty: false }
  }
}

/// The time now, in seconds since 1970.
pub fn now() -> f64 {
  #[cfg(target_arch = "wasm32")]
  {
    js_sys::Date::now() / 1000.0
  }
  #[cfg(not(target_arch = "wasm32"))]
  {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0)
  }
}

/// How long ago `time` was, in words ("5 minutes ago").
pub fn ago(time: f64, now: f64) -> String {
  let s = (now - time).max(0.0);
  let (id, n) = if s < 60.0 {
    return crate::i18n::tr("recent-just-now");
  } else if s < 3600.0 {
    ("recent-minutes-ago", s / 60.0)
  } else if s < 86400.0 {
    ("recent-hours-ago", s / 3600.0)
  } else {
    ("recent-days-ago", s / 86400.0)
  };
  crate::tr!(id, n = n.floor() as u64)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn keeps_the_newest_few_without_repeats() {
    let mut r = Recent::default();
    for i in 0..7 {
      r.push(&format!("b{i}"), format!("png{i}"), i as f64);
    }
    assert_eq!(r.entries.len(), MAX);
    assert_eq!(r.entries[0].name, "b6");
    // The same board again moves to the front, under its new name
    r.push("again", "png4".into(), 10.0);
    assert_eq!(r.entries.len(), MAX);
    assert_eq!((r.entries[0].name.as_str(), r.entries[0].time), ("again", 10.0));
    assert_eq!(r.entries.iter().filter(|e| e.png_b64 == "png4").count(), 1);
    // Too big alone: not kept
    r.push("huge", "x".repeat(MAX_BYTES + 1), 11.0);
    assert_eq!(r.entries[0].name, "again");
  }

  #[test]
  fn survives_storage() {
    let mut r = Recent::default();
    r.push("a\tb", "AAAA".into(), 1.5);
    r.push("c", "BBBB".into(), 2.0);
    let back = Recent::from_storage(&r.to_storage());
    assert_eq!(back.entries, r.entries);
    assert_eq!(back.entries[1].name, "a b");
    assert!(Recent::from_storage("garbage\nmore").entries.is_empty());
  }

  #[test]
  fn says_how_long_ago() {
    assert_eq!(ago(100.0, 130.0), "just now");
    assert_eq!(ago(0.0, 60.0), "1 minute ago");
    assert_eq!(ago(0.0, 3.0 * 3600.0 + 5.0), "3 hours ago");
    assert_eq!(ago(0.0, 2.5 * 86400.0), "2 days ago");
  }
}
