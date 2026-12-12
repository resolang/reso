//! Interface translations, with [Fluent](https://projectfluent.org).
//!
//! Messages live in `locales/<language>/*.ftl` (crate root), one folder per
//! language; `en-US` is the source language and the fallback for any
//! message a translation lacks. The files are compiled into the binary, so
//! native, web and `file://` builds behave the same.
//!
//! In code, use [`tr`] for a plain message and [`tr!`](crate::tr) for one
//! with arguments: `tr!("tool-tooltip", tool = "Pencil", key = "B")`.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::RwLock;

use fluent_templates::fluent_bundle::FluentValue;
pub use fluent_templates::LanguageIdentifier;
use fluent_templates::{langid, Loader};

fluent_templates::static_loader! {
  static LOCALES = {
    locales: "./locales",
    fallback_language: "en-US",
    // Fluent wraps arguments in Unicode bidi-isolation marks by default; the
    // bundled fonts have no glyphs for them, so egui would draw boxes.
    customise: |bundle| bundle.set_use_isolating(false),
  };
}

/// The source language, and the fallback for missing messages
pub const ENGLISH: LanguageIdentifier = langid!("en-US");

static LANGUAGE: RwLock<LanguageIdentifier> = RwLock::new(ENGLISH);

/// The language the interface is shown in
pub fn language() -> LanguageIdentifier {
  LANGUAGE.read().map(|l| l.clone()).unwrap_or(ENGLISH)
}

/// Show the interface in `lang` from now on (messages it lacks stay English)
pub fn set_language(lang: LanguageIdentifier) {
  if let Ok(mut l) = LANGUAGE.write() {
    *l = lang;
  }
}

/// Every language with a folder in `locales/`
pub fn languages() -> Vec<LanguageIdentifier> {
  let mut all: Vec<_> = LOCALES.locales().cloned().collect();
  all.sort_by_key(|l| l.to_string());
  all
}

/// The message `id` in the current language
pub fn tr(id: &str) -> String {
  check(id, LOCALES.lookup(&language(), id))
}

/// The loader gives "Unknown localization key" for a message that is missing,
/// or that lacks an argument it uses. In tests that is a bug: fail at once
/// (UI tests reach most lookups).
fn check(id: &str, text: String) -> String {
  #[cfg(test)]
  assert!(!text.starts_with("Unknown localization key"), "message {id:?} is missing, or an argument for it is");
  let _ = id;
  text
}

/// The message `id` in the current language, with arguments; see [`tr!`](crate::tr)
pub fn tr_args(id: &str, args: &[(&'static str, FluentValue<'static>)]) -> String {
  let args: HashMap<Cow<'static, str>, FluentValue> = args.iter().map(|(k, v)| (Cow::Borrowed(*k), v.clone())).collect();
  check(id, LOCALES.lookup_with_args(&language(), id, &args))
}

/// A translated message: `tr!("tool-pencil")`, or with Fluent arguments,
/// `tr!("tool-tooltip", tool = "Pencil", key = "B")`. Argument values are
/// numbers or strings (any [`Arg`]); numbers can pick a plural form.
#[macro_export]
macro_rules! tr {
  ($id:expr) => {
    $crate::i18n::tr($id)
  };
  ($id:expr, $($name:ident = $value:expr),+ $(,)?) => {
    $crate::i18n::tr_args($id, &[$((stringify!($name), $crate::i18n::Arg::value($value))),+])
  };
}

/// A value for a Fluent argument in [`tr!`](crate::tr): a string or a number.
pub trait Arg {
  fn value(self) -> FluentValue<'static>;
}

impl Arg for &str {
  fn value(self) -> FluentValue<'static> {
    FluentValue::from(self.to_string())
  }
}

impl Arg for String {
  fn value(self) -> FluentValue<'static> {
    FluentValue::from(self)
  }
}

impl Arg for &String {
  fn value(self) -> FluentValue<'static> {
    FluentValue::from(self.clone())
  }
}

macro_rules! number_arg {
  ($($t:ty),*) => {$(
    impl Arg for $t {
      fn value(self) -> FluentValue<'static> {
        FluentValue::from(self)
      }
    }
  )*};
}
number_arg!(u8, u16, u32, u64, usize, i8, i16, i32, i64, isize, f32, f64);

