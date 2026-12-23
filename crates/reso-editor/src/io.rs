//! io.rs: Opening and saving files and URLs, natively or in the browser.
//!
//! Opening is asynchronous (dialogs on the web, all downloads), so results
//! arrive in an `Inbox` that the app drains each frame.

use std::sync::{Arc, Mutex};

/// A file or download that finished: (name, bytes or an error message)
pub type Incoming = (String, Result<Vec<u8>, String>);

/// Opened files and downloads, waiting for the app
pub type Inbox = Arc<Mutex<Vec<Incoming>>>;

/// Ask the user for a PNG to open. The result is pushed into `inbox`.
pub fn open_png(inbox: Inbox, ctx: eframe::egui::Context) {
  open_file(inbox, ctx, crate::i18n::tr("file-filter-png"), &["png"]);
}

/// Ask the user for a file to open, of a type named `filter` with one of
/// these extensions. The result is pushed into `inbox`.
pub fn open_file(inbox: Inbox, ctx: eframe::egui::Context, filter: String, exts: &'static [&'static str]) {
  #[cfg(not(target_arch = "wasm32"))]
  {
    if let Some(path) = rfd::FileDialog::new().add_filter(filter, exts).pick_file() {
      let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
      inbox.lock().unwrap().push((name, std::fs::read(&path).map_err(|e| e.to_string())));
      ctx.request_repaint();
    }
  }
  #[cfg(target_arch = "wasm32")]
  wasm_bindgen_futures::spawn_local(async move {
    if let Some(file) = rfd::AsyncFileDialog::new().add_filter(filter, exts).pick_file().await {
      let bytes = file.read().await;
      inbox.lock().unwrap().push((file.file_name(), Ok(bytes)));
      ctx.request_repaint();
    }
  });
}

/// A display name for a URL: its last path segment, without query or fragment.
pub fn name_from_url(url: &str) -> String {
  if url.starts_with("data:") {
    return "data".into();
  }
  let path = url.split(['?', '#']).next().unwrap_or(url);
  path.trim_end_matches('/').rsplit('/').next().filter(|s| !s.is_empty()).unwrap_or(url).to_string()
}

/// Download `url` (http(s), or on the web also data: and relative URLs).
/// The result is pushed into `inbox`.
pub fn fetch_url(url: &str, inbox: Inbox, ctx: eframe::egui::Context) {
  let name = name_from_url(url);
  // Native: allow local paths too, so `reso-player some.png` works
  #[cfg(not(target_arch = "wasm32"))]
  if !url.contains("://") {
    inbox.lock().unwrap().push((name, std::fs::read(url).map_err(|e| e.to_string())));
    ctx.request_repaint();
    return;
  }
  let what = url.to_string();
  ehttp::fetch(ehttp::Request::get(url), move |res| {
    let result = match res {
      Ok(r) if r.ok => Ok(r.bytes),
      Ok(r) => Err(crate::tr!("err-http", status = r.status, text = r.status_text.as_str(), what = what)),
      // Browsers hide the reason; it is usually CORS (the server doesn't allow other sites)
      Err(e) => Err(crate::tr!("err-download", what = what, error = e.to_string())),
    };
    inbox.lock().unwrap().push((name, result));
    ctx.request_repaint();
  });
}

/// Longest share fragment (`png=...`) we make: links much longer than this
/// get cut off by chat apps and some browsers. Holds a PNG of about 5 KB,
/// which is plenty for small circuits.
pub const SHARE_MAX: usize = 7000;

/// A board with more bytes than this never fits: a PNG is at best about 1/1032
/// of its pixels, and base64 adds a third.
pub const SHARE_MAX_RAW: usize = SHARE_MAX / 4 * 3 * 1032;

/// The board as a link fragment, `png=<base64url PNG>`, or None if it's too big;
/// then `&name=<its name>`, if it has one and there is room.
pub fn share_fragment(png: &[u8], name: &str) -> Option<String> {
  use base64::Engine as _;
  let frag = format!("png={}", base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(png));
  if frag.len() > SHARE_MAX {
    return None;
  }
  let named = format!("{frag}&name={}", percent_encode(name));
  Some(if !name.is_empty() && named.len() <= SHARE_MAX { named } else { frag })
}

