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
  #[cfg(not(target_arch = "wasm32"))]
  {
    if let Some(path) = rfd::FileDialog::new().add_filter("PNG image", &["png"]).pick_file() {
      let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
      inbox.lock().unwrap().push((name, std::fs::read(&path).map_err(|e| e.to_string())));
      ctx.request_repaint();
    }
  }
  #[cfg(target_arch = "wasm32")]
  wasm_bindgen_futures::spawn_local(async move {
    if let Some(file) = rfd::AsyncFileDialog::new().add_filter("PNG image", &["png"]).pick_file().await {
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
      Ok(r) => Err(format!("HTTP {} {} for {what}", r.status, r.status_text)),
      // Browsers hide the reason; it is usually CORS (the server doesn't allow other sites)
      Err(e) => Err(format!("could not download {what}: {e} (on the web, the server must allow CORS)")),
    };
    inbox.lock().unwrap().push((name, result));
    ctx.request_repaint();
  });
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
      .ok_or_else(|| "cancelled".to_string())?;
    std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
    Ok(path.display().to_string())
  }
  #[cfg(target_arch = "wasm32")]
  {
    let _ = ext;
    download(name, bytes, mime).map_err(|e| format!("{e:?}"))?;
    Ok(format!("downloaded {name}"))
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
}