#[cfg(test)]
mod tests {
  use super::*;

  /// Every `.ftl` file of `lang`, as (file name, contents)
  fn ftl_files(lang: &str) -> Vec<(String, String)> {
    let dir = format!("{}/locales/{lang}", env!("CARGO_MANIFEST_DIR"));
    let mut files: Vec<_> = std::fs::read_dir(&dir)
      .unwrap_or_else(|e| panic!("{dir}: {e}"))
      .map(|e| e.unwrap().path())
      .filter(|p| p.extension().is_some_and(|x| x == "ftl"))
      .map(|p| (p.file_name().unwrap().to_string_lossy().into_owned(), std::fs::read_to_string(&p).unwrap()))
      .collect();
    files.sort();
    files
  }

  /// Message ids defined in Fluent source (lines `id = ...` at column 0)
  fn message_ids(src: &str) -> Vec<String> {
    src
      .lines()
      .filter(|l| l.starts_with(|c: char| c.is_ascii_alphabetic()))
      .filter_map(|l| l.split_once('=').map(|(id, _)| id.trim().to_string()))
      .collect()
  }

  /// Ids passed to `tr("...")` or `tr!("..."` in a Rust source file
  fn used_ids(src: &str) -> Vec<String> {
    let mut ids = Vec::new();
    for pat in ["tr(\"", "tr!(\""] {
      for (i, _) in src.match_indices(pat) {
        // a call to `tr`, not e.g. `include_str("...")`
        if src[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_') {
          continue;
        }
        let rest = &src[i + pat.len()..];
        if let Some(end) = rest.find('"') {
          ids.push(rest[..end].to_string());
        }
      }
    }
    ids
  }

  #[test]
  fn english_is_the_fallback_and_is_loaded() {
    assert!(languages().contains(&ENGLISH));
    assert_eq!(LOCALES.lookup(&ENGLISH, "tool-pencil"), "Pencil");
  }

  #[test]
  fn arguments_have_no_isolation_marks() {
    assert_eq!(crate::tr!("tool-tooltip", tool = "Pencil", key = "B"), "Pencil  (B)");
  }

  #[test]
  fn plurals_and_selectors() {
    assert_eq!(tr!("sel-adjacent", count = 1), "1 adjacent region");
    assert_eq!(tr!("sel-adjacent", count = 3usize), "3 adjacent regions");
    assert_eq!(tr!("msg-watch-tripped", steps = 5, on = "off"), "Paused at step 5: a watched wire turned off");
    assert_eq!(
      tr!("sel-wire-region", class = "lime wire", region = 4, pixels = 9, group = 2, regions = 1, on = "on"),
      "lime wire, region 4, 9 px, group 2 (1 wire region), on"
    );
    assert_eq!(tr!("color-primary-swap", color = "AND").lines().count(), 2, "Fluent keeps the line break");
  }

  #[test]
  fn every_message_used_in_code_exists_in_english() {
    let english: Vec<String> = ftl_files("en-US").iter().flat_map(|(_, s)| message_ids(s)).collect();
    for (file, src) in [
      ("app.rs", include_str!("app.rs")),
      ("theme.rs", include_str!("theme.rs")),
      ("player.rs", include_str!("player.rs")),
      ("sim.rs", include_str!("sim.rs")),
      ("doc.rs", include_str!("doc.rs")),
      ("io.rs", include_str!("io.rs")),
    ] {
      for id in used_ids(src) {
        assert!(english.contains(&id), "{file}: message {id:?} is not in locales/en-US");
      }
    }
  }

  #[test]
  fn translations_only_have_english_ids() {
    let english: Vec<String> = ftl_files("en-US").iter().flat_map(|(_, s)| message_ids(s)).collect();
    for lang in languages().into_iter().filter(|l| *l != ENGLISH) {
      for (file, src) in ftl_files(&lang.to_string()) {
        for id in message_ids(&src) {
          assert!(english.contains(&id), "{lang}/{file}: {id:?} is not an English message id");
        }
      }
    }
  }

  #[test]
  fn english_messages_are_unique() {
    let mut ids: Vec<String> = ftl_files("en-US").iter().flat_map(|(_, s)| message_ids(s)).collect();
    let n = ids.len();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), n, "a message id is defined twice in locales/en-US");
  }
}