/// Text made safe for a link: all but letters, digits and - _ . ~ as %XX (UTF-8).
pub fn percent_encode(s: &str) -> String {
  s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// %XX back to text; a % that starts no such code stays as it is.
fn percent_decode(s: &str) -> String {
  let b = s.as_bytes();
  let hex = |i: usize| b.get(i).and_then(|c| (*c as char).to_digit(16));
  let (mut out, mut i) = (Vec::with_capacity(b.len()), 0);
  while i < b.len() {
    match (b[i], hex(i + 1), hex(i + 2)) {
      (b'%', Some(hi), Some(lo)) => {
        out.push((hi * 16 + lo) as u8);
        i += 3;
      }
      (c, ..) => {
        out.push(c);
        i += 1;
      }
    }
  }
  String::from_utf8_lossy(&out).into_owned()
}

/// Decode the `png` parameter of a share link.
pub fn decode_share(value: &str) -> Result<Vec<u8>, String> {
  use base64::Engine as _;
  let value = value.trim_end_matches('=');
  base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(value).map_err(|e| crate::tr!("err-share-link", error = e.to_string()))
}

/// `name=value` from a `a=1&b=2` list (a URL query or fragment).
fn param_in(list: &str, name: &str) -> Option<String> {
  list.trim_start_matches(['?', '#']).split('&').find_map(|kv| {
    let (k, v) = kv.split_once('=')?;
    (k == name).then(|| percent_decode(v))
  })
}

/// A parameter of the page URL, from its query or else its fragment (web only).
/// Shared boards come in the fragment, which browsers never send to the server.
pub fn page_param(name: &str) -> Option<String> {
  query_param(name).or_else(|| {
    #[cfg(target_arch = "wasm32")]
    {
      let hash = web_sys::window()?.location().hash().ok()?;
      param_in(&hash, name)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
      let _ = param_in;
      None
    }
  })
}

/// The page's address without query or fragment (web only).
pub fn page_url() -> Option<String> {
  #[cfg(target_arch = "wasm32")]
  {
    let loc = web_sys::window()?.location();
    let path = loc.pathname().ok()?;
    // Clean links: "editor/", not "editor/index.html" (but from the disk, no server fills it in)
    let path = match path.strip_suffix("index.html") {
      Some(dir) if loc.protocol().ok()? != "file:" => dir.to_string(),
      _ => path,
    };
    Some(format!("{}{}", loc.origin().ok()?, path))
  }
  #[cfg(not(target_arch = "wasm32"))]
  None
}

/// Drop the fragment from the address bar (web only), so that reloading
/// after edits doesn't reopen the shared board over the autosaved one.
pub fn clear_fragment() {
  #[cfg(target_arch = "wasm32")]
  if let (Some(window), Some(url)) = (web_sys::window(), page_url()) {
    let search = window.location().search().unwrap_or_default();
    if let Ok(history) = window.history() {
      let _ = history.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&format!("{url}{search}")));
    }
  }
}

/// A query parameter of the page URL, e.g. `src` in `player.html?src=a.png` (web only).
pub fn query_param(name: &str) -> Option<String> {
  #[cfg(target_arch = "wasm32")]
  {
    let search = web_sys::window()?.location().search().ok()?;
    web_sys::UrlSearchParams::new_with_str(&search).ok()?.get(name)
  }
  #[cfg(not(target_arch = "wasm32"))]
  {
    let _ = name;
    None
  }
}

/// Save bytes under a suggested file name. Natively this opens a save dialog;
/// on the web it downloads the file. Returns a description of where it went.
pub fn save_bytes(name: &str, bytes: &[u8], ext: &str, mime: &str) -> Result<String, String> {
  #[cfg(not(target_arch = "wasm32"))]
  {
    let _ = mime;
    let path = rfd::FileDialog::new()
      .set_file_name(name)
      .add_filter(ext, &[ext])
      .save_file()
      .ok_or_else(|| crate::i18n::tr("err-cancelled"))?;
    std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
    Ok(path.display().to_string())
  }
  #[cfg(target_arch = "wasm32")]
  {
    let _ = ext;
    download(name, bytes, mime).map_err(|e| format!("{e:?}"))?;
    Ok(crate::tr!("msg-downloaded", name = name))
  }
}

#[cfg(target_arch = "wasm32")]
fn download(name: &str, bytes: &[u8], mime: &str) -> Result<(), wasm_bindgen::JsValue> {
  use wasm_bindgen::JsCast;
  let parts = js_sys::Array::new();
  parts.push(&js_sys::Uint8Array::from(bytes));
  let opts = web_sys::BlobPropertyBag::new();
  opts.set_type(mime);
  let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &opts)?;
  let url = web_sys::Url::create_object_url_with_blob(&blob)?;
  let document = web_sys::window().and_then(|w| w.document()).ok_or("no document")?;
  let a: web_sys::HtmlAnchorElement = document.create_element("a")?.dyn_into()?;
  a.set_href(&url);
  a.set_download(name);
  a.click();
  web_sys::Url::revoke_object_url(&url)?;
  Ok(())
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn url_names() {
    assert_eq!(name_from_url("https://x.dev/c/adder.png?v=2#top"), "adder.png");
    assert_eq!(name_from_url("circuits/logo.png"), "logo.png");
    assert_eq!(name_from_url("data:image/png;base64,AAAA"), "data");
    assert_eq!(name_from_url("https://x.dev/"), "x.dev");
  }

  #[test]
  fn share_links_roundtrip_and_are_capped() {
    let png = doc_png(8);
    let frag = share_fragment(&png, "").expect("small boards fit");
    let value = param_in(&format!("#{frag}&x=1"), "png").unwrap();
    assert!(!value.contains(['+', '/', '=']), "URL-safe");
    assert_eq!(decode_share(&value).unwrap(), png);
    assert!(decode_share("!!").is_err());
    // A big noisy board does not fit
    assert!(share_fragment(&vec![7u8; SHARE_MAX], "").is_none());
    // With its name, whatever is in it
    let name = "R&D #1: 50% = ½ + é";
    let frag = share_fragment(&png, name).unwrap();
    assert!(frag.is_ascii() && !frag.contains(' '));
    assert_eq!(param_in(&frag, "name").as_deref(), Some(name));
    assert_eq!(decode_share(&param_in(&frag, "png").unwrap()).unwrap(), png);
    assert_eq!(percent_decode("100%&%zz%4"), "100%&%zz%4");
    assert_eq!(share_fragment(&png, &"x".repeat(SHARE_MAX)), share_fragment(&png, ""), "too long a name is left out");
  }

  fn doc_png(side: u32) -> Vec<u8> {
    crate::doc::encode_png(&crate::doc::blank(side, side)).unwrap()
  }
}
