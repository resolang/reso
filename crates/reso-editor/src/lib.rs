//! reso-editor: a pixel-art editor (`reso-editor`) and an embeddable
//! simulator (`reso-player`) for Reso circuits, native and web.

pub mod app;
pub mod board;
pub mod boards;
pub mod components;
pub mod computer;
pub mod datapath;
pub mod doc;
pub mod gesture;
pub mod history;
pub mod i18n;
pub mod io;
pub mod layer;
pub mod outline;
pub mod player;
pub mod recent;
pub mod sim;
pub mod theme;

/// Start an eframe app in the page's `#reso_canvas` (web builds).
#[cfg(target_arch = "wasm32")]
pub fn start_web(creator: eframe::AppCreator<'static>) {
  use wasm_bindgen::JsCast as _;
  eframe::WebLogger::init(log::LevelFilter::Info).ok();
  wasm_bindgen_futures::spawn_local(async move {
    let document = web_sys::window().and_then(|w| w.document()).expect("no document");
    let canvas = document
      .get_element_by_id("reso_canvas")
      .expect("no #reso_canvas")
      .dyn_into::<web_sys::HtmlCanvasElement>()
      .expect("#reso_canvas is not a canvas");
    let result = eframe::WebRunner::new().start(canvas, eframe::WebOptions::default(), creator).await;
    if let Some(loading) = document.get_element_by_id("loading") {
      match result {
        Ok(()) => loading.remove(),
        Err(e) => loading.set_inner_html(&format!("<p>Reso failed to start: {e:?}</p>")),
      }
    }
  });
}

/// Run an eframe app in a native window.
#[cfg(not(target_arch = "wasm32"))]
pub fn run_native(title: &str, size: [f32; 2], creator: eframe::AppCreator<'_>) -> eframe::Result {
  env_logger::init();
  let options = eframe::NativeOptions {
    viewport: eframe::egui::ViewportBuilder::default()
      .with_title(title)
      .with_app_id(title.to_lowercase().replace(' ', "-"))
      .with_inner_size(size)
      .with_drag_and_drop(true),
    ..Default::default()
  };
  eframe::run_native(title, options, creator)
}
