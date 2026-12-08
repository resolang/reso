//! reso-editor: a pixel-art editor and simulator for Reso circuits.
//!
//! Native: `cargo run -p reso-editor --release [-- <png path or URL>]`
//! Web:    `trunk serve --release` (in crates/reso-editor); `?src=<png URL>` opens a circuit.

use reso_editor::app::EditorApp;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
  reso_editor::run_native("Reso editor", [1280.0, 820.0], Box::new(|cc| Ok(Box::new(EditorApp::new(cc)))))
}

#[cfg(target_arch = "wasm32")]
fn main() {
  reso_editor::start_web(Box::new(|cc| Ok(Box::new(EditorApp::new(cc)))));
}
