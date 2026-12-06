//! reso-editor: a pixel-art editor and simulator for Reso circuits.
//!
//! Native: `cargo run -p reso-editor --release`
//! Web:    `trunk serve` (in crates/reso-editor), then open http://127.0.0.1:8080

mod app;
mod doc;
mod history;
mod io;
mod sim;
mod theme;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
  env_logger::init();
  let options = eframe::NativeOptions {
    viewport: eframe::egui::ViewportBuilder::default()
      .with_title("Reso editor")
      .with_app_id("reso-editor")
      .with_inner_size([1280.0, 820.0])
      .with_drag_and_drop(true),
    ..Default::default()
  };
  eframe::run_native("Reso editor", options, Box::new(|cc| Ok(Box::new(app::EditorApp::new(cc)))))
}

#[cfg(target_arch = "wasm32")]
fn main() {
  use wasm_bindgen::JsCast as _;
  eframe::WebLogger::init(log::LevelFilter::Info).ok();
  wasm_bindgen_futures::spawn_local(async {
    let document = web_sys::window().and_then(|w| w.document()).expect("no document");
    let canvas = document
      .get_element_by_id("reso_canvas")
      .expect("no #reso_canvas")
      .dyn_into::<web_sys::HtmlCanvasElement>()
      .expect("#reso_canvas is not a canvas");
    let result = eframe::WebRunner::new()
      .start(canvas, eframe::WebOptions::default(), Box::new(|cc| Ok(Box::new(app::EditorApp::new(cc)))))
      .await;
    if let Some(loading) = document.get_element_by_id("loading") {
      match result {
        Ok(()) => loading.remove(),
        Err(e) => loading.set_inner_html(&format!("<p>The Reso editor failed to start: {e:?}</p>")),
      }
    }
  });
}
