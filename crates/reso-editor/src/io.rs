//! io.rs: Opening and saving files, natively or in the browser.
//!
//! Opening is asynchronous on the web, so opened files arrive in an `Inbox`
//! that the app drains each frame.

use std::sync::{Arc, Mutex};

/// Files opened by the user, waiting for the app: (file name, bytes)
pub type Inbox = Arc<Mutex<Vec<(String, Vec<u8>)>>>;

/// Ask the user for a PNG to open. The result is pushed into `inbox`.
pub fn open_png(inbox: Inbox, ctx: eframe::egui::Context) {
  #[cfg(not(target_arch = "wasm32"))]
  {
    if let Some(path) = rfd::FileDialog::new().add_filter("PNG image", &["png"]).pick_file() {
      let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
      match std::fs::read(&path) {
        Ok(bytes) => inbox.lock().unwrap().push((name, bytes)),
        Err(e) => log::error!("Could not read {}: {e}", path.display()),
      }
      ctx.request_repaint();
    }
  }
  #[cfg(target_arch = "wasm32")]
  wasm_bindgen_futures::spawn_local(async move {
    if let Some(file) = rfd::AsyncFileDialog::new().add_filter("PNG image", &["png"]).pick_file().await {
      let bytes = file.read().await;
      inbox.lock().unwrap().push((file.file_name(), bytes));
      ctx.request_repaint();
    }
  });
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
